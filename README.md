# grammar-fix

A Windows desktop app that fixes grammar in any application: select text, press a hotkey, review the correction in a small popup near your cursor, and paste it back.

## How it works

1. Select text in any app and press the capture shortcut (default `Ctrl+Alt+F`).
2. The app synthesizes `Ctrl+C` to copy your selection.
3. Your original clipboard contents are restored immediately after the capture.
4. The captured text is sent to the public LanguageTool API for a grammar check.
5. If corrections are found, a popup appears near your mouse cursor showing the original text (strikethrough) and the corrected text, with changed words highlighted.
6. Click **Paste Correction** (or dismiss with `Esc`, clicking another window, or after the auto-hide timeout): focus is restored to the app you selected text in, and the corrected text is pasted in place of your selection.

The app lives in the system tray: closing the Settings window hides it to the tray instead of quitting. Use the tray menu to reopen Settings or quit.

## Features

- Global hotkey to capture the current selection from any app.
- Grammar/spelling check via the LanguageTool public API (`en-US`, picky level).
- Popup near the cursor with the original text struck through, the corrected text with changed/inserted words highlighted, and a **Paste Correction** button.
- Paste with focus restored to the original app, so the correction lands where your selection was.
- Popup error messages when capture or the grammar check fails (no selection, clipboard busy, network problems…).
- Configurable capture shortcut.
- Optional launch at startup.
- System tray icon with **Open Settings** and **Quit**; closing Settings hides to the tray.
- Clipboard hygiene: text clipboard contents are restored right after capture, and non-text clipboard content (images, files) is never cleared.

## Privacy

- The text you select and capture is sent to **api.languagetool.org** (the public LanguageTool API) over HTTPS for checking. Do not capture text you are not willing to send to that service.
- No telemetry, no analytics, no crash reporting, no accounts.
- Your clipboard is restored immediately after capture (before the network request), so captured text does not sit on your clipboard while the check runs.
- Settings (your shortcut) are stored locally on your machine only.

## Requirements

- Windows (primary target)
- [Node.js](https://nodejs.org/) 20+
- [Rust](https://www.rust-lang.org/tools/install) stable

## Development

```sh
npm install
npm run tauri dev
```

## Build

```sh
npm run tauri build
```

## Usage

1. Select some text in any application.
2. Press the capture shortcut — default `Ctrl+Alt+F`, configurable in Settings.
3. In the popup that appears near your cursor:
   - **Paste Correction** pastes the corrected text back into the original app.
   - `Esc`, clicking another window, or waiting for the auto-hide (30 s for a correction, 8 s for an error) dismisses the popup.

## Settings

Open Settings from the tray icon (**Open Settings**) or by launching the app:

- **Capture Text Shortcut** — change the global hotkey, then *Save & Apply*. Invalid shortcuts are rejected without losing the current one.
- **Launch at startup** — toggle to start grammar-fix automatically when you log in.

Closing the Settings window hides it to the tray; the app keeps running (hotkey and tray remain active). Quit from the tray menu.

## License

MIT — see [LICENSE](LICENSE).
