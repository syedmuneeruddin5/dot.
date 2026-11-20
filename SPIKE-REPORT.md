# Phase 0 — Feasibility spike report

Numbers, not opinions. Everything below was measured on the owner's machine with the release build of `spike/`, which is deleted in the Phase 1 commit.

**Signed off by the owner on 2026-11-21.** The ten-press percentile runs were waived; the ranges below are from repeated single presses across the smoke runs.

## Environment

| | |
| --- | --- |
| OS | Windows 11 Home 10.0.26300, 125% scaling, one monitor, work area 1920×1140 physical |
| WebView2 runtime | 157.0.4341.60 |
| Rust | 1.100.0, `x86_64-pc-windows-msvc`, VS 2022 Build Tools |
| Tauri | 2.12.7 (`tauri-build` 2.7.6, `tauri-runtime-wry` 2.12.5, `wry` 0.57.3, `tao` 0.37.3) |
| Plugins | `global-shortcut` 2.4.1, `log` 2.10.2 |
| Windows bindings | `webview2-com` 0.39.1, `windows` 0.62.2 |
| Frontend | React 19.3.1, Vite 8.3.8, TypeScript 6.0.3, Node 26.10.0, pnpm 12.11.2 |
| Release profile | template default: `lto`, `codegen-units = 1`, `panic = "abort"`, `strip` |

## Method

- **`show_ms`** — milliseconds from the shortcut press to `show()` returning.
- **`paint_ms`** — milliseconds from the same press to the frontend's first `requestAnimationFrame`. An upper bound: the webview cannot see the DWM composite.
- **Idle RAM** — sum of the Working Set of `spike.exe` plus every descendant `msedgewebview2.exe`, sampled 60 s after startup with the window hidden, twice, 15 s apart. Working Set is the number Task Manager shows.
- Latency figures are single presses from the agent's smoke runs; the ten-press percentile runs were waived at sign-off.

## Results

| # | Experiment | Result | Verdict |
| --- | --- | --- | --- |
| 1 | Acrylic and rounded corners | Acrylic works and the backdrop is clipped to the window shape. The first build used `border-radius: 14px` while Windows rounds the window at 8 px, so the corners disagreed and the edge looked uneven (owner). Rebuilt at radii 0, 8 and 14: 0 and 8 are clean, 14 shows the seam. Windows rounds the window **only while it has a shadow**; with the shadow off the corners are square. A `SetWindowRgn` clip was tried as a fallback and produced a native title bar on the owner's run, so it was reverted and the shadow-off mode removed. | Pass with a fix: shadow always on, CSS radius 8. |
| 2 | Global shortcut `Alt+Shift+N` | Registers and toggles reliably. The owner's layout switches on `Alt+Shift` alone but **not** on `Alt+Shift+N`, so the default stands. `Alt+Space` is owned by another app on this machine and never reaches the window, so check-done became `Ctrl+.`, which arrives at the page (HUD confirms). | Pass. Toggle unchanged, check-done `Ctrl+.`. |
| 3 | Focus after the hotkey | Owner confirmed: typing lands in the field immediately, warm, hybrid and cold. | Pass. |
| 4 | Run modes | See the numbers below. Owner finds hybrid and cold both acceptable. | Hybrid is the recommended default. |
| 5 | `field-sizing: content` | A 150-character value wrapped to three lines and the textarea grew to fit; no scrollbar, caret at the end. | Pass. No fallback needed on WebView2 157. |
| 6 | Release-build terminal logging | `AttachConsole(ATTACH_PARENT_PROCESS)` + `CONOUT$` succeeded (`console_attached=true`), and the log file received every line. Visible terminal output: not yet confirmed by the owner. | Mechanism works; one human check pending. |

## Numbers

| Run mode | Idle RAM (window hidden) | `show_ms` | `paint_ms` |
| --- | --- | --- | --- |
| `warm` | 357.6 MB | 30.0–49.7 | 37.8–59.0 (one outlier 97.1) |
| `hybrid` | 108.0–109.3 MB | 0.1–0.4 (posted, see below) | 42.9–60.9 |
| `cold` | 13.2 MB | 425.6–452.9 | 545.9–578.0 |

- Warm spawns six `msedgewebview2.exe` processes; cold spawns none while hidden; hybrid spawns them but keeps them small.
- Hybrid is 3.3× lighter than warm for the same felt latency, and ~70× heavier than cold for ~10× faster paint.
- Cold paint is roughly 0.55 s, well above the PRD's ~300 ms cold aspiration. Cold is not a viable default on this machine.

## Problems found

1. **`with_webview` does not block.** It posts the closure to the main thread and returns, so in hybrid mode "restore the memory target, then show" means both are queued in order, not executed in order at the call site. The measured `show_ms` for hybrid (0.1–0.4 ms) is therefore the dispatch time, not the show. Phase 2 must not assume the call has taken effect when it returns; `paint_ms` is the comparable number across modes.
2. **`std::process::exit` loses the tail of the log.** The `--selftest` path exited immediately after logging and the startup lines never reached the file. Anything that exits early (a future `--quit`) must flush first.
3. **Cold is slower than the PRD assumed.** ~0.55 s to first paint, so the default must be warm or hybrid.
4. **Acrylic colour is ignored on Windows 11** (Tauri documents this), so the tint has to come from CSS, not from the effect config.
5. **No tray in the spike**, so the only way out is `Ctrl+Q` while the window is showing. Accepted for a throwaway.
6. **The first placement anchored the window's top edge instead of its centre**, so it sat half a window too low (owner). Fixed: the anchor is now the centre, and PRD §5.3 says so.
7. **`Ctrl+.` must be stored as a display string and translated before registering.** The shortcut parser works in key codes, so config keeps `Ctrl+.` and Rust registers `Period`.
8. **Rounded corners depend on the shadow.** Windows only rounds a window that has a shadow, so there is no shadow-off variant. `SetWindowRgn` can clip a window to a rounded region, but the owner's run of that build showed a native title bar, so it is not a safe fallback and the mode is gone.

## Recommended defaults

| Setting | Recommendation | Why |
| --- | --- | --- |
| `behavior.run_mode` | `hybrid` | 108 MB idle with warm-like paint latency; cold is 4× slower to appear and warm costs 357 MB |
| Window size | 560×420 logical | Fits the sample list and the wrapped textarea; owner did not ask for a different size |
| Vertical anchor | 42% of the work area, **measured to the window's centre** | Horizontally centred; the centre sits slightly above the middle. Owner's check pending after the fix |
| Shortcut | `Alt+Shift+N` | Registers cleanly, and the owner reports no layout switch when the letter is held |
| Check-done | `Ctrl+.` | `Alt+Space` is owned by another app; `Ctrl+.` reaches the window and toggles |
| Window effect | Acrylic, shadow on, CSS radius `8` | The shadow is what makes Windows round the window, and 8 matches that rounding; without the shadow the corners are square |
| Logging | File target always, console only with `--debug` | Console attach works on a windowed release build |

## Still open

- Nothing blocks Phase 1. The owner signed off the ranges above; focus from a full-screen app and the `--debug` terminal check carry into Phase 1 as first-run checks rather than Phase 0 work.

The spike answers everything else. No Phase 1 decision is blocked on this document.
