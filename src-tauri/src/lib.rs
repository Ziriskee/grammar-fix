mod chord;
mod languagetool;
mod provider;
mod settings;

use arboard::Clipboard;
use chord::{ChordKey, EnigoInjector, send_chord};
use enigo::{Enigo, Mouse, Settings as EnigoSettings};
use provider::GrammarEngine;
use settings::{AppSettings, AppSettingsView, Severity};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::{thread, time::Duration};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutEvent, ShortcutState};

#[cfg(windows)]
use windows::Win32::Foundation::HWND;
#[cfg(windows)]
use windows::Win32::UI::WindowsAndMessaging::{
    BringWindowToTop, GetForegroundWindow, IsWindow, SetForegroundWindow,
};

struct CaptureState {
    inner: Mutex<CaptureInner>,
    /// Reentrancy guard for the capture pipeline (see [`CaptureGuard`]):
    /// `true` while a capture is running on its background thread.
    capture_in_progress: Arc<AtomicBool>,
}

struct CaptureInner {
    original: Option<String>,
    corrected: Option<String>,
    /// User-facing error for the popup's error mode. Mutually exclusive with
    /// `original`/`corrected`: setting an error clears them, and setting a
    /// correction clears this (see [`CaptureInner::set_error`] /
    /// [`CaptureInner::set_correction`]), so the popup never shows stale
    /// data alongside an error.
    error: Option<String>,
    // NOTE: there is deliberately no `saved_clipboard` field. The user's
    // pre-capture clipboard is restored immediately after capture (before
    // the network call), and the paste command intentionally leaves the
    // corrected text on the clipboard — restoring a possibly minutes-old
    // saved value after paste could clobber whatever the user copied while
    // the popup was open, or race the target app's asynchronous clipboard
    // read of the synthesized Ctrl+V. See handle_capture/apply_correction_and_paste.
    /// Foreground window captured before the popup was shown, stored as an
    /// `isize` (a Win32 `HWND` pointer on Windows; always `None` elsewhere).
    /// Restored on paste so Ctrl+V reaches the user's original app instead
    /// of the popup.
    target_window: Option<isize>,
    /// Paste target frozen by [`stage_paste`] and consumed by
    /// [`finish_paste`] (two-phase paste, N13): a capture arriving during
    /// the feedback beat must not redirect a pending paste.
    paste_target: Option<isize>,
}

impl Default for CaptureState {
    fn default() -> Self {
        Self {
            inner: Mutex::new(CaptureInner {
                original: None,
                corrected: None,
                error: None,
                target_window: None,
                paste_target: None,
            }),
            capture_in_progress: Arc::new(AtomicBool::new(false)),
        }
    }
}

impl CaptureInner {
    /// Store a fresh correction for the popup, clearing any previous error.
    fn set_correction(
        &mut self,
        original: String,
        corrected: String,
        target_window: Option<isize>,
    ) {
        self.original = Some(original);
        self.corrected = Some(corrected);
        self.error = None;
        self.target_window = target_window;
    }

    /// Store a user-facing error for the popup's error mode, clearing any
    /// previous correction (and paste target) so stale success data can
    /// never be shown — or pasted — alongside the error.
    fn set_error(&mut self, error: String) {
        self.original = None;
        self.corrected = None;
        self.error = Some(error);
        self.target_window = None;
    }
}

/// RAII reentrancy guard for the capture pipeline.
///
/// Acquiring it (via [`acquire_capture_guard`]) atomically marks a capture as
/// in progress; dropping it — on normal return, on every early `return`, and
/// during stack unwinding if the background thread panics (in release builds
/// `panic = "abort"` kills the process anyway, making the flag moot) —
/// releases the mark. The flag is an `Arc` so the guard is `'static` and can
/// move into the capture thread spawned by [`spawn_capture`].
struct CaptureGuard {
    in_progress: Arc<AtomicBool>,
}

impl Drop for CaptureGuard {
    fn drop(&mut self) {
        self.in_progress.store(false, Ordering::Release);
    }
}

/// Try to mark a capture as in progress. Returns `None` if one is already
/// running, in which case the caller must ignore the new press.
fn acquire_capture_guard(in_progress: Arc<AtomicBool>) -> Option<CaptureGuard> {
    in_progress
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .ok()?;
    Some(CaptureGuard { in_progress })
}

