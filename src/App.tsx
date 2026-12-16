import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  disable as disableAutostart,
  enable as enableAutostart,
  isEnabled as isAutostartEnabled,
} from "@tauri-apps/plugin-autostart";
import { HotkeyInput } from "./HotkeyInput";
import { PopupView } from "./PopupView";

interface HotkeySettings {
  capture: string;
}

function MainSettings() {
  const [settings, setSettings] = useState<HotkeySettings | null>(null);
  const [draft, setDraft] = useState<HotkeySettings>({
    capture: "",
  });
  const [loading, setLoading] = useState(true);
  // Launch-at-startup real state; null until loaded from the OS.
  const [autostart, setAutostart] = useState<boolean | null>(null);
  const [autostartBusy, setAutostartBusy] = useState(false);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState(false);

  useEffect(() => {
    invoke<HotkeySettings>("get_hotkey_settings")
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

  const handleSave = async () => {
    setSaving(true);
    setError(null);
    setSuccess(false);
    try {
      await invoke("update_hotkey_settings", {
        capture: draft.capture,
      });
      setSettings(draft);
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
        disabled={saving || !draft.capture  }
        style={{
          padding: "0.75rem 1.5rem",
          backgroundColor: "#0056b3",
          color: "white",
          border: "none",
          borderRadius: "6px",
          cursor: saving ? "not-allowed" : "pointer",
          fontSize: "1rem",
          opacity: saving || !draft.capture  ? 0.6 : 1,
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
    </div>
  );
}

function App() {
  const [windowLabel, setWindowLabel] = useState("main");
  useEffect(() => {
    setWindowLabel(getCurrentWindow().label);
  }, []);

  if (windowLabel === "popup") {
    return <PopupView />;
  }

  return <MainSettings />;
}

export default App;
