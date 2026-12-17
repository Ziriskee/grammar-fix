//! Grammar-engine provider seam.
//!
//! [`GrammarEngine`] is a closed enum of grammar engines: today only the
//! LanguageTool cloud client ([`crate::languagetool`]). Adding a future
//! local/offline engine means adding a variant — the exhaustive `match` in
//! [`GrammarEngine::check_and_correct`] then forces wiring it up. Enum-only
//! dispatch (no trait, no plugin loading) is deliberate for a closed set of
//! one-current-plus-one-future implementations.

use crate::languagetool::LanguageToolProvider;
use crate::settings::AppSettings;

/// The grammar engine selected for a capture.
///
/// Constructed (owned, `Send`) from the persisted [`AppSettings`] inside
/// the capture thread at capture time (see
/// [`GrammarEngine::from_settings`]), so settings changes take effect on
/// the next hotkey press without a restart.
pub enum GrammarEngine {
    /// LanguageTool over HTTP (`POST` to the configured endpoint).
    LanguageTool(LanguageToolProvider),
}

impl GrammarEngine {
    /// Build the engine for `settings`, moving its fields into the provider
    /// (no clones of the endpoint/API-key/language strings).
    pub fn from_settings(settings: AppSettings) -> Self {
        Self::LanguageTool(LanguageToolProvider::new(
            settings.api_key,
            settings.endpoint,
            settings.severity,
            settings.language,
        ))
    }

    /// Return `text` with grammar/spelling corrections applied, or a
    /// user-facing explanation of why the check failed.
    pub fn check_and_correct(&self, text: &str) -> Result<String, String> {
        match self {
            Self::LanguageTool(provider) => provider.check_and_correct(text),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Severity;

    #[test]
    fn from_default_settings_uses_builtin_endpoint_picky_and_en_us() {
        let engine = GrammarEngine::from_settings(AppSettings::default());
        let GrammarEngine::LanguageTool(provider) = &engine;
        assert_eq!(provider.endpoint(), "https://api.languagetool.org/v2/check");
        assert_eq!(
            provider.form_fields("helo"),
            vec![("text", "helo"), ("language", "en-US"), ("level", "picky"),]
        );
    }

    #[test]
    fn from_settings_carries_custom_endpoint_key_severity_and_language() {
        let settings = AppSettings {
            api_key: "key-123".to_string(),
            endpoint: "https://example.com/v2/check".to_string(),
            severity: Severity::Standard,
            language: "fr-FR".to_string(),
            ..AppSettings::default()
        };
        let engine = GrammarEngine::from_settings(settings);
        let GrammarEngine::LanguageTool(provider) = &engine;
        assert_eq!(provider.endpoint(), "https://example.com/v2/check");
        // Standard severity omits `level`; the API key is sent as `apiKey`.
        assert_eq!(
            provider.form_fields("bonjour"),
            vec![
                ("text", "bonjour"),
                ("language", "fr-FR"),
                ("apiKey", "key-123"),
            ]
        );
    }
}
