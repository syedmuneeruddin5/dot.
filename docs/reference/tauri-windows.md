# Tauri on Windows — the parts Phase 0 exercised

Lookup notes for `dot.`, measured on Windows 11 26300, WebView2 157, Tauri 2.12.7 (wry 0.57.3, tao 0.37.3, window-vibrancy 0.8.1), `tauri-plugin-global-shortcut` 2.4.1, `webview2-com` 0.39.1.
Sources: the Tauri 2 docs at `v2.tauri.app`, the `wry`/`tao` sources at that version, and Microsoft's WebView2 reference. Numbers come from `SPIKE-REPORT.md`; everything here was observed, not assumed.

## Window effects (acrylic)

- `WebviewWindowBuilder::effects(WindowEffectsConfig { effects: vec![Effect::Acrylic], .. })`, or `window.set_effects(Some(..))` / `set_effects(None)` at runtime. Both swallow the apply error (`let _ = set_window_effects`). The underlying `window_vibrancy::apply_acrylic(hwnd, color)` returns `Result<(), Error>` and fails with `UnsupportedPlatformVersion` below Windows 10 v1809; it uses `DWMWA_SYSTEMBACKDROP_TYPE = DWMSBT_TRANSIENTWINDOW` on Windows 11 and `SetWindowCompositionAttribute` + `ACCENT_ENABLE_ACRYLICBLURBEHIND` otherwise.
- On Windows 11 the **colour is ignored** — only the blur is applied. The tint must come from CSS on `html`/`body`, both transparent, with a semi-opaque layer inside.
- The effect is clipped to the window shape, so a rounded window never shows a square blurred backdrop.
- `Effects::Mica` needs a solid-ish background and is not the same look; acrylic is the one to use for a floating card.
- Measured cost: none visible in show/paint time versus `--effect none`.

## Rounded corners and shadow

- Windows 11 rounds a *top-level* window at **8 logical px**, but only when the window has a shadow (`WebviewWindowBuilder::shadow(true)`, the default).
- **Phase 1 measured the exception:** an *opaque* frameless window (`transparent: false`) with the shadow on is **not** rounded — the corners are square. Rounding was only ever observed on a transparent window. The rounded card therefore needs transparency (Phase 7), not just the shadow.
- With `shadow(false)` the window corners are **square**, so any CSS radius then shows the desktop through the corner.
- A CSS radius larger than 8 (`14` was tried) disagrees with DWM's clip and the edge looks uneven. `0` (let DWM own it) and `8` (match it) both render clean.
- Fallback for `shadow(false)`: `CreateRoundRectRgn` + `SetWindowRgn(hwnd, Some(region), true)` clips the whole window, acrylic included. It was tried in the spike and the owner's run showed a native title bar, so it is **not** a safe fallback; treat the shadow as required. Corners are aliased and the region is not recomputed on resize or DPI change.
- Decision for `dot.`: shadow on, CSS radius `8`, no shadow-off mode. Phase 7 can revisit when the shell is styled.

## Global shortcut

- `tauri_plugin_global_shortcut::Builder::new().with_handler(|app, shortcut, event| ..)`, then `app.global_shortcut().register("Alt+Shift+N")`.
- `event.state()` is `Pressed`/`Released`; act on `Pressed` only.
- Accelerators are strings: modifiers (`Alt`, `Shift`, `Ctrl`, `Super`) joined with `+`, then a key name (`N`, `Space`, `Period`, `F1`). The plugin parses with `keyboard-types` codes, so store the human label (`Ctrl+.`) in config and translate it to the code (`Period`) before registering.
- `register` returns `Err` when another app owns the combination; log it and surface it. `is_registered` checks without registering.
- `Alt+Shift` is Windows' layout switch. In the spike, `Alt+Shift+N` registered and toggled with **no layout switch** — the modifier alone switches, a letter on top does not.
- A shortcut registered by another app wins globally: `Alt+Space` never reached the spike window on the owner's machine, so the check-done default became `Ctrl+.` (Rust `Ctrl+Period`).
- Launching a second instance: Tauri's single-instance plugin is the usual route; on Windows the second process gets the args and should show the existing window.

## WebView2 memory target

- `ICoreWebView2_19::SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW)` lowers the target; `.._NORMAL` restores it. It is **best effort** — Windows decides what to trim.
- Reach it from Rust with `webview.with_webview(|webview| { .. })`, cast the controller to `ICoreWebView2_19` via `webview2-com`.
- `with_webview` **posts the closure to the main thread and returns immediately**. Code after it runs before the closure does, so "restore level, then show" is queued, not sequenced. Measured `show_ms` for hybrid (0.1 ms) is dispatch time only; `paint_ms` is the honest cross-mode number.
- Measured idle Working Set, window hidden 60 s: warm 357.6 MB, hybrid 108–109 MB, cold 13.2 MB. First paint: warm ~38–59 ms, hybrid ~43–61 ms, cold ~546–578 ms.

