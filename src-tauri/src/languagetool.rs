use crate::settings::{Severity, is_valid_endpoint, is_valid_language};
use serde::Deserialize;
use std::sync::OnceLock;

/// Built-in LanguageTool check endpoint, used when the persisted
/// `endpoint` setting is empty.
pub const DEFAULT_ENDPOINT: &str = "https://api.languagetool.org/v2/check";

/// Language sent when the persisted `language` setting is empty.
const DEFAULT_LANGUAGE: &str = "en-US";

/// Resolve the endpoint to POST to: the trimmed custom `endpoint`, or
/// [`DEFAULT_ENDPOINT`] when it is empty/whitespace **or invalid** (see
/// [`crate::settings::is_valid_endpoint`]). Defense in depth: settings are
/// sanitized on load/save, but a provider built any other way still cannot
/// be pointed at a credential-bearing or cleartext-remote URL.
fn resolve_endpoint(endpoint: &str) -> &str {
    let endpoint = endpoint.trim();
    if endpoint.is_empty() || !is_valid_endpoint(endpoint) {
        DEFAULT_ENDPOINT
    } else {
        endpoint
    }
}

/// Resolve the language to send: the trimmed `language`, or
/// [`DEFAULT_LANGUAGE`] when it is empty/whitespace or invalid.
fn effective_language(language: &str) -> &str {
    let language = language.trim();
    if is_valid_language(language) {
        language
    } else {
        DEFAULT_LANGUAGE
    }
}

/// Shared HTTP agent for all checks, so TCP/TLS connections are pooled
/// across captures (ureq pools by origin, so custom endpoints still work).
///
/// Redirects are disabled: LanguageTool never legitimately redirects a
/// POST, and following one could forward the text and API key to a second
/// host.
fn http_agent() -> &'static ureq::Agent {
    static AGENT: OnceLock<ureq::Agent> = OnceLock::new();
    AGENT.get_or_init(|| {
        ureq::AgentBuilder::new()
            .timeout_connect(LT_CONNECT_TIMEOUT)
            .timeout(LT_REQUEST_TIMEOUT)
            .redirects(0)
            .build()
    })
}

/// Build the `application/x-www-form-urlencoded` fields for a check request.
///
/// Field order (and therefore the encoded body) for the default settings is
/// identical to the historical hard-coded request: `text`, `language`,
/// `level=picky`. With [`Severity::Standard`] the `level` field is omitted
/// entirely. `apiKey` is appended only when `api_key` is non-empty.
fn build_form_fields<'a>(
    text: &'a str,
    language: &'a str,
    severity: Severity,
    api_key: &'a str,
) -> Vec<(&'a str, &'a str)> {
    let mut fields = vec![("text", text), ("language", effective_language(language))];
    if severity == Severity::Picky {
        fields.push(("level", severity.as_str()));
    }
    let api_key = api_key.trim();
    if !api_key.is_empty() {
        fields.push(("apiKey", api_key));
    }
    fields
}

/// User-facing message for an HTTP error status from the check endpoint.
///
/// Actionable statuses get actionable text (a bad key and a rate limit are
/// both fixable in Settings / by waiting); anything else surfaces the HTTP
/// code. The endpoint, form fields, and response body are never included.
fn status_error_message(code: u16) -> String {
    match code {
        401 | 403 => format!(
            "LanguageTool API failed: invalid API key (HTTP {code}) — check the API key in Settings"
        ),
        429 => format!("LanguageTool API failed: rate limited — try again shortly (HTTP {code})"),
        _ => format!("LanguageTool API failed with HTTP {code}"),
    }
}

/// LanguageTool cloud provider: POSTs to an `api.languagetool.org/v2/check`-
/// compatible endpoint (the built-in one by default) and applies the
/// returned matches.
///
/// Deliberately has no derived `Debug`: it holds the API key, which must
/// never appear in logs.
pub struct LanguageToolProvider {
    api_key: String,
    endpoint: String,
    severity: Severity,
    language: String,
}

