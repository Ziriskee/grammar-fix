# grammar-fix — Roadmap

Feature/phase tracking. The full capability inventory (FEATURES.md) is written after the phases complete.

## Completed

| Phase | Status |
|---|---|
| Phase 0 — Hotkey + clipboard capture + synthetic paste | ✅ Done (with regression tests) |
| Phase 1 — Settings + persistent hotkey customization | ✅ Done |
| Phase 2 — LanguageTool cloud integration | ✅ Done |
| Phase 3 — Popup UI near cursor (pull-based) | ✅ Done |
| Phase 4 — Polish & Reliability | ✅ Done (async capture, popup dismissal, error surfacing, non-text clipboard preservation) |
| Bug batches #1–#7 (review fixes) | ✅ Done (focus-restore paste, stale-popup refetch, UTF-8-safe edits, timeouts, clipboard hygiene, shortcut rollback, reentrancy guard) |
| Dead-code cleanup | ✅ Done (130 lines removed) |
| Phase 5 — Foundations, docs & desktop basics | ✅ Done (CI file, opener removed, LICENSE, README, tray, autostart, close-to-tray, diff highlight — all live-tested) |

## Remaining

### Phase 5 — Foundations, docs & desktop basics
- [x] N8 — CI: build + test on push (`.github/workflows/ci.yml`; activates once a git remote exists)
- [x] N7 — Remove `tauri-plugin-opener` + capability (dead weight)
- [x] N10 — LICENSE (MIT)
- [x] N9 — README rewrite: usage, build instructions, privacy section (selected text is sent to api.languagetool.org; no telemetry), short "How it works" (replaces N17 ARCHITECTURE.md)
- [x] 5.1 — System tray icon (Open Settings / Quit menu) — live-tested: menu opens, Open Settings focuses window, Quit exits process
- [x] 5.2 — Launch on startup (toggleable in Settings) — live-tested: checkbox toggles HKCU Run key on/off
- [x] 5.3 — Minimize-to-tray on close (closing settings hides; Quit via tray) — live-tested: WM_CLOSE hides, hotkey still fires
- [x] N5 — Diff highlight in popup (show what changed) — live-tested: corrected words render green on `#e8f5e9`

**Done when:** app lives in the tray, survives reboot, closing settings doesn't kill it, repo has CI + license + privacy-conscious README. — ✅ Met (CI inert until a remote exists)

### Phase 6 — Architecture, settings & polish
- [x] N8 first within this phase if not already done (moved to Phase 5)
- [x] 6.1 — Provider abstraction (LanguageTool cloud ↔ future local engine)
- [x] N1 — API key / custom endpoint setting (rate-limit escape hatch)
- [x] N2 — Severity setting (picky ↔ standard; removes hard-coded `level: "picky"`)
- [x] N3 — Language quick-select (en-US/en-GB/…)
- [x] 6.2 — Windows-only `cfg` gating (cross-platform prep)
- [ ] 6.3 — Release packaging (MSI/NSIS)
- [ ] N4 — Enter-to-paste (popup focuses button; keyboard-only flow; removes focus flash)
- [ ] N6 — Per-monitor DPI popup positioning fix
- [ ] N13 — Visual feedback after paste

**Done when:** engine is swappable, settings cover key/endpoint/severity/language, installer exists.

### Phase 7 — Post-MVP (gated on daily-use verdict)
- [ ] N14 — Auto-update (⚠️ needs 6.3 packaging; likely needs N16 signing pulled forward — Tauri updater requires signed artifacts)
- [ ] N11 — Edit correction before pasting
- [ ] N12 — Paste history / undo last correction
- [ ] 7.1 — Caret-aware real-time dropdown (original Grammarly-style vision)
- [ ] 7.2 — Multi-language support
- [ ] 7.3 — Custom dictionary / ignored words
- [ ] 7.4 — LLM fallback
- [ ] N19 — Spelling suggestion picker: single word / 2–3 word typos open a popup listing candidate corrections to choose from (based on what was written), instead of one auto-applied fix
- [ ] N20 — Whole-text grammar rewrite: long blocks must be restructured to natural English flow end-to-end (today LanguageTool only flags local issues — blocks often come back unchanged or partially wrong; needs LLM-level rewriting, ties into 7.4)

### Phase 8 — Theme
- [ ] N18 — Dark popup theme

## Deferred / decided

| Item | Decision |
|---|---|
| N15 — Name/icon rebrand | Later ("grammar-fix" kept for now) |
| N16 — Windows code signing | At actual release; may pull forward before N14 (auto-update) |
| N17 — ARCHITECTURE.md | Cut — folded into README "How it works"; revisit only if contributors appear |
| Telemetry / crash reporting | Never (privacy product) |
| First-run privacy consent dialog | No — README + Settings footnote only |

## Key decisions

- **Audience:** public release
- **North star:** selection → hotkey → popup first; caret-aware dropdown is Phase 7 stretch
- **Engine:** LanguageTool cloud now, provider abstraction for local/offline later
- **License:** MIT
