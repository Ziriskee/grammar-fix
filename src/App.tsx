import { useEffect, useState, type CSSProperties } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  disable as disableAutostart,
  enable as enableAutostart,
  isEnabled as isAutostartEnabled,
} from "@tauri-apps/plugin-autostart";
import { HotkeyInput } from "./HotkeyInput";
import { PopupView } from "./PopupView";

type Severity = "picky" | "standard";

/**
 * Settings as returned by the backend. Deliberately has no `api_key` field:
 * the stored key never leaves Rust — the UI only learns whether one is set
 * (`api_key_set`) and can keep/replace/clear it via the update command's
 * tri-state `apiKey` argument (null = keep, "" = clear, value = replace).
 */
interface AppSettings {
  capture: string;
  api_key_set: boolean;
  endpoint: string;
  severity: Severity;
  language: string;
}

const DEFAULT_ENDPOINT = "https://api.languagetool.org/v2/check";

/** One completed paste as returned by the backend (N12). */
interface HistoryItem {
  original: string;
  applied: string;
  at_ms: number;
}

/** Trim long selections for the history list without hiding the change. */
function truncateForHistory(text: string): string {
  const clean = text.replace(/\s+/g, " ").trim();
  return clean.length > 52 ? `${clean.slice(0, 49)}…` : clean;
}

const LANGUAGES: ReadonlyArray<{ value: string; label: string }> = [
  { value: "en-US", label: "English (US)" },
  { value: "en-GB", label: "English (UK)" },
  { value: "en-AU", label: "English (Australia)" },
  { value: "en-CA", label: "English (Canada)" },
  { value: "en-NZ", label: "English (New Zealand)" },
  { value: "en-ZA", label: "English (South Africa)" },
  { value: "de-DE", label: "German" },
  { value: "fr-FR", label: "French" },
  { value: "es-ES", label: "Spanish" },
  { value: "pt-BR", label: "Portuguese (Brazil)" },
  { value: "it-IT", label: "Italian" },
  { value: "nl-NL", label: "Dutch" },
  { value: "pl-PL", label: "Polish" },
  { value: "ru-RU", label: "Russian" },
  { value: "zh-CN", label: "Chinese (Simplified)" },
];

// Styles matching HotkeyInput's label/input treatment.
const labelStyle: CSSProperties = {
  display: "block",
  marginBottom: "0.5rem",
  fontWeight: "600",
  fontSize: "0.9rem",
  color: "#333",
};

const inputStyle: CSSProperties = {
  padding: "0.6rem 0.75rem",
  border: "1px solid #ccc",
  borderRadius: "6px",
  backgroundColor: "#fff",
  fontSize: "0.95rem",
  color: "#111",
  width: "100%",
  boxSizing: "border-box",
};

const hintStyle: CSSProperties = {
  fontSize: "0.8rem",
  color: "#666",
  marginTop: "0.25rem",
};

const fieldErrorStyle: CSSProperties = {
  fontSize: "0.8rem",
  color: "#c62828",
  marginTop: "0.25rem",
};

function isLoopbackHost(hostname: string): boolean {
  const host = hostname.toLowerCase().replace(/\.$/, "");
  return (
    host === "localhost" ||
    host === "127.0.0.1" ||
    host === "[::1]" ||
    host === "::1"
  );
}

/**
 * Mirror of the Rust-side endpoint validation (settings are re-validated
 * before persisting there too): empty = built-in endpoint; https to any
 * host; http only for loopback; no whitespace/control characters; no
 * userinfo credentials. Returns the inline error message, or undefined.
 */
function endpointValidationError(value: string): string | undefined {
  const endpoint = value.trim();
  if (!endpoint) return undefined;
  if (/[\s\u0000-\u001f\u007f]/.test(endpoint)) {
    return "Endpoint must not contain whitespace or control characters.";
  }
  let url: URL;
  try {
    url = new URL(endpoint);
  } catch {
    return "Enter a valid endpoint URL, or leave this empty to use the built-in endpoint.";
  }
  if (url.protocol !== "https:" && url.protocol !== "http:") {
    return "Endpoint must be an https URL (or an http loopback URL), or empty for the built-in endpoint.";
  }
  if (!url.hostname) {
    return "Enter a valid endpoint URL, or leave this empty to use the built-in endpoint.";
  }
  if (url.username || url.password) {
    return "Endpoint must not contain credentials (user:pass@host).";
  }
  if (url.protocol === "http:" && !isLoopbackHost(url.hostname)) {
    return "Plain http is only allowed for loopback hosts (localhost, 127.0.0.1, [::1]) — use https for remote endpoints.";
  }
  return undefined;
}