impl LanguageToolProvider {
    /// Create a provider from the persisted settings values. An empty
    /// `endpoint` selects [`DEFAULT_ENDPOINT`]; an empty `api_key` sends no
    /// `apiKey` field.
    pub fn new(api_key: String, endpoint: String, severity: Severity, language: String) -> Self {
        Self {
            api_key,
            endpoint,
            severity,
            language,
        }
    }

    /// The URL check requests will be POSTed to.
    pub(crate) fn endpoint(&self) -> &str {
        resolve_endpoint(&self.endpoint)
    }

    /// The form fields a check of `text` will send.
    pub(crate) fn form_fields<'a>(&'a self, text: &'a str) -> Vec<(&'a str, &'a str)> {
        build_form_fields(text, &self.language, self.severity, &self.api_key)
    }

    /// POST `text` to the configured endpoint and return it corrected.
    pub fn check_and_correct(&self, text: &str) -> Result<String, String> {
        // Explicit timeouts (see `http_agent`): ureq's default agent bounds
        // the connect phase but leaves reads unbounded, so a hung
        // LanguageTool could block forever.
        //
        // NOTE: neither the endpoint nor the form fields (which may carry
        // the API key) are ever included in error messages below.
        let form = self.form_fields(text);
        let resp = http_agent()
            .post(self.endpoint())
            .send_form(&form)
            .map_err(|e| match &e {
                ureq::Error::Status(code, _) => status_error_message(*code),
                _ if is_timeout(&e) => format!(
                    "LanguageTool API timed out (connect {LT_CONNECT_TIMEOUT:?}, overall {LT_REQUEST_TIMEOUT:?}): {e}"
                ),
                _ => format!("LanguageTool API failed: {e}"),
            })?;

        let lt_resp: LTResponse = resp.into_json().map_err(|e| {
            if e.kind() == std::io::ErrorKind::TimedOut {
                format!("LanguageTool API timed out reading response ({LT_REQUEST_TIMEOUT:?}): {e}")
            } else {
                format!("Failed to parse LanguageTool JSON: {e}")
            }
        })?;

        Ok(apply_matches(text, lt_resp.matches))
    }
}

#[derive(Deserialize)]
struct LTResponse {
    matches: Vec<LTMatch>,
}

#[derive(Debug, Clone, Deserialize)]
struct LTMatch {
    offset: usize,
    length: usize,
    replacements: Vec<Replacement>,
}

#[derive(Debug, Clone, Deserialize)]
struct Replacement {
    value: String,
}

/// Build a `(utf16_offset, byte_offset)` map for every char boundary in `text`,
/// plus a final entry mapping the total UTF-16 length to `text.len()`.
///
/// Only genuine char boundaries appear as keys, so an offset that lands in the
/// middle of a surrogate pair has no entry and can be rejected by the caller.
fn utf16_to_byte_map(text: &str) -> Vec<(usize, usize)> {
    let mut map = Vec::with_capacity(text.chars().count() + 1);
    let mut utf16_offset = 0usize;
    for (byte_offset, ch) in text.char_indices() {
        map.push((utf16_offset, byte_offset));
        utf16_offset += ch.len_utf16();
    }
    map.push((utf16_offset, text.len()));
    map
}

/// Convert a UTF-16 code-unit offset to a Rust byte offset via [`utf16_to_byte_map`].
///
/// Returns `None` if `utf16_offset` is not exactly on a char boundary — e.g.
/// it points past the end of the text or into the middle of a surrogate pair.
fn utf16_offset_to_byte(map: &[(usize, usize)], utf16_offset: usize) -> Option<usize> {
    match map.binary_search_by_key(&utf16_offset, |(u, _)| *u) {
        Ok(i) => Some(map[i].1),
        Err(_) => None,
    }
}

