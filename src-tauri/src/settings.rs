use serde::{Deserialize, Serialize};
use std::fmt;
use tauri::AppHandle;
use tauri_plugin_store::StoreExt;

/// Grammar-check severity, mirroring LanguageTool's `level` parameter.
///
/// Serialized as `"picky"` or `"standard"` in `settings.json` and in the
/// values exchanged with the frontend.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// Stricter checking: sends `level=picky` (the historical behavior).
    #[default]
    Picky,
    /// LanguageTool's default mode: omits the `level` form field entirely.
    Standard,
}

impl Severity {
    /// Parse a severity string from the settings UI / persisted JSON.
    ///
    /// Accepts `"picky"` and `"standard"` (case-insensitive, surrounding
    /// whitespace ignored). Anything else is rejected rather than silently
    /// coerced, so a bad value can never change checking behavior unnoticed.
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.trim().to_ascii_lowercase().as_str() {
            "picky" => Ok(Self::Picky),
            "standard" => Ok(Self::Standard),
            other => Err(format!(
                "invalid severity {other:?}: expected \"picky\" or \"standard\""
            )),
        }
    }

    /// The persisted/UI spelling of this severity.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Picky => "picky",
            Self::Standard => "standard",
        }
    }
}

/// Persisted application settings (hotkey plus grammar-check options).
///
/// Every field has a serde default, so a `settings.json` written by an older
/// version (which only stored `capture`) still deserializes, with the new
/// fields taking their defaults.
#[derive(Clone, Serialize, Deserialize)]
pub struct AppSettings {
    #[serde(default = "default_capture")]
    pub capture: String,
    /// Optional LanguageTool API key; empty means "send no `apiKey` field".
    #[serde(default)]
    pub api_key: String,
    /// Optional custom check endpoint; empty means the built-in
    /// `https://api.languagetool.org/v2/check`.
    #[serde(default)]
    pub endpoint: String,
    /// Check strictness; defaults to [`Severity::Picky`], preserving the
    /// historical `level=picky` behavior.
    #[serde(default)]
    pub severity: Severity,
    /// LanguageTool language code (e.g. `"en-US"`).
    #[serde(default = "default_language")]
    pub language: String,
}

fn default_capture() -> String {
    "ctrl+alt+f".to_string()
}

fn default_language() -> String {
    "en-US".to_string()
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            capture: default_capture(),
            api_key: String::new(),
            endpoint: String::new(),
            severity: Severity::default(),
            language: default_language(),
        }
    }
}

/// Manual `Debug` so neither the API key nor the endpoint can leak into
/// logs via `{:?}` (a non-empty key shows only as `"<redacted>"`; the
/// endpoint is omitted entirely because credentials could live in its
/// userinfo).
impl fmt::Debug for AppSettings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AppSettings")
            .field("capture", &self.capture)
            .field(
                "api_key",
                &if self.api_key.is_empty() {
                    "<empty>"
                } else {
                    "<redacted>"
                },
            )
            .field("severity", &self.severity)
            .field("language", &self.language)
            .finish()
    }
}

/// Whether `language` is a plausible LanguageTool language code:
/// `^[A-Za-z-]+$`, at most 20 characters (after trimming). Anything else —
/// e.g. a hand-edited `settings.json` or a raw JS invoke — is rejected.
pub fn is_valid_language(language: &str) -> bool {
    let language = language.trim();
    !language.is_empty()
        && language.len() <= 20
        && language
            .bytes()
            .all(|b| b.is_ascii_alphabetic() || b == b'-')
}

/// The trimmed `language` if valid, otherwise the default `"en-US"`.
pub fn sanitize_language(language: &str) -> String {
    let language = language.trim();
    if is_valid_language(language) {
        language.to_string()
    } else {
        default_language()
    }
}

