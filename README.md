<div align="center">

# ✨ grammar-fix

### Fix your grammar anywhere — without leaving what you're doing.

**Select text → press a hotkey → review the fix → paste.**

Works in *every* app on your Windows desktop. Keyboard-first. Clipboard-safe. No accounts, no telemetry.

[![CI](https://github.com/Ziriskee/grammar-fix/actions/workflows/ci.yml/badge.svg)](https://github.com/Ziriskee/grammar-fix/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-2ea44f.svg)](LICENSE)
[![Tauri](https://img.shields.io/badge/Tauri-2-24c8db?logo=tauri&logoColor=white)](https://tauri.app)
[![React](https://img.shields.io/badge/React-19-61DAFB?logo=react&logoColor=black)](https://react.dev)
[![Rust](https://img.shields.io/badge/Rust-DEA584?logo=rust&logoColor=black)](https://www.rust-lang.org)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%20%2B-0078D6?logo=windows&logoColor=white)](#-getting-started)

</div>

---

![The correction popup showing a struck-through original and a green-highlighted fix](docs/popup-demo.png)

*The popup appears near your cursor: the original text struck through on top, the corrected text with every changed word highlighted below, and one button to paste it back.*

---

## 🤔 Why grammar-fix?

Grammar checkers live inside browsers and word processors. **grammar-fix lives on your keyboard.**

- Writing an email, a commit message, a chat reply, a comment — select it, hit the hotkey, get the fix.
- No extension to install per browser, no copy-paste round trip into some web tool.
- The correction goes **back where your selection was**, in the app you were writing in.
- Small, local, and honest about what it sends over the network (see [Privacy](#-privacy)).

## ⚙️ How it works

```mermaid
flowchart LR
    A["Select text<br/>in any app"] -->|"Ctrl+Alt+F"| B["Synthetic Ctrl+C<br/>captures the selection"]
    B --> C["Original clipboard<br/>contents restored"]
    C --> D["Grammar check<br/>HTTPS · configured<br/>endpoint/language/severity"]
    D --> E{"Corrections<br/>found?"}
    E -->|"yes"| F["Popup near your cursor<br/>original struck through,<br/>changes highlighted"]
    E -->|"no"| G["Short notice —<br/>nothing to paste"]
    F -->|"Paste Correction"| H["Focus returns to your app<br/>Ctrl+V pastes in place"]
```

In detail:

1. **Capture** — you press the global hotkey. grammar-fix synthesizes <kbd>Ctrl</kbd>+<kbd>C</kbd> to copy whatever you have selected, then **immediately restores your previous clipboard contents** — the captured text never lingers on your clipboard.
2. **Check** — the text is sent over HTTPS to [LanguageTool](https://languagetool.org) for grammar, spelling, and style analysis — by default the public API with `en-US` at picky level; the endpoint, language, and severity are all configurable in Settings.
3. **Review** — a popup appears near your mouse cursor: your original text struck through, the corrected text with every changed or inserted word highlighted in green. Changed your mind? Dismiss it with <kbd>Esc</kbd>, a click elsewhere, or let it time out. Prefer your own wording? Click the correction (or <kbd>Shift</kbd>+<kbd>Tab</kbd> then <kbd>Enter</kbd>) to edit it in place — the next <kbd>Enter</kbd> pastes your version.
4. **Paste** — **Paste Correction** returns focus to the app you selected from and sends <kbd>Ctrl</kbd>+<kbd>V</kbd>, so the fix lands exactly where your selection was.

The app lives in the **system tray**: closing the Settings window hides it instead of quitting, the hotkey keeps working, and the tray menu gives you *Open Settings* and *Quit*.

## 🎯 Features

| | Feature | What it means for you |
|---|---|---|
| 🌍 | **Works everywhere** | Any app that supports text selection: browsers, editors, chat apps, terminals, IDEs. |
| ⌨️ | **Keyboard-first** | One global hotkey (default <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>F</kbd>), fully configurable. |
| 🔍 | **Honest diff** | Original struck through, corrected words highlighted green — you see exactly what changes before it happens. |
| 📋 | **Clipboard-safe** | Your clipboard is restored the instant the selection is captured; images and files you've copied are never touched. |
| 🎯 | **Focus-correct paste** | Focus returns to your original app, so the paste lands where your selection was — no focus juggling. |
| 🧭 | **Popup at your cursor** | The popup opens near where you're working, not in the middle of the screen. |
| 🪟 | **Tray app** | Close = hide to tray; hotkey stays live; quit from the tray menu. |
| 🚀 | **Launch at startup** | Optional toggle in Settings (writes to the Windows `Run` key). |
| 🛑 | **Clear errors** | No selection, clipboard busy, network down — the popup says what went wrong, then auto-hides. |
| 🔐 | **Private by design** | No telemetry, no analytics, no accounts, no crash reporting. |

## 🚀 Getting started

### Prerequisites

- **Windows 10 or 11** (primary target)
- [Node.js](https://nodejs.org/) 20+ (22 recommended)
- [Rust](https://www.rust-lang.org/tools/install) stable toolchain

### Build from source

```sh
git clone https://github.com/Ziriskee/grammar-fix.git
cd grammar-fix
npm install
npm run tauri dev      # run in development mode
```

To produce a distributable build:

```sh
npm run tauri build
```

> 📦 `npm run tauri build` produces installers (`grammar-fix_0.1.0_x64_en-US.msi` / `grammar-fix_0.1.0_x64-setup.exe`). Prebuilt downloads are planned for a future release — see the [roadmap](#-roadmap).

## 🕹️ Using grammar-fix

| | |
|---|---|
| **Default hotkey** | <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>F</kbd> *(changeable in Settings)* |
| **Auto-hide** | 30 s for a correction popup, 8 s for an error |
| **Dismiss** | <kbd>Esc</kbd> · click another window · timeout |
| **Edit correction** | ✎ click the correction, or <kbd>Shift</kbd>+<kbd>Tab</kbd> → <kbd>Enter</kbd>; <kbd>Enter</kbd> pastes your edit, <kbd>Esc</kbd> backs out |
| **Undo last paste** | Tray icon → *Undo Last Correction*, or Settings → *Recent corrections* → **Undo last paste** |

**The flow:**

1. Select some text in any application.
2. Press the hotkey.
3. Wait for the popup (usually under a second, depending on your connection).
   - **Paste Correction** — pastes the corrected text (or your edit of it) into your original app.
   - **Edit correction** — click the ✎ on the correction (or <kbd>Shift</kbd>+<kbd>Tab</kbd> → <kbd>Enter</kbd>), type your own wording, then <kbd>Enter</kbd> to paste it; <kbd>Esc</kbd> returns to the normal view.
   - **Dismiss** — <kbd>Esc</kbd> (twice if you're editing), click away, or just wait; nothing is pasted and nothing is kept.
4. If nothing was selected or the check failed, the popup explains why, then disappears on its own.
5. Changed your mind? **Undo** the last paste from the tray menu (*Undo Last Correction*) or Settings → *Recent corrections*: the original text goes back on the clipboard and is pasted over the correction (it must still be selected — most editors keep a paste selected). The history is session-only and lives in memory.

### ⚙️ Settings

Open Settings from the tray menu (**Open Settings**) or launch the app directly:

| Setting | Description |
|---|---|
| **Capture Text Shortcut** | Record a new global hotkey, then *Save & Apply*. Invalid shortcuts are rejected without losing your current one. |
| **LanguageTool API Key** | Optional — raises the free API's rate limits. Stored only in your local `settings.json`; leave blank to use the public API without a key. |
| **Custom Endpoint** | Optional — point checks at a self-hosted or alternative LanguageTool `/v2/check` server. Blank = the public API. |
| **Severity** | *Picky* (default) adds extra style rules; *Standard* uses LanguageTool's default mode with fewer false positives. |
| **Language** | Language to check against — e.g. `en-US`, `en-GB`, `de-DE`, `fr-FR`, `es-ES`, `pt-BR`, and more. |
| **Launch at startup** | Start grammar-fix automatically when you log in (stored in `HKCU\...\CurrentVersion\Run`). |

Closing the Settings window hides it to the tray — the app keeps running. Quit via the tray menu.

Settings are stored locally at `%APPDATA%\com.grammarfix.app\settings.json`.

## 🔐 Privacy

> **The only data grammar-fix ever sends is the text you selected and asked it to check.**

- 📤 Captured text goes to **the endpoint configured in Settings** — by default `api.languagetool.org` (the public LanguageTool API) over HTTPS. Don't capture text you wouldn't send to that service.
- 🌐 **Custom endpoints:** if you set one, your selected text (and API key, if set) is sent to *that* server instead — grammar-fix can't verify its logging or retention, so only use one you trust over HTTPS. A self-hosted server keeps text off the public API entirely.
- 🔑 **API keys** are stored **unencrypted** in your local `settings.json` — don't share that file. The key is never sent anywhere except the configured endpoint, and never appears in logs.
- 🚫 **No telemetry, no analytics, no crash reporting, no accounts.**
- 📋 Your clipboard is restored **before** the network request even starts — captured text doesn't sit on your clipboard while the check runs, and non-text clipboard content (images, files) is never cleared.
- 💾 Settings live in a local JSON file on your machine. Nothing else is stored.

## 🛠️ Tech stack

| Layer | Choice | Why |
|---|---|---|
| Desktop shell | [Tauri 2](https://tauri.app) (Rust) | Tiny binaries, native speed, web-based UI |
| UI | [React 19](https://react.dev) + TypeScript (strict) + [Vite](https://vite.dev) | Fast dev loop, type-safe UI |
| Grammar engine | Provider abstraction — [LanguageTool](https://languagetool.org) (public API or custom endpoint) | Swappable engine, mature multilingual checking |
| Global hotkey | `tauri-plugin-global-shortcut` | Register/re-register accelerators at runtime |
| Synthetic input | [`enigo`](https://github.com/enigo-rs/enigo) | Simulates <kbd>Ctrl</kbd>+<kbd>C</kbd>/<kbd>V</kbd> across apps |
| Clipboard | [`arboard`](https://github.com/1Password/arboard) | Cross-platform clipboard read/write |
| HTTP | [`ureq`](https://github.com/algesten/ureq) | Small blocking HTTP client with timeouts |
| Settings | `tauri-plugin-store` | Persisted local JSON settings |
| Tray / autostart | Tauri tray icon, `tauri-plugin-autostart` | Native tray menu, startup toggle |

## 💻 Development

```sh
npm install            # install JS dependencies
npm run tauri dev      # run the app (Vite + cargo run)
npm run build          # type-check + build the frontend
npm run tauri build    # release build
```

Rust-side commands (from `src-tauri/`):

```sh
cargo build            # compile
cargo test             # unit tests (correction logic, UTF-16 offsets, shortcut parsing…)
cargo clippy --all-targets -- -D warnings   # lint — warnings are errors
```

### Project structure

```
grammar-fix/
├── src/                      # React UI
│   ├── App.tsx               #   settings window + autostart toggle
│   ├── HotkeyInput.tsx       #   hotkey recorder control
│   └── PopupView.tsx         #   correction popup, diff highlight, dismissal
├── src-tauri/                # Rust core
│   └── src/
│       ├── lib.rs            #   app setup, capture/paste pipeline, tray, close-to-tray
│       ├── provider.rs       #   GrammarEngine enum — swappable grammar engine seam
│       ├── languagetool.rs   #   LanguageTool client + UTF-16-safe correction application
│       ├── settings.rs       #   persisted app settings (hotkey, key, endpoint, severity, language)
│       └── chord.rs          #   safe hotkey release before synthetic Ctrl+C
├── docs/popup-demo.png       # screenshot used above
├── .github/workflows/ci.yml  # CI
├── ROADMAP.md                # phased development plan
└── AGENTS.md                 # contributor/agent conventions
```

### Continuous integration

Every push and pull request runs [CI](.github/workflows/ci.yml):

- **Frontend** (Ubuntu, Node 22): `npm ci` + `npm run build`
- **Rust** (Windows): `cargo build` + `cargo test` + `cargo clippy -- -D warnings`

## 🗺️ Roadmap

| Phase | Status |
|---|---|
| 0–4 — Hotkey capture, settings, LanguageTool, popup, polish | ✅ Done |
| 5 — Tray, autostart, close-to-tray, CI, license, README, diff highlight | ✅ Done |
| 6 — Provider abstraction, API-key/severity/language settings, installers, Enter-to-paste, DPI | ✅ Done |
| 7 — Auto-update, edit-before-paste, undo, caret dropdown, multi-language, spelling picker, whole-text rewrite | 🔜 Planned |
| 8 — Dark theme | 🔜 Planned |

Full details in [ROADMAP.md](ROADMAP.md).

## 🤝 Contributing

Contributions are welcome! The short version:

1. Fork and create a feature branch (`feat: …`, `fix: …`, `docs: …` — [conventional commits](https://www.conventionalcommits.org/)).
2. Keep changes focused on a single concern.
3. Make sure `npm run build` and `cargo clippy --all-targets -- -D warnings` pass (CI runs both).
4. Open a pull request.

Project conventions live in [AGENTS.md](AGENTS.md).

## 📜 License

Released under the [MIT License](LICENSE) — free to use, modify, and redistribute.

---

<div align="center">

**grammar-fix** — *select · fix · paste*

[Report a bug](https://github.com/Ziriskee/grammar-fix/issues) · [View source](https://github.com/Ziriskee/grammar-fix)

</div>