/// Apply LanguageTool `matches` to `text` and return the corrected string.
///
/// # Offset convention
///
/// LanguageTool (a Java service) reports `offset`/`length` in **UTF-16 code
/// units**, not Rust byte offsets: BMP characters count as 1, astral
/// characters (most emoji) count as 2 for their surrogate pair. These are
/// converted to byte offsets against the *original* `text` before any edit is
/// applied, so multi-byte UTF-8 text can neither be mangled nor cause a panic
/// on a non-char-boundary index.
///
/// Matches are applied right-to-left (descending offset), so an applied edit
/// never shifts the byte offsets of edits still to be applied on its left.
/// A match is skipped — never panics — when:
///
/// * `offset + length` overflows or runs past the end of the text,
/// * either endpoint does not land exactly on a char boundary,
/// * it has no replacements, or
/// * it overlaps an already-applied edit (its end lies beyond the lowest
///   applied start). Adjacent (touching) edits do not overlap and both apply.
///
/// For pure-ASCII text UTF-16 offsets coincide with byte offsets, so behavior
/// there is unchanged from the previous `replace_range` implementation.
fn apply_matches(text: &str, mut matches: Vec<LTMatch>) -> String {
    if matches.is_empty() {
        return text.to_string();
    }

    let map = utf16_to_byte_map(text);

    // Sort descending by offset: edits on the right cannot invalidate the
    // (original-text) byte offsets of edits still pending on the left.
    matches.sort_by_key(|m| std::cmp::Reverse(m.offset));

    let mut corrected = text.to_string();
    // Lowest UTF-16 start among edits applied so far. Because we go
    // right-to-left, every already-applied edit starts at or after this.
    let mut lowest_applied_start: Option<usize> = None;

    for m in matches {
        let Some(rep) = m.replacements.first() else {
            continue;
        };
        let Some(end_utf16) = m.offset.checked_add(m.length) else {
            continue;
        };
        // Overlap with an already-applied edit to the right?
        if let Some(lowest) = lowest_applied_start
            && end_utf16 > lowest
        {
            continue;
        }
        let (Some(start_byte), Some(end_byte)) = (
            utf16_offset_to_byte(&map, m.offset),
            utf16_offset_to_byte(&map, end_utf16),
        ) else {
            continue;
        };
        if start_byte > end_byte
            || !corrected.is_char_boundary(start_byte)
            || !corrected.is_char_boundary(end_byte)
        {
            continue;
        }

        corrected.replace_range(start_byte..end_byte, &rep.value);
        lowest_applied_start = Some(match lowest_applied_start {
            Some(lowest) => lowest.min(m.offset),
            None => m.offset,
        });
    }

    corrected
}

/// Socket connect timeout for a check request.
const LT_CONNECT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);
/// Overall request timeout (DNS + connect + send + read) for a check request.
const LT_REQUEST_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);

/// Whether a piece of error text looks like a timeout.
///
/// ureq 2.x has no dedicated timeout `ErrorKind`; timeouts surface as `Io`
/// transport errors whose source is an `io::Error` of kind `TimedOut`, or
/// with "timed out…" in their message. This is the text fallback for both.
fn is_timeout_text(s: &str) -> bool {
    let s = s.to_lowercase();
    s.contains("timed out") || s.contains("timeout") || s.contains("deadline")
}