/// Global-shortcut handler: on Pressed, hand the (slow, blocking) capture
/// pipeline off to a background thread so the shortcut callback returns
/// immediately and repeated presses cannot queue work on it.
fn capture_shortcut_handler(app: &AppHandle, _shortcut: &Shortcut, event: ShortcutEvent) {
    if event.state == ShortcutState::Pressed {
        spawn_capture(app);
    }
}

/// Spawn the capture pipeline on a background thread, unless one is already
/// running — rapid double-presses are ignored (and logged) rather than
/// running two pipelines that would interleave clipboard/state mutations.
fn spawn_capture(app: &AppHandle) {
    let in_progress = app.state::<CaptureState>().capture_in_progress.clone();
    let Some(guard) = acquire_capture_guard(in_progress) else {
        eprintln!("capture already in progress; ignoring hotkey press");
        return;
    };

    let app = app.clone();
    let spawned = thread::Builder::new()
        .name("grammar-capture".to_string())
        .spawn(move || {
            let _guard = guard;
            handle_capture(&app);
        });
    // On spawn failure the closure (and thus the guard) is dropped, releasing
    // the flag; there is no pipeline running to clean up after.
    if let Err(e) = spawned {
        eprintln!("failed to spawn capture thread: {e}");
    }
}

fn read_clipboard_text() -> Option<String> {
    Clipboard::new()
        .and_then(|mut c| c.get_text())
        .ok()
        .filter(|t| !t.is_empty())
}

fn write_clipboard_text(text: &str) -> Result<(), String> {
    Clipboard::new()
        .and_then(|mut c| c.set_text(text.to_owned()))
        .map_err(|e| format!("{e:?}"))
}

fn send_chord_to_foreground(key: ChordKey) -> Result<(), String> {
    let mut enigo = Enigo::new(&EnigoSettings::default()).map_err(|e| format!("{e:?}"))?;
    let mut injector = EnigoInjector::new(&mut enigo);
    send_chord(&mut injector, ChordKey::Control, key)
}

/// Handle of the currently foreground window, recorded before the popup is
/// shown so a later paste can be directed back to the user's original app.
///
/// On Windows this is the `HWND` as an `isize`; on other platforms there is no
/// equivalent here and this returns `None` (paste then relies on hiding the
/// popup first).
#[cfg(windows)]
fn foreground_window() -> Option<isize> {
    // SAFETY: GetForegroundWindow takes no arguments and has no preconditions;
    // a null handle simply means there is no foreground window.
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.0.is_null() {
        None
    } else {
        Some(hwnd.0 as isize)
    }
}

#[cfg(not(windows))]
fn foreground_window() -> Option<isize> {
    None
}

/// Best-effort restore of a window previously returned by [`foreground_window`]
/// to the foreground. No-op on non-Windows platforms.
#[cfg(windows)]
fn restore_foreground_window(handle: isize) {
    if handle == 0 {
        return;
    }
    let hwnd = HWND(handle as *mut std::ffi::c_void);
    // SAFETY: `handle` came from GetForegroundWindow() earlier in this same
    // capture. The window may since have been destroyed (an HWND can even be
    // recycled), hence the IsWindow check first; the calls themselves are
    // safe on any HWND value and a failure is simply ignored.
    unsafe {
        if !IsWindow(Some(hwnd)).as_bool() {
            return;
        }
        let _ = BringWindowToTop(hwnd);
        let _ = SetForegroundWindow(hwnd);
    }
}

#[cfg(not(windows))]
fn restore_foreground_window(_handle: isize) {}

/// Handle of the "popup" window itself, so it is never recorded as the paste
/// target if a capture somehow starts while the popup is foreground.
#[cfg(windows)]
fn popup_window_handle(app: &AppHandle) -> Option<isize> {
    app.get_webview_window("popup")
        .and_then(|window| window.hwnd().ok())
        .map(|hwnd| hwnd.0 as isize)
}

#[cfg(not(windows))]
fn popup_window_handle(_app: &AppHandle) -> Option<isize> {
    None
}

