use serde::{Deserialize, Serialize};
use tauri::{AppHandle};
use tauri_plugin_store::StoreExt;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HotkeySettings {
    pub capture: String,
}

impl Default for HotkeySettings {
    fn default() -> Self {
        Self {
            capture: "ctrl+alt+f".to_string(),
        }
    }
}

const STORE_KEY: &str = "hotkeys";

pub fn load(app: &AppHandle) -> HotkeySettings {
    let store = match app.store("settings.json") {
        Ok(s) => s,
        Err(e) => {
            eprintln!("failed to open store: {e}");
            return HotkeySettings::default();
        }
    };
    store
        .get(STORE_KEY)
        .and_then(|v| serde_json::from_value(v.clone()).ok())
        .unwrap_or_default()
}

pub fn save(app: &AppHandle, settings: &HotkeySettings) -> Result<(), String> {
    let store = app.store("settings.json").map_err(|e| e.to_string())?;
    let value = serde_json::to_value(settings).map_err(|e| e.to_string())?;
    store.set(STORE_KEY, value);
    store.save().map_err(|e| e.to_string())?;
    Ok(())
}