/// Whether `err` represents a timeout (as opposed to, say, an HTTP status or
/// DNS failure), so the caller can log it distinctly.
fn is_timeout(err: &ureq::Error) -> bool {
    let ureq::Error::Transport(transport) = err else {
        return false;
    };
    use std::error::Error as _;
    let mut source = transport.source();
    while let Some(s) = source {
        if let Some(io) = s.downcast_ref::<std::io::Error>()
            && io.kind() == std::io::ErrorKind::TimedOut
        {
            return true;
        }
        source = s.source();
    }
    match transport.message() {
        Some(msg) if is_timeout_text(msg) => true,
        _ => is_timeout_text(&err.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(offset: usize, length: usize, value: &str) -> LTMatch {
        LTMatch {
            offset,
            length,
            replacements: vec![Replacement {
                value: value.to_string(),
            }],
        }
    }

    #[test]
    fn pure_ascii_behavior_is_unchanged() {
        assert_eq!(
            apply_matches("helo wurld", vec![m(0, 4, "hello"), m(5, 5, "world")]),
            "hello world"
        );
    }

    #[test]
    fn bmp_multibyte_chars_before_an_edit() {
        // 'é'/'ö' are 1 UTF-16 code unit but 2 UTF-8 bytes. Using the raw
        // offset as a byte index would land one byte early per such char.
        assert_eq!(
            apply_matches("héllo wörld", vec![m(6, 5, "world")]),
            "héllo world"
        );
        // Edit whose *end* is also past a multi-byte char.
        assert_eq!(
            apply_matches("héllo wörld", vec![m(0, 5, "hello")]),
            "hello wörld"
        );
    }

    #[test]
    fn curly_apostrophe_is_three_utf8_bytes_but_one_utf16_unit() {
        // '’' (U+2019): UTF-16 offset 3..4, byte offset 3..6.
        assert_eq!(
            apply_matches("don’t wrk", vec![m(6, 3, "work")]),
            "don’t work"
        );
        // Replacing the curly apostrophe itself.
        assert_eq!(
            apply_matches("don’t go", vec![m(0, 5, "don't")]),
            "don't go"
        );
    }

    #[test]
    fn emoji_surrogate_pair_counts_as_two_utf16_units() {
        // '😀' (U+1F600): 2 UTF-16 code units, 4 UTF-8 bytes. The old
        // byte-offset code would have panicked on offset 3 (inside the emoji).
        assert_eq!(apply_matches("😀 helo", vec![m(3, 4, "hello")]), "😀 hello");
        // Replacing the emoji itself: end offset 2 (UTF-16) -> byte 4.
        assert_eq!(apply_matches("😀 helo", vec![m(0, 2, "🙂")]), "🙂 helo");
    }

    #[test]
    fn offset_inside_surrogate_pair_is_skipped_not_a_panic() {
        // Start in the middle of the surrogate pair.
        assert_eq!(apply_matches("😀 helo", vec![m(1, 1, "x")]), "😀 helo");
        // Start valid, end in the middle of the surrogate pair.
        assert_eq!(apply_matches("😀 helo", vec![m(0, 1, "x")]), "😀 helo");
    }

    #[test]
    fn overlapping_matches_are_skipped() {
        // Descending order applies offset 2 first; offset 0 ends at 4,
        // beyond the lowest applied start (2), so it must be skipped.
        assert_eq!(
            apply_matches("abcdef", vec![m(0, 4, "XXXX"), m(2, 4, "YYYY")]),
            "abYYYY"
        );
    }

    #[test]
    fn adjacent_matches_both_apply() {
        // Touching edits (end == next start) do not overlap.
        assert_eq!(
            apply_matches("abcdef", vec![m(0, 3, "XXX"), m(3, 3, "YYY")]),
            "XXXYYY"
        );
    }

    #[test]
    fn out_of_range_and_overflowing_offsets_are_skipped() {
        assert_eq!(
            apply_matches(
                "hello",
                vec![
                    m(100, 5, "x"),        // start past end
                    m(3, 100, "x"),        // end past end
                    m(usize::MAX, 1, "x"), // offset + length overflows
                    m(4, usize::MAX, "x"), // offset + length overflows
                    m(0, 5, "HELLO"),      // the one valid edit still applies
                ]
            ),
            "HELLO"
        );
    }

    #[test]
    fn match_without_replacement_is_skipped_and_does_not_block_others() {
        let no_replacement = LTMatch {
            offset: 2,
            length: 3,
            replacements: vec![],
        };
        assert_eq!(
            apply_matches("hello", vec![no_replacement, m(0, 5, "HELLO")]),
            "HELLO"
        );
    }

    #[test]
    fn timeout_text_detection() {
        assert!(is_timeout_text("timed out reading response"));
        assert!(is_timeout_text("Network Error: deadline exceeded"));
        assert!(!is_timeout_text("Dns Failed: no such host"));
    }

    #[test]
    fn empty_matches_and_zero_length_insertion() {
        assert_eq!(apply_matches("héllo 😀", vec![]), "héllo 😀");
        assert_eq!(apply_matches("ac", vec![m(1, 0, "b")]), "abc");
    }

    #[test]
    fn default_request_fields_are_identical_to_the_historical_request() {
        // Byte-identical default: text, language=en-US, level=picky, no apiKey.
        assert_eq!(
            build_form_fields("helo", "en-US", Severity::Picky, ""),
            vec![("text", "helo"), ("language", "en-US"), ("level", "picky"),]
        );
    }

    #[test]
    fn standard_severity_omits_the_level_field_entirely() {
        assert_eq!(
            build_form_fields("helo", "en-US", Severity::Standard, ""),
            vec![("text", "helo"), ("language", "en-US")]
        );
    }

    #[test]
    fn api_key_field_is_sent_only_when_non_empty() {
        assert_eq!(
            build_form_fields("helo", "en-US", Severity::Picky, "key-123"),
            vec![
                ("text", "helo"),
                ("language", "en-US"),
                ("level", "picky"),
                ("apiKey", "key-123"),
            ]
        );
        // Whitespace-only counts as empty and is omitted.
        assert!(
            !build_form_fields("helo", "en-US", Severity::Picky, "  ")
                .iter()
                .any(|(name, _)| *name == "apiKey")
        );
    }

    #[test]
    fn language_is_passed_through_and_empty_falls_back_to_en_us() {
        assert_eq!(
            build_form_fields("hallo", "de-DE", Severity::Picky, ""),
            vec![("text", "hallo"), ("language", "de-DE"), ("level", "picky"),]
        );
        assert_eq!(
            build_form_fields("helo", "", Severity::Picky, ""),
            vec![("text", "helo"), ("language", "en-US"), ("level", "picky"),]
        );
    }

    #[test]
    fn endpoint_resolution_defaults_and_trims() {
        assert_eq!(resolve_endpoint(""), DEFAULT_ENDPOINT);
        assert_eq!(resolve_endpoint("   "), DEFAULT_ENDPOINT);
        assert_eq!(
            resolve_endpoint(" https://example.com/v2/check "),
            "https://example.com/v2/check"
        );
        // Loopback HTTP (self-hosted) is preserved...
        assert_eq!(
            resolve_endpoint("http://localhost:8010/v2/check"),
            "http://localhost:8010/v2/check"
        );
        // ...but remote plain-HTTP and userinfo-bearing URLs fall back to
        // the built-in endpoint (capture-time defense in depth).
        assert_eq!(
            resolve_endpoint("http://example.com/v2/check"),
            DEFAULT_ENDPOINT
        );
        assert_eq!(
            resolve_endpoint("https://user:pass@example.com/v2/check"),
            DEFAULT_ENDPOINT
        );
    }

    #[test]
    fn http_status_messages_are_distinct_and_actionable() {
        assert!(status_error_message(401).contains("invalid API key"));
        assert!(status_error_message(403).contains("invalid API key"));
        assert!(status_error_message(429).contains("rate limited"));
        assert!(status_error_message(429).contains("try again shortly"));
        assert!(status_error_message(500).contains("500"));
        assert!(status_error_message(302).contains("302"));
    }

    #[test]
    fn provider_uses_custom_endpoint_and_fields() {
        let provider = LanguageToolProvider::new(
            "key-123".to_string(),
            "https://example.com/v2/check".to_string(),
            Severity::Standard,
            "es-ES".to_string(),
        );
        assert_eq!(provider.endpoint(), "https://example.com/v2/check");
        assert_eq!(
            provider.form_fields("hola"),
            vec![
                ("text", "hola"),
                ("language", "es-ES"),
                ("apiKey", "key-123"),
            ]
        );
    }
}