/// Position the popup at the cursor and show it, notifying the frontend to
/// refetch state. The caller must store the correction/error in
/// `CaptureState` *before* calling this, so the refetch triggered by the
/// emitted event sees the new data. Hiding a Tauri window does not unmount
/// its React component, so PopupView also listens for "correction-updated"
/// (its mount-time fetch covers the first show).
fn show_popup_at_cursor(app: &AppHandle) {
    // Get mouse position using our existing enigo dependency.
    let (x, y) = match Enigo::new(&EnigoSettings::default()) {
        Ok(e) => match e.location() {
            Ok((x, y)) => (x as f64, y as f64),
            Err(_) => (500.0, 500.0),
        },
        Err(_) => (500.0, 500.0),
    };

    if let Some(window) = app.get_webview_window("popup") {
        let _ = window.set_position(tauri::PhysicalPosition::new(x, y + 20.0)); // Offset slightly below cursor
        let _ = window.emit("correction-updated", ());
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// Store `message` as the popup's error (clearing any correction) and show
/// the popup in error mode at the cursor. Callers keep their `eprintln!`
/// diagnostics alongside this user-facing surface.
fn show_popup_error(app: &AppHandle, message: String) {
    {
        let state = app.state::<CaptureState>();
        let mut inner = state.inner.lock().unwrap();
        inner.set_error(message);
    }
    show_popup_at_cursor(app);
}

fn handle_capture(app: &AppHandle) {
    // Record the user-facing foreground window *before* anything can steal
    // focus, so "Paste Correction" can return focus (and Ctrl+V) to it
    // instead of sending the chord to the popup.
    let target_window = foreground_window();

    let saved = read_clipboard_text();

    // Only clear the clipboard when we just read text from it (and can
    // therefore restore it afterwards). When `saved` is None the clipboard
    // is either empty or holds non-text content (an image, files, …) that
    // arboard cannot read back — clearing it would destroy that content
    // even if the capture then fails. In that case send the copy chord
    // directly: if the copy produces text it replaces the clipboard
    // contents (exactly as a manual Ctrl+C would), and if it produces
    // nothing we abort below with the original content fully intact.
    // (`get_text` failing is the "no text" signal; arboard offers no way to
    // probe clipboard formats directly.)
    if saved.is_some()
        && let Err(e) = Clipboard::new().and_then(|mut c| c.clear())
    {
        eprintln!("clipboard clear failed: {e}");
        show_popup_error(
            app,
            "Clipboard is busy — couldn't prepare the capture. Close whatever is holding it and retry."
                .to_string(),
        );
        return;
    }
    if let Err(e) = send_chord_to_foreground(ChordKey::C) {
        eprintln!("copy chord failed: {e}");
        // If we cleared a text clipboard above, put it back before reporting.
        if let Some(text) = &saved {
            let _ = write_clipboard_text(text);
        }
        show_popup_error(
            app,
            "Couldn't send the copy shortcut — check your keyboard/permissions and retry."
                .to_string(),
        );
        return;
    }

    let mut captured = None;
    for _ in 1..=10 {
        thread::sleep(Duration::from_millis(50));
        if let Some(text) = read_clipboard_text() {
            captured = Some(text);
            break;
        }
    }

    let Some(captured_text) = captured else {
        eprintln!("no text captured");
        // Restores the cleared text clipboard; in the non-text case there is
        // nothing to restore and the original content is still intact.
        if let Some(text) = saved {
            let _ = write_clipboard_text(&text);
        }
        show_popup_error(
            app,
            "No text selected — select some text and press the shortcut again.".to_string(),
        );
        return;
    };

    // Restore the user's clipboard *now* — captured, but before the network
    // round-trip — so their clipboard is only hijacked for the milliseconds
    // the copy took, not for the whole LanguageTool call, and nothing copied
    // meanwhile can be clobbered by a late restore. Nothing downstream needs
    // the clipboard to hold the captured text: the correction is kept in
    // CaptureState and written to the clipboard only by the paste command.
    if let Some(text) = &saved {
        let _ = write_clipboard_text(text);
    }

    // Check grammar with the engine selected by the current settings
    // (loaded per capture, so settings changes apply without a restart).
    let engine = GrammarEngine::from_settings(settings::load(app));
    let corrected_text = match engine.check_and_correct(&captured_text) {
        Ok(text) => text,
        Err(e) => {
            eprintln!("grammar check failed: {e}");
            // `e` already carries the distinct reason (e.g. the timeout
            // message from languagetool); append the how-to-fix advice.
            show_popup_error(app, format!("{e}. Check your connection and retry."));
            return;
        }
    };

    // If no changes, do nothing
    if corrected_text == captured_text {
        return;
    }

    // Never target the popup itself (e.g. if a capture somehow starts while
    // the popup is foreground); in that case paste falls back to just hiding
    // the popup first.
    let target_window = match target_window {
        Some(handle) if popup_window_handle(app) == Some(handle) => None,
        other => other,
    };

    // Store the corrected text in state for the UI / Paste button to use
    // later (this also clears any previous error). This must happen before
    // show_popup_at_cursor emits "correction-updated", so the popup's
    // refetch triggered by the event sees the new correction.
    {
        let state = app.state::<CaptureState>();
        let mut inner = state.inner.lock().unwrap();
        inner.set_correction(captured_text, corrected_text, target_window);
    }

    show_popup_at_cursor(app);
}

/// Menu item id for the tray's "Open Settings" entry.
const TRAY_OPEN_SETTINGS_ID: &str = "open-settings";
/// Menu item id for the tray's "Quit" entry.
const TRAY_QUIT_ID: &str = "quit";

/// Build the system-tray icon with its menu ("Open Settings" / "Quit").
///
/// The app's default window icon is reused as the tray icon. "Open Settings"
/// unminimizes, shows, and focuses the main window (which close-to-tray
/// keeps alive in the background); "Quit" exits the process explicitly.
fn setup_tray(app: &AppHandle) -> Result<(), String> {
    let open_item = MenuItem::with_id(
        app,
        TRAY_OPEN_SETTINGS_ID,
        "Open Settings",
        true,
        Option::<&str>::None,
    )
    .map_err(|e| e.to_string())?;
    let quit_item = MenuItem::with_id(app, TRAY_QUIT_ID, "Quit", true, Option::<&str>::None)
        .map_err(|e| e.to_string())?;
    let menu = Menu::with_items(app, &[&open_item, &quit_item]).map_err(|e| e.to_string())?;

    let mut builder = TrayIconBuilder::new()
        .menu(&menu)
        .on_menu_event(|app, event| match event.id.as_ref() {
            TRAY_OPEN_SETTINGS_ID => {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.unminimize();
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
            TRAY_QUIT_ID => app.exit(0),
            _ => {}
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app).map_err(|e| e.to_string())?;

    Ok(())
}

/// Parse/validate a shortcut accelerator string (e.g. `"ctrl+alt+f"`),
/// with no side effects. This is the plugin's own parsing
/// (`Shortcut: FromStr`, re-exported from `global-hotkey`), so a string that
/// passes here is exactly what the plugin would accept at registration.
fn parse_shortcut(s: &str) -> Result<Shortcut, String> {
    s.parse::<Shortcut>()
        .map_err(|e| format!("invalid shortcut {s:?}: {e}"))
}

/// Register the persisted capture shortcut at startup.
///
/// Never tears anything down first (nothing is registered yet at startup),
/// and never fails startup over a bad persisted string: if the stored value
/// doesn't parse — e.g. persisted by an older, buggier version — it falls
/// back to the default shortcut and heals the persisted value.
fn register_shortcuts(app: &AppHandle) -> Result<(), String> {
    let persisted = settings::load(app);
    let manager = app.global_shortcut();

    let shortcut = match parse_shortcut(&persisted.capture) {
        Ok(shortcut) => shortcut,
        Err(e) => {
            eprintln!(
                "stored capture shortcut {:?} is unusable ({e}); falling back to default",
                persisted.capture
            );
            // Heal only the shortcut; preserve the other persisted settings
            // (API key, endpoint, severity, language).
            let mut fallback = persisted.clone();
            fallback.capture = AppSettings::default().capture;
            let shortcut = parse_shortcut(&fallback.capture)?;
            // Best-effort heal: registration below is the real guarantee; if
            // persisting fails we'll simply fall back again next launch.
            if let Err(save_err) = settings::save(app, &fallback) {
                eprintln!("failed to persist fallback shortcut: {save_err}");
            }
            shortcut
        }
    };

    manager
        .on_shortcut(shortcut, capture_shortcut_handler)
        .map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
fn get_correction_data(app: AppHandle) -> Result<serde_json::Value, String> {
    let state = app.state::<CaptureState>();
    let inner = state.inner.lock().unwrap();

    let original = inner.original.clone().unwrap_or_default();
    let corrected = inner.corrected.clone().unwrap_or_default();
    let error = inner.error.clone();

    Ok(serde_json::json!({ "original": original, "corrected": corrected, "error": error }))
}

/// Hide the popup window (Esc / click-outside / auto-hide / Dismiss button).
/// Idempotent: hiding an already-hidden popup, or a missing popup window,
/// is not an error.
#[tauri::command]
fn dismiss_popup(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("popup") {
        window.hide().map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Phase 1 of the paste (N13): write the correction to the clipboard and
/// freeze the paste target, while the popup stays visible so the frontend
/// can paint its "Pasted" feedback. Phase 2 ([`finish_paste`]) is invoked
/// by the frontend after the feedback beat.
///
/// A failure here is visible: the popup is still open, so the frontend
/// surfaces the error inline instead of losing it with a hidden window.
#[tauri::command]
fn stage_paste(app: AppHandle) -> Result<(), String> {
    let corrected = {
        let state = app.state::<CaptureState>();
        let mut inner = state.inner.lock().unwrap();
        let corrected = inner
            .corrected
            .clone()
            .ok_or("No correction available to paste")?;
        // Freeze the target now: a capture arriving during the feedback
        // beat must not redirect this pending paste.
        inner.paste_target = inner.target_window;
        corrected
    };

    write_clipboard_text(&corrected)
}

/// Phase 2 of the paste: hide the popup, restore the capture target's
/// focus and send Ctrl+V. Runs on Tauri's command worker thread — the
/// same path the original single-command paste used for weeks (a detached
/// background thread stalled silently at `hide()` during N13 testing, so
/// window operations deliberately stay on the command thread).
#[tauri::command]
fn finish_paste(app: AppHandle) -> Result<(), String> {
    let target_window = {
        let state = app.state::<CaptureState>();
        let inner = state.inner.lock().unwrap();
        inner.paste_target
    };

    // The popup is (or was) the foreground window, so a Ctrl+V sent now
    // would land in its webview. Hide it and restore focus to the window
    // recorded at capture time *before* synthesizing the paste chord. On
    // non-Windows there is no recorded handle, so hiding first is the
    // fallback: focus settles on the next window in z-order while we
    // wait below.
    if let Some(window) = app.get_webview_window("popup") {
        let _ = window.hide();
    }
    if let Some(handle) = target_window {
        restore_foreground_window(handle);
    }
    // Give the target window a moment to actually take focus before the
    // synthesized chord is sent to whatever is foreground.
    thread::sleep(Duration::from_millis(50));

    // The popup is gone by now, so a chord failure can no longer be shown
    // in the UI; log it. Deliberately leave the corrected text on the
    // clipboard (no restore of the pre-capture clipboard): it permits an
    // immediate re-paste, and a delayed restore could race the target
    // app's asynchronous clipboard read for the Ctrl+V above or clobber
    // whatever the user copied while the popup was open. The user's
    // clipboard was already restored right after capture, before the
    // grammar check.
    send_chord_to_foreground(ChordKey::V).map_err(|e| {
        eprintln!("paste chord failed: {e}");
        e
    })
}

/// Return the settings for the frontend. The API key is **never** sent to
/// JS: the view carries only `api_key_set` (see [`AppSettingsView`]).
#[tauri::command]
fn get_hotkey_settings(app: AppHandle) -> AppSettingsView {
    AppSettingsView::from_settings(&settings::load(&app))
}

/// Persist settings submitted from the settings UI and re-register the
/// capture shortcut if it changed.
///
/// `api_key` is tri-state: `None` keeps the stored key (the UI never
/// receives it, so an untouched password field must not clear it),
/// `Some("")` clears it, `Some(k)` replaces it. All validation (shortcut,
/// severity, endpoint, language) happens before any side effect — see
/// [`settings::apply_draft`] — and error messages never echo the API key
/// or the endpoint.
#[tauri::command]
fn update_hotkey_settings(
    app: AppHandle,
    capture: String,
    api_key: Option<String>,
    endpoint: String,
    severity: String,
    language: String,
) -> Result<(), String> {
    let manager = app.global_shortcut();
    let previous = settings::load(&app);

    // 1. Validate BEFORE any side effect: invalid values are rejected here,
    //    with the old shortcut still registered and nothing persisted.
    let new_shortcut = parse_shortcut(&capture)?;
    let severity = Severity::parse(&severity)?;
    let new_settings =
        settings::apply_draft(&previous, capture, api_key, endpoint, severity, language)?;
    let previous_shortcut = parse_shortcut(&previous.capture).ok();

    // Unchanged shortcut (possibly a different spelling of the same keys):
    // it is already registered with the handler, so just persist it.
    if previous_shortcut == Some(new_shortcut) {
        return settings::save(&app, &new_settings);
    }

    // 2. Register the new shortcut BEFORE unregistering the old one, so at
    //    no point is the app left with zero working shortcuts. If this
    //    fails (e.g. another app owns the combination), the old shortcut is
    //    untouched and the new value is never persisted.
    manager
        .on_shortcut(new_shortcut, capture_shortcut_handler)
        .map_err(|e| e.to_string())?;

    // 3. Persist only once the new shortcut is live. On failure, roll back:
    //    unregister the new shortcut (the old one is still registered — it
    //    hasn't been removed yet) and best-effort restore the old setting.
    if let Err(e) = settings::save(&app, &new_settings) {
        if let Err(unreg_err) = manager.unregister(new_shortcut) {
            eprintln!("rollback: failed to unregister new shortcut: {unreg_err}");
        }
        if let Err(restore_err) = settings::save(&app, &previous) {
            eprintln!("rollback: failed to restore previous settings: {restore_err}");
        }
        return Err(e);
    }

    // 4. Only now remove the previous shortcut, specifically (never
    //    unregister_all). A failure here is logged, not fatal: both
    //    shortcuts stay live until the next successful update or restart,
    //    which still leaves the user with a working (new) shortcut.
    if let Some(old) = previous_shortcut
        && let Err(e) = manager.unregister(old)
    {
        eprintln!(
            "failed to unregister previous shortcut {:?}: {e}; both shortcuts remain active until restart",
            previous.capture
        );
    }

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(CaptureState::default())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_autostart::Builder::new().build())
        // Close-to-tray: closing the settings window hides it instead of
        // closing it, so the app (tray icon, global shortcut, popup) keeps
        // running; quitting is via the tray's "Quit" item (app.exit(0)).
        // Because the window is never destroyed this way, no ExitRequested
        // ever fires for it, so no ExitRequested guard is needed — and an
        // explicit exit must be allowed to proceed. The popup window's
        // behavior is unchanged.
        .on_window_event(|window, event| {
            if window.label() == "main"
                && let tauri::WindowEvent::CloseRequested { api, .. } = event
            {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .setup(|app| {
            let handle = app.handle().clone();
            register_shortcuts(&handle).map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
            setup_tray(&handle).map_err(|e| -> Box<dyn std::error::Error> { e.into() })
        })
        .invoke_handler(tauri::generate_handler![
            get_hotkey_settings,
            update_hotkey_settings,
            stage_paste,
            finish_paste,
            get_correction_data,
            dismiss_popup
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_shortcut_accepts_valid_and_rejects_invalid() {
        assert!(parse_shortcut("ctrl+alt+f").is_ok());
        assert!(parse_shortcut("").is_err());
        assert!(parse_shortcut("banana").is_err());
        assert!(parse_shortcut("ctrl+").is_err());
        // Modifiers without a main key are not a valid accelerator.
        assert!(parse_shortcut("ctrl+alt").is_err());
    }

    #[test]
    fn setting_error_clears_correction_and_setting_correction_clears_error() {
        let mut inner = CaptureInner {
            original: Some("orig".to_string()),
            corrected: Some("fixed".to_string()),
            error: None,
            target_window: Some(42),
            paste_target: None,
        };

        inner.set_error("boom".to_string());
        assert_eq!(inner.original, None);
        assert_eq!(inner.corrected, None);
        assert_eq!(inner.error.as_deref(), Some("boom"));
        assert_eq!(inner.target_window, None);

        inner.set_correction("orig2".to_string(), "fixed2".to_string(), Some(7));
        assert_eq!(inner.original.as_deref(), Some("orig2"));
        assert_eq!(inner.corrected.as_deref(), Some("fixed2"));
        assert_eq!(inner.error, None);
        assert_eq!(inner.target_window, Some(7));
    }

    #[test]
    fn capture_guard_blocks_reentry_and_releases_on_drop() {
        let flag = Arc::new(AtomicBool::new(false));

        let first = acquire_capture_guard(flag.clone()).expect("first acquire succeeds");
        assert!(flag.load(Ordering::SeqCst));
        assert!(
            acquire_capture_guard(flag.clone()).is_none(),
            "second acquire while held must be rejected"
        );

        drop(first);
        assert!(!flag.load(Ordering::SeqCst), "drop must release the guard");

        let second = acquire_capture_guard(flag.clone()).expect("re-acquire after drop succeeds");
        drop(second);
    }
}