## Console output from a release build

- The release exe is a GUI-subsystem binary, so it has no console of its own. `AttachConsole(ATTACH_PARENT_PROCESS)` attaches to the launching terminal; then reopen `stdout`/`stderr` onto `CONOUT$` so `println!` and the log plugin's console target appear there.
- `AttachConsole` fails when launched from Explorer or a shortcut — that is expected, not an error.
- Only attach when the CLI asks for it (`--debug`); otherwise a stray console window appears.
- The log plugin's file target works regardless and is the source of truth for measurements.
- `std::process::exit` does not run destructors; buffered log lines are lost (seen with `--selftest`). Flush the logger before any early exit.

## Logging plugin

- `tauri-plugin-log` 2.10.2. `Builder::new().level(LevelFilter)` then `.targets([..])`, which *replaces* the defaults (`Stdout` + `LogDir`).
- `Target::new(TargetKind::Folder { path, file_name: Some("dot".into()) })` writes into an explicit directory and **creates it** first; `file_name` is written without extension. `TargetKind::LogDir` would land in `%LOCALAPPDATA%\<identifier>\logs`, not the `%APPDATA%\dot` the PRD fixes.
- Rotation: `.max_file_size(bytes)` (the default is only 40 000) with `.rotation_strategy(RotationStrategy::KeepOne)`, and `.timezone_strategy(TimezoneStrategy::UseLocal)` because the default is UTC.
- The level has to be decided before the plugin is built, so config and CLI flags are parsed first; anything they want to report is logged from `setup`, once the logger exists.
- `log::logger().flush()` before `app.exit(0)`: the exit path does not flush buffered lines.

## Window placement

- `monitor.work_area()` is already in physical pixels and excludes the taskbar; `monitor.scale_factor()` converts logical to physical.
- Size: `(560 * scale).round()`, position: `area.position + (area.size - window_size) / 2` horizontally.
- A "vertical anchor" must be defined as **the window's centre** as a fraction of the work area, not its top edge, or the card sits low by half its height.

## Building the release app

- Use `pnpm tauri build` (or `cargo tauri build`). A bare `cargo build --release` compiles the app in **dev** mode: `tauri-build` sets `cfg(dev)` from `tauri`'s `custom-protocol` feature, and only the CLI enables it.
- In dev mode the window loads `build.devUrl` (`http://localhost:1420`). With no dev server running it shows "localhost refused to connect", no frontend code runs, and nothing else looks broken — the Rust side logs normally. Verified 2026-11-22.
- `pnpm tauri build` also runs `beforeBuildCommand`, so the bundled `dist` is current.

## Single instance

- `tauri-plugin-single-instance` 2.5.5. `.plugin(tauri_plugin_single_instance::init(|app, args, cwd| ..))` must be the **first** plugin: its check runs in the plugin's own `setup`, before the app's.
- The second process never reaches `run`; it forwards its args (including `argv[0]`) and exits. The callback runs on the first instance's main thread, inside the `WM_COPYDATA` handler, and Windows grants it the right to bring the window forward.
- On Windows the lock is a named mutex plus a hidden message window; the second instance waits up to 10 s for the first to take the args.
- Tauri releases the lock in `cleanup_before_exit`, so `std::process::exit` must not be used without `tauri_plugin_single_instance::destroy` first.

## Tray icon

- Needs the `tray-icon` feature on `tauri`. `TrayIconBuilder::new().icon(..).tooltip(..).menu(&menu).on_menu_event(..).build(app)`.
- `TrayIcon` is reference-counted and **removed when the last handle drops**, so `app.manage(tray)` (or any long-lived owner) is required.
- Menu: `MenuItem::with_id(app, "open", "Open", true, None::<&str>)` and `Menu::with_items(app, &[&open, &quit])`; match `event.id().as_ref()` in the handler.
- `app.default_window_icon()` comes from `bundle.icon` in `tauri.conf.json`; it is `None` when no icon is configured, and the tray then has nothing to show.
- Tooltip is unsupported on Linux; `title` is unsupported on Windows.

## Autostart

- `tauri-plugin-autostart` 2.7.0. `.plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, None))`, then `app.autolaunch().enable()`, `.disable()` and `.is_enabled()`.
- No capability is needed when it is driven from Rust; the JS API would need `autostart:allow-*`.
- The plugin registers **the running executable**. Enabling it from a dev build would put `target\debug\dot.exe` in `HKCU\...\Run`, so `dot` only applies the setting in release builds.