/// Whether `endpoint` is an acceptable custom check endpoint.
///
/// Empty (after trimming) is valid and means "built-in endpoint". Otherwise
/// the endpoint must be an `https://` URL (any host), or an `http://` URL
/// whose host is loopback (`localhost`, `127.0.0.1`, `[::1]`) — plain HTTP
/// to a remote host would send selected text and the API key in cleartext.
/// Whitespace/control characters and userinfo (`user:pass@`) are rejected,
/// as are a missing host and a malformed port. Hand-parsed (no URL crate).
pub fn is_valid_endpoint(endpoint: &str) -> bool {
    let endpoint = endpoint.trim();
    if endpoint.is_empty() {
        return true;
    }
    if endpoint
        .chars()
        .any(|c| c.is_whitespace() || c.is_control())
    {
        return false;
    }
    let (is_https, rest) = if let Some(rest) = endpoint
        .get(..8)
        .filter(|p| p.eq_ignore_ascii_case("https://"))
        .map(|_| &endpoint[8..])
    {
        (true, rest)
    } else if let Some(rest) = endpoint
        .get(..7)
        .filter(|p| p.eq_ignore_ascii_case("http://"))
        .map(|_| &endpoint[7..])
    {
        (false, rest)
    } else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    // No empty authority, and no userinfo credentials (`user:pass@host`).
    if authority.is_empty() || authority.contains('@') {
        return false;
    }
    // Parse host and optional port (validating the port when present).
    enum Host<'a> {
        Named(&'a str),
        Ipv6(&'a str),
    }
    let (host, port): (Host<'_>, Option<&str>) =
        if let Some(after_bracket) = authority.strip_prefix('[') {
            let Some(end) = after_bracket.find(']') else {
                return false;
            };
            let inside = &after_bracket[..end];
            let tail = &after_bracket[end + 1..];
            let port = if tail.is_empty() {
                None
            } else if let Some(port) = tail.strip_prefix(':') {
                Some(port)
            } else {
                return false;
            };
            if inside.is_empty()
                || !inside
                    .chars()
                    .all(|c| c.is_ascii_hexdigit() || c == ':' || c == '.')
            {
                return false;
            }
            (Host::Ipv6(inside), port)
        } else {
            if authority.contains(['[', ']']) {
                return false;
            }
            match authority.split_once(':') {
                Some((host, port)) => {
                    if port.contains(':') {
                        return false;
                    }
                    (Host::Named(host), Some(port))
                }
                None => (Host::Named(authority), None),
            }
        };
    if let Some(port) = port
        && (port.is_empty()
            || !port.bytes().all(|b| b.is_ascii_digit())
            || port.parse::<u16>().is_err())
    {
        return false;
    }
    match host {
        Host::Ipv6(inside) => {
            // IPv6 literals are only ever used for loopback here.
            is_https || inside == "::1"
        }
        Host::Named(host) => {
            if host.is_empty()
                || !host
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-' || b == b'_')
            {
                return false;
            }
            if is_https {
                return true;
            }
            let host = host.strip_suffix('.').unwrap_or(host);
            host.eq_ignore_ascii_case("localhost") || host == "127.0.0.1"
        }
    }
}

/// The trimmed `endpoint` if valid, otherwise `""` (the built-in endpoint).
pub fn sanitize_endpoint(endpoint: &str) -> String {
    let endpoint = endpoint.trim();
    if is_valid_endpoint(endpoint) {
        endpoint.to_string()
    } else {
        String::new()
    }
}

/// Settings as exposed to the frontend.
///
/// Deliberately contains **no** `api_key` field: the stored key never leaves
/// Rust. The UI learns only whether a key is set (`api_key_set`) and can
/// replace/clear it via the update command's `api_key: Option<String>`.
/// The endpoint is omitted from any `Debug` output for the same
/// credential-in-URL reason as [`AppSettings`].
#[derive(Clone, Serialize)]
pub struct AppSettingsView {
    pub capture: String,
    pub api_key_set: bool,
    pub endpoint: String,
    pub severity: Severity,
    pub language: String,
}

impl AppSettingsView {
    /// Build the frontend view of `settings`, sanitizing the endpoint and
    /// language (defense in depth; [`load`] already sanitizes).
    pub fn from_settings(settings: &AppSettings) -> Self {
        Self {
            capture: settings.capture.clone(),
            api_key_set: !settings.api_key.is_empty(),
            endpoint: sanitize_endpoint(&settings.endpoint),
            severity: settings.severity,
            language: sanitize_language(&settings.language),
        }
    }
}

const STORE_KEY: &str = "hotkeys";

/// Build settings from the persisted JSON value, tolerating each field
/// independently: a bad `severity` (or endpoint/language) falls back to its
/// default without discarding the other fields. Parse problems are logged,
/// but never the API key or the endpoint value itself.
fn settings_from_value(value: &serde_json::Value) -> AppSettings {
    let mut settings = AppSettings::default();
    let Some(obj) = value.as_object() else {
        return settings;
    };
    if let Some(capture) = obj.get("capture").and_then(|v| v.as_str()) {
        settings.capture = capture.to_string();
    }
    if let Some(api_key) = obj.get("api_key").and_then(|v| v.as_str()) {
        settings.api_key = api_key.to_string();
    }
    if let Some(endpoint) = obj.get("endpoint").and_then(|v| v.as_str()) {
        let sanitized = sanitize_endpoint(endpoint);
        if sanitized.is_empty() && !endpoint.trim().is_empty() {
            eprintln!("stored endpoint is invalid; falling back to the built-in endpoint");
        }
        settings.endpoint = sanitized;
    }
    match obj.get("severity") {
        None => {}
        Some(value) => match value
            .as_str()
            .map(Severity::parse)
            .unwrap_or_else(|| Err("stored severity is not a string".to_string()))
        {
            Ok(severity) => settings.severity = severity,
            Err(e) => eprintln!("stored severity unusable ({e}); falling back to picky"),
        },
    }
    if let Some(language) = obj.get("language").and_then(|v| v.as_str()) {
        if is_valid_language(language) {
            settings.language = language.trim().to_string();
        } else {
            eprintln!("stored language is invalid; falling back to en-US");
        }
    }
    settings
}

pub fn load(app: &AppHandle) -> AppSettings {
    let store = match app.store("settings.json") {
        Ok(s) => s,
        Err(e) => {
            eprintln!("failed to open store: {e}");
            return AppSettings::default();
        }
    };
    store
        .get(STORE_KEY)
        .map(|v| settings_from_value(&v))
        .unwrap_or_default()
}

pub fn save(app: &AppHandle, settings: &AppSettings) -> Result<(), String> {
    let store = app.store("settings.json").map_err(|e| e.to_string())?;
    let value = serde_json::to_value(settings).map_err(|e| e.to_string())?;
    store.set(STORE_KEY, value);
    store.save().map_err(|e| e.to_string())?;
    Ok(())
}

/// Resolve the settings to persist from the previously stored settings and
/// the values submitted by the settings UI.
///
/// Pure (no `AppHandle`), so the command's preservation/validation rules
/// are unit-testable:
///
/// * `api_key: None` keeps the previously stored key (the UI never receives
///   it, so an untouched password field must not clear it);
///   `Some("")` clears it; `Some(k)` replaces it (trimmed).
/// * The endpoint and language are validated **before** anything is
///   persisted, mirroring how the caller validates the shortcut: a trimmed-
///   empty endpoint means the built-in endpoint, `https://` is always OK,
///   `http://` is loopback-only (see [`is_valid_endpoint`]); the language
///   must pass [`is_valid_language`]. Error messages never echo the API key
///   or the endpoint.
pub fn apply_draft(
    previous: &AppSettings,
    capture: String,
    api_key: Option<String>,
    endpoint: String,
    severity: Severity,
    language: String,
) -> Result<AppSettings, String> {
    let endpoint = endpoint.trim().to_string();
    if !is_valid_endpoint(&endpoint) {
        return Err(
            "endpoint must be an https URL (or an http loopback URL), or empty for the built-in endpoint"
                .to_string(),
        );
    }
    let language = language.trim().to_string();
    if !is_valid_language(&language) {
        return Err(
            "language must be a language code like \"en-US\" (letters and hyphens, at most 20 characters)"
                .to_string(),
        );
    }
    Ok(AppSettings {
        capture,
        api_key: match api_key {
            None => previous.api_key.clone(),
            Some(key) => key.trim().to_string(),
        },
        endpoint,
        severity,
        language,
        // NOTE: every field is named above; there is no `..previous`
        // shorthand because the key resolution needs `previous` explicitly.
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_previous_behavior() {
        let settings = AppSettings::default();
        assert_eq!(settings.capture, "ctrl+alt+f");
        assert_eq!(settings.api_key, "");
        assert_eq!(settings.endpoint, "");
        assert_eq!(settings.severity, Severity::Picky);
        assert_eq!(settings.language, "en-US");
    }

    #[test]
    fn old_settings_without_new_fields_deserialize_with_defaults() {
        // Shape written by versions before api_key/endpoint/severity/language.
        let settings: AppSettings =
            serde_json::from_str(r#"{"capture":"ctrl+shift+g"}"#).expect("old JSON parses");
        assert_eq!(settings.capture, "ctrl+shift+g");
        assert_eq!(settings.api_key, "");
        assert_eq!(settings.endpoint, "");
        assert_eq!(settings.severity, Severity::Picky);
        assert_eq!(settings.language, "en-US");
    }

    #[test]
    fn full_settings_round_trip() {
        let settings = AppSettings {
            capture: "ctrl+alt+f".to_string(),
            api_key: "secret-key".to_string(),
            endpoint: "https://example.com/v2/check".to_string(),
            severity: Severity::Standard,
            language: "de-DE".to_string(),
        };
        let json = serde_json::to_string(&settings).expect("serializes");
        let parsed: AppSettings = serde_json::from_str(&json).expect("deserializes");
        assert_eq!(parsed.capture, "ctrl+alt+f");
        assert_eq!(parsed.api_key, "secret-key");
        assert_eq!(parsed.endpoint, "https://example.com/v2/check");
        assert_eq!(parsed.severity, Severity::Standard);
        assert_eq!(parsed.language, "de-DE");
    }

    #[test]
    fn serialized_severity_spellings_are_picky_and_standard() {
        let picky = serde_json::to_string(&Severity::Picky).unwrap();
        let standard = serde_json::to_string(&Severity::Standard).unwrap();
        assert_eq!(picky, "\"picky\"");
        assert_eq!(standard, "\"standard\"");
        assert_eq!(Severity::Picky.as_str(), "picky");
        assert_eq!(Severity::Standard.as_str(), "standard");
    }

    #[test]
    fn severity_parse_accepts_ui_values_and_rejects_unknown() {
        assert_eq!(Severity::parse("picky"), Ok(Severity::Picky));
        assert_eq!(Severity::parse("standard"), Ok(Severity::Standard));
        assert_eq!(Severity::parse(" Picky "), Ok(Severity::Picky));
        assert_eq!(Severity::parse("STANDARD"), Ok(Severity::Standard));
        assert!(Severity::parse("").is_err());
        assert!(Severity::parse("strict").is_err());
    }

    #[test]
    fn debug_output_never_contains_the_api_key_or_endpoint() {
        let settings = AppSettings {
            api_key: "super-secret-value".to_string(),
            endpoint: "https://user:hunter2@example.com/v2/check".to_string(),
            ..AppSettings::default()
        };
        let rendered = format!("{settings:?}");
        assert!(!rendered.contains("super-secret-value"));
        assert!(!rendered.contains("hunter2"));
        assert!(!rendered.contains("example.com"));
        assert!(rendered.contains("<redacted>"));
    }

    #[test]
    fn tolerant_load_bad_severity_preserves_the_other_fields() {
        let value: serde_json::Value = serde_json::from_str(
            r#"{"capture":"ctrl+shift+g","api_key":"key-123","endpoint":"https://example.com/v2/check","severity":"banana","language":"de-DE"}"#,
        )
        .unwrap();
        let settings = settings_from_value(&value);
        assert_eq!(settings.capture, "ctrl+shift+g");
        assert_eq!(settings.api_key, "key-123");
        assert_eq!(settings.endpoint, "https://example.com/v2/check");
        assert_eq!(settings.severity, Severity::Picky);
        assert_eq!(settings.language, "de-DE");
    }

    #[test]
    fn tolerant_load_invalid_endpoint_and_language_fall_back() {
        let value: serde_json::Value = serde_json::from_str(
            r#"{"capture":"ctrl+alt+f","endpoint":"http://example.com/v2/check","language":"en_us!!","severity":"standard"}"#,
        )
        .unwrap();
        let settings = settings_from_value(&value);
        assert_eq!(settings.endpoint, "");
        assert_eq!(settings.language, "en-US");
        // A valid field alongside the bad ones still survives.
        assert_eq!(settings.severity, Severity::Standard);
    }

    #[test]
    fn endpoint_validation_rules() {
        // Empty means the built-in endpoint.
        assert!(is_valid_endpoint(""));
        assert!(is_valid_endpoint("  "));
        // HTTPS to any host.
        assert!(is_valid_endpoint("https://api.languagetool.org/v2/check"));
        assert!(is_valid_endpoint("https://example.com:8443/v2/check"));
        assert!(is_valid_endpoint("https://192.168.1.5/v2/check"));
        // HTTP only for loopback (self-hosted LanguageTool).
        assert!(is_valid_endpoint("http://localhost:8010/v2/check"));
        assert!(is_valid_endpoint("http://127.0.0.1:8010/v2/check"));
        assert!(is_valid_endpoint("http://[::1]:8010/v2/check"));
        assert!(!is_valid_endpoint("http://example.com/v2/check"));
        assert!(!is_valid_endpoint("http://192.168.1.5/v2/check"));
        // Userinfo credentials, whitespace, missing host, bad port, wrong scheme.
        assert!(!is_valid_endpoint("https://user:pass@example.com/v2/check"));
        assert!(!is_valid_endpoint("https://user@example.com/v2/check"));
        assert!(!is_valid_endpoint("https://exam ple.com/v2/check"));
        assert!(!is_valid_endpoint("https:///v2/check"));
        assert!(!is_valid_endpoint("https://example.com:abc/v2/check"));
        assert!(!is_valid_endpoint("https://example.com:99999/v2/check"));
        assert!(!is_valid_endpoint("ftp://example.com/v2/check"));
        assert!(!is_valid_endpoint("example.com/v2/check"));
        // Sanitizing trims a valid endpoint and drops an invalid one.
        assert_eq!(
            sanitize_endpoint(" https://example.com/v2/check "),
            "https://example.com/v2/check"
        );
        assert_eq!(sanitize_endpoint("http://example.com/v2/check"), "");
    }

    #[test]
    fn language_validation_rules() {
        assert!(is_valid_language("en-US"));
        assert!(is_valid_language("zh-CN"));
        assert!(is_valid_language("en"));
        assert!(!is_valid_language(""));
        assert!(!is_valid_language("en_us"));
        assert!(!is_valid_language("en-US;DROP"));
        assert!(!is_valid_language("abcdefghijklmnopqrstu")); // 21 chars
        assert_eq!(sanitize_language(" de-DE "), "de-DE");
        assert_eq!(sanitize_language("en_us"), "en-US");
    }

    #[test]
    fn frontend_view_never_contains_the_api_key() {
        let settings = AppSettings {
            api_key: "super-secret-value".to_string(),
            ..AppSettings::default()
        };
        let view = AppSettingsView::from_settings(&settings);
        assert!(view.api_key_set);
        let json = serde_json::to_string(&view).unwrap();
        assert!(!json.contains("super-secret-value"));
        assert!(!json.contains("api_key\"")); // no api_key field at all
        assert!(json.contains("\"api_key_set\":true"));
        let unset = AppSettingsView::from_settings(&AppSettings::default());
        assert!(!unset.api_key_set);
    }

    fn previous_settings() -> AppSettings {
        AppSettings {
            capture: "ctrl+alt+f".to_string(),
            api_key: "old-key".to_string(),
            endpoint: "https://example.com/v2/check".to_string(),
            severity: Severity::Standard,
            language: "de-DE".to_string(),
        }
    }

    #[test]
    fn apply_draft_hotkey_only_change_preserves_all_other_fields() {
        // What a hotkey-only save submits: no api_key (None = keep), plus
        // the unchanged endpoint/severity/language echoed back by the UI.
        let next = apply_draft(
            &previous_settings(),
            "ctrl+shift+g".to_string(),
            None,
            "https://example.com/v2/check".to_string(),
            Severity::Standard,
            "de-DE".to_string(),
        )
        .expect("valid draft applies");
        assert_eq!(next.capture, "ctrl+shift+g");
        assert_eq!(next.api_key, "old-key");
        assert_eq!(next.endpoint, "https://example.com/v2/check");
        assert_eq!(next.severity, Severity::Standard);
        assert_eq!(next.language, "de-DE");
    }

    #[test]
    fn apply_draft_api_key_none_keeps_some_empty_clears_some_value_replaces() {
        let previous = previous_settings();
        let kept = apply_draft(
            &previous,
            previous.capture.clone(),
            None,
            String::new(),
            Severity::Picky,
            "en-US".to_string(),
        )
        .unwrap();
        assert_eq!(kept.api_key, "old-key");

        let cleared = apply_draft(
            &previous,
            previous.capture.clone(),
            Some(String::new()),
            String::new(),
            Severity::Picky,
            "en-US".to_string(),
        )
        .unwrap();
        assert_eq!(cleared.api_key, "");

        let replaced = apply_draft(
            &previous,
            previous.capture.clone(),
            Some("  new-key  ".to_string()),
            String::new(),
            Severity::Picky,
            "en-US".to_string(),
        )
        .unwrap();
        assert_eq!(replaced.api_key, "new-key");
    }

    #[test]
    fn apply_draft_rejects_invalid_endpoint_and_language_before_persist() {
        let previous = previous_settings();
        // Remote plain-HTTP endpoint: rejected (loopback HTTP is fine).
        assert!(
            apply_draft(
                &previous,
                previous.capture.clone(),
                None,
                "http://example.com/v2/check".to_string(),
                Severity::Picky,
                "en-US".to_string(),
            )
            .is_err()
        );
        assert!(
            apply_draft(
                &previous,
                previous.capture.clone(),
                None,
                "http://localhost:8010/v2/check".to_string(),
                Severity::Picky,
                "en-US".to_string(),
            )
            .is_ok()
        );
        // Userinfo-bearing endpoint: rejected, and the error must not echo it.
        let err = apply_draft(
            &previous,
            previous.capture.clone(),
            None,
            "https://user:hunter2@example.com/v2/check".to_string(),
            Severity::Picky,
            "en-US".to_string(),
        )
        .expect_err("userinfo endpoint rejected");
        assert!(!err.contains("hunter2"));
        // Invalid language: rejected.
        assert!(
            apply_draft(
                &previous,
                previous.capture.clone(),
                None,
                String::new(),
                Severity::Picky,
                "en_us!!".to_string(),
            )
            .is_err()
        );
    }
}