function MainSettings() {
  const [settings, setSettings] = useState<AppSettings | null>(null);
  const [draft, setDraft] = useState<AppSettings>({
    capture: "",
    api_key_set: false,
    endpoint: "",
    severity: "picky",
    language: "en-US",
  });
  // Tri-state API-key draft: null = untouched (keep the stored key);
  // a string = the user typed a replacement ("" after explicit clearing
  // semantics handled via clearApiKey below). Starts empty by design —
  // the stored key is never sent to, or held by, the frontend.
  const [apiKeyDraft, setApiKeyDraft] = useState<string | null>(null);
  const [clearApiKey, setClearApiKey] = useState(false);
  const [endpointError, setEndpointError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);
  // Launch-at-startup real state; null until loaded from the OS.
  const [autostart, setAutostart] = useState<boolean | null>(null);
  const [autostartBusy, setAutostartBusy] = useState(false);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState(false);
  // N12 paste history: session-only, newest first (backend order).
  const [history, setHistory] = useState<HistoryItem[]>([]);
  const [undoing, setUndoing] = useState(false);
  const [undoError, setUndoError] = useState<string | null>(null);

  const refreshHistory = async () => {
    try {
      setHistory(await invoke<HistoryItem[]>("get_paste_history"));
    } catch {
      // The list is non-critical: on failure it simply stays as-is.
    }
  };

  useEffect(() => {
    void refreshHistory();
    // Refresh whenever the window regains focus: a paste made while
    // Settings sits in the background must appear when the user comes
    // back (mount alone would show a stale, empty list forever).
    let unlisten: (() => void) | undefined;
    void getCurrentWindow()
      .onFocusChanged((event) => {
        if (event.payload) void refreshHistory();
      })
      .then((f) => {
        unlisten = f;
      })
      .catch(() => {
        // Focus tracking is a convenience; the mount fetch still ran.
      });
    return () => unlisten?.();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  useEffect(() => {
    invoke<AppSettings>("get_hotkey_settings")
      .then((res) => {
        setSettings(res);
        setDraft(res);
        setLoading(false);
      })
      .catch((err) => {
        setError(`Failed to load settings: ${err}`);
        setLoading(false);
      });
  }, []);

  useEffect(() => {
    isAutostartEnabled()
      .then((enabled) => setAutostart(enabled))
      .catch((err) => {
        setError(`Failed to load launch-at-startup setting: ${err}`);
      });
  }, []);

  // Applies immediately (independent of the hotkey Save & Apply draft) and
  // reflects the real OS state; on failure it re-reads that state.
  const handleAutostartToggle = async () => {
    if (autostart === null || autostartBusy) return;
    setAutostartBusy(true);
    setError(null);
    setSuccess(false);
    try {
      if (autostart) {
        await disableAutostart();
        setAutostart(false);
      } else {
        await enableAutostart();
        setAutostart(true);
      }
    } catch (err) {
      setError(
        `Failed to ${autostart ? "disable" : "enable"} launch at startup: ${err}`,
      );
      try {
        setAutostart(await isAutostartEnabled());
      } catch {
        // Keep the previous state if re-reading also fails.
      }
    } finally {
      setAutostartBusy(false);
    }
  };

  const handleUndo = async () => {
    setUndoing(true);
    setUndoError(null);
    try {
      // Restores the target window's focus and pastes the original over
      // the correction — the Settings window ends up behind it by design.
      await invoke("undo_last_paste");
      await refreshHistory();
    } catch (err) {
      setUndoError(`Undo failed: ${err}`);
    } finally {
      setUndoing(false);
    }
  };

  const handleSave = async () => {
    const validationError = endpointValidationError(draft.endpoint);
    if (validationError) {
      setEndpointError(validationError);
      setError(null);
      setSuccess(false);
      return;
    }
    setEndpointError(null);

    // Tri-state: untouched + not clearing => null (keep stored key);
    // clearing => "" ; typed replacement => its trimmed value.
    const apiKeyToSend: string | null = clearApiKey
      ? ""
      : apiKeyDraft === null
        ? null
        : apiKeyDraft.trim();
    const nextSettings: AppSettings = {
      ...draft,
      endpoint: draft.endpoint.trim(),
      api_key_set:
        apiKeyToSend === null ? draft.api_key_set : apiKeyToSend !== "",
    };

    setSaving(true);
    setError(null);
    setSuccess(false);
    try {
      await invoke("update_hotkey_settings", {
        capture: nextSettings.capture,
        apiKey: apiKeyToSend,
        endpoint: nextSettings.endpoint,
        severity: nextSettings.severity,
        language: nextSettings.language,
      });
      setSettings(nextSettings);
      setDraft(nextSettings);
      // Never retain the typed key in state after a successful save.
      setApiKeyDraft(null);
      setClearApiKey(false);
      setSuccess(true);
      setTimeout(() => setSuccess(false), 3000);
    } catch (err) {
      setError(`Failed to save: ${err}`);
    } finally {
      setSaving(false);
    }
  };

  if (loading) {
    return (
      <div style={{ padding: "2rem", fontFamily: "system-ui, sans-serif" }}>
        Loading settings...
      </div>
    );
  }

  const apiKeyHint = clearApiKey
    ? "The saved API key will be removed when you save."
    : apiKeyDraft !== null
      ? "Saving will replace the stored API key with this value."
      : draft.api_key_set
        ? "An API key is saved. Leave this blank to keep it, or type a new one to replace it."
        : "Optional — stored only on this device. Leave blank to use the free endpoint without a key.";

  return (
    <div
      style={{
        padding: "2rem",
        maxWidth: "500px",
        margin: "0 auto",
        fontFamily: "system-ui, sans-serif",
      }}
    >
      <h1 style={{ fontSize: "1.5rem", marginBottom: "1.5rem", color: "#111" }}>
        Grammar Fixer Settings
      </h1>

      <HotkeyInput
        label="Capture Text Shortcut"
        value={draft.capture}
        onChange={(val) => setDraft((d) => ({ ...d, capture: val }))}
      />

      <div style={{ marginBottom: "1.5rem" }}>
        <label style={labelStyle} htmlFor="api-key-input">
          LanguageTool API Key
        </label>
        <input
          id="api-key-input"
          type="password"
          autoComplete="off"
          value={apiKeyDraft ?? ""}
          disabled={clearApiKey}
          onChange={(e) => {
            setApiKeyDraft(e.target.value);
            setClearApiKey(false);
          }}
          style={inputStyle}
        />
        <p style={hintStyle}>{apiKeyHint}</p>
        {draft.api_key_set && (
          <label
            style={{
              display: "flex",
              alignItems: "center",
              gap: "0.5rem",
              marginTop: "0.5rem",
              fontSize: "0.9rem",
              cursor: apiKeyDraft !== null ? "not-allowed" : "pointer",
            }}
          >
            <input
              type="checkbox"
              checked={clearApiKey}
              disabled={apiKeyDraft !== null}
              onChange={(e) => setClearApiKey(e.target.checked)}
            />
            Remove saved API key
          </label>
        )}
      </div>

      <div style={{ marginBottom: "1.5rem" }}>
        <label style={labelStyle} htmlFor="endpoint-input">
          Custom Endpoint
        </label>
        <input
          id="endpoint-input"
          type="text"
          autoComplete="off"
          placeholder={DEFAULT_ENDPOINT}
          value={draft.endpoint}
          onChange={(e) => {
            setDraft((d) => ({ ...d, endpoint: e.target.value }));
            setEndpointError(null);
          }}
          style={inputStyle}
        />
        <p style={hintStyle}>
          Leave empty to use the built-in endpoint. Selected text and API key
          are sent to this server.
        </p>
        {endpointError && <p style={fieldErrorStyle}>{endpointError}</p>}
      </div>

      <div style={{ marginBottom: "1.5rem" }}>
        <label style={labelStyle} htmlFor="severity-input">
          Severity
        </label>
        <select
          id="severity-input"
          value={draft.severity}
          onChange={(e) =>
            setDraft((d) => ({
              ...d,
              severity: e.target.value as Severity,
            }))
          }
          style={inputStyle}
        >
          <option value="picky">Picky (stricter, default)</option>
          <option value="standard">Standard</option>
        </select>
      </div>

      <div style={{ marginBottom: "1.5rem" }}>
        <label style={labelStyle} htmlFor="language-input">
          Language
        </label>
        <select
          id="language-input"
          value={draft.language}
          onChange={(e) =>
            setDraft((d) => ({ ...d, language: e.target.value }))
          }
          style={inputStyle}
        >
          {LANGUAGES.map((lang) => (
            <option key={lang.value} value={lang.value}>
              {lang.label} ({lang.value})
            </option>
          ))}
        </select>
      </div>

      <label
        style={{
          display: "flex",
          alignItems: "center",
          gap: "0.5rem",
          marginBottom: "1rem",
          fontSize: "0.95rem",
          cursor:
            autostart === null || autostartBusy ? "wait" : "pointer",
        }}
      >
        <input
          type="checkbox"
          checked={autostart ?? false}
          disabled={autostart === null || autostartBusy}
          onChange={() => {
            void handleAutostartToggle();
          }}
        />
        Launch at startup
      </label>

      <button
        onClick={handleSave}
        disabled={saving || !draft.capture}
        style={{
          padding: "0.75rem 1.5rem",
          backgroundColor: "#0056b3",
          color: "white",
          border: "none",
          borderRadius: "6px",
          cursor: saving ? "not-allowed" : "pointer",
          fontSize: "1rem",
          opacity: saving || !draft.capture ? 0.6 : 1,
        }}
      >
        {saving ? "Saving..." : "Save & Apply"}
      </button>

      {error && (
        <div
          style={{
            backgroundColor: "#ffebee",
            color: "#c62828",
            padding: "0.75rem",
            borderRadius: "4px",
            marginTop: "1rem",
            fontSize: "0.9rem",
          }}
        >
          {error}
        </div>
      )}
      {success && (
        <div
          style={{
            backgroundColor: "#e8f5e9",
            color: "#2e7d32",
            padding: "0.75rem",
            borderRadius: "4px",
            marginTop: "1rem",
            fontSize: "0.9rem",
          }}
        >
          Settings saved and shortcuts updated!
        </div>
      )}

      {settings && (
        <p
          style={{
            marginTop: "2rem",
            fontSize: "0.9rem",
            color: "#666",
            borderTop: "1px solid #eee",
            paddingTop: "1rem",
          }}
        >
          Active shortcuts:{" "}
          <strong style={{ fontFamily: "monospace" }}>
            {settings.capture}
          </strong>{" "}
          (capture)
        </p>
      )}

      <div
        style={{
          marginTop: "2rem",
          borderTop: "1px solid #eee",
          paddingTop: "1rem",
        }}
      >
        <h2
          style={{
            fontSize: "1.1rem",
            marginBottom: "0.75rem",
            color: "#333",
          }}
        >
          Recent corrections
        </h2>
        {history.length === 0 ? (
          <p style={hintStyle}>
            Nothing pasted yet this session. Corrections you paste appear
            here so the last one can be undone.
          </p>
        ) : (
          <>
            <ul style={{ listStyle: "none", padding: 0, margin: "0 0 1rem" }}>
              {history.slice(0, 5).map((item, index) => (
                <li
                  key={`${item.at_ms}-${index}`}
                  style={{
                    display: "flex",
                    gap: "0.6rem",
                    alignItems: "baseline",
                    padding: "0.35rem 0",
                    fontSize: "0.85rem",
                    borderBottom:
                      index < Math.min(history.length, 5) - 1
                        ? "1px solid #f2f2f2"
                        : "none",
                  }}
                >
                  <span
                    style={{
                      color: "#999",
                      fontFamily: "monospace",
                      fontSize: "0.75rem",
                      flexShrink: 0,
                    }}
                  >
                    {new Date(item.at_ms).toLocaleTimeString()}
                  </span>
                  <span style={{ color: "#999", minWidth: 0 }}>
                    <s>{truncateForHistory(item.original)}</s>
                  </span>
                  <span style={{ color: "#2e7d32", minWidth: 0 }}>
                    {truncateForHistory(item.applied)}
                  </span>
                </li>
              ))}
            </ul>
            <button
              onClick={() => void handleUndo()}
              disabled={undoing}
              style={{
                padding: "0.5rem 1rem",
                backgroundColor: "#fff",
                color: "#c62828",
                border: "1px solid #c62828",
                borderRadius: "6px",
                cursor: undoing ? "not-allowed" : "pointer",
                fontSize: "0.9rem",
                opacity: undoing ? 0.6 : 1,
              }}
            >
              {undoing ? "Undoing..." : "Undo last paste"}
            </button>
            {undoError && (
              <p style={{ ...fieldErrorStyle, marginTop: "0.5rem" }}>
                {undoError}
              </p>
            )}
            <p style={hintStyle}>
              Undo puts the original text back and pastes it over the
              correction — it applies while the pasted text is still
              selected (most editors keep it selected after pasting).
              History lives in memory only and clears when the app closes.
            </p>
          </>
        )}
      </div>
    </div>
  );
}

function App() {
  // Lazy initializer: no setState inside useEffect.
  const [windowLabel] = useState(() => getCurrentWindow().label);

  if (windowLabel === "popup") {
    return <PopupView />;
  }

  return <MainSettings />;
}

export default App;
