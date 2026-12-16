use serde::Deserialize;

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

/// Socket connect timeout for [`check_and_correct`].
const LT_CONNECT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);
/// Overall request timeout (DNS + connect + send + read) for [`check_and_correct`].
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
/// DNS failure), so [`check_and_correct`] can log it distinctly.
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

pub fn check_and_correct(text: &str) -> Result<String, String> {
    // Explicit timeouts: ureq's default agent bounds the connect phase but
    // leaves reads unbounded, so a hung LanguageTool could block forever.
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(LT_CONNECT_TIMEOUT)
        .timeout(LT_REQUEST_TIMEOUT)
        .build();

    let resp = agent
        .post("https://api.languagetool.org/v2/check")
        .send_form(&[
            ("text", text),
            ("language", "en-US"),
            ("level", "picky"),
        ])
        .map_err(|e| {
            if is_timeout(&e) {
                format!(
                    "LanguageTool API timed out (connect {LT_CONNECT_TIMEOUT:?}, overall {LT_REQUEST_TIMEOUT:?}): {e}"
                )
            } else {
                format!("LanguageTool API failed: {e}")
            }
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
}
