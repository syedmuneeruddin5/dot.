mod config;
mod day;
mod live;
mod logging;
mod paths;
mod platform;
mod storage;
mod tray;
mod window;

use config::{Config, Mode};
use live::LiveList;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};
use storage::{Item, Storage};
use tauri::{AppHandle, Emitter, Manager, RunEvent, WebviewWindow};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

const DEFAULT_SHORTCUT: &str = "Alt+Shift+N";
/// A burst of edits becomes one write after this long; a flush skips the wait.
const SAVE_DEBOUNCE_MS: u64 = 250;

/// Not config: the show in flight, the counter that cancels a pending hybrid destroy, and the
/// lock that makes show, dismiss and that destroyer take turns.
#[derive(Default)]
struct Runtime {
    show_started: Mutex<Option<Instant>>,
    generation: AtomicU64,
    lifecycle: Mutex<()>,
    acrylic: AtomicBool,
}

pub fn run() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut debug = false;
    let mut level_arg: Option<String> = None;
    let mut quit_on_start = false;
    let mut notes: Vec<String> = Vec::new();

    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--debug" => debug = true,
            "--quit" => quit_on_start = true,
            "--log" => match args.next() {
                Some(level) => level_arg = Some(level),
                None => notes.push("--log needs a level: trace, debug, info, warn or error".into()),
            },
            other => notes.push(format!("unknown argument {other:?}")),
        }
    }

    // A windowed release build has no console until we borrow the launching terminal's.
    let console = if debug || level_arg.is_some() {
        platform::attach_console()
    } else {
        false
    };

    let (config, mut config_notes) = config::load();
    notes.append(&mut config_notes);

    let level = resolve_level(debug, level_arg.as_deref(), &config, &mut notes);

    let app = tauri::Builder::default()
        // First, so a second instance is detected before any other setup runs (PRD §6.10).
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if args.iter().any(|arg| arg == "--quit") {
                quit_app(app);
            } else {
                show(app);
            }
        }))
        .plugin(logging::plugin(level, paths::logs_dir()))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state == ShortcutState::Pressed {
                        toggle(app);
                    }
                })
                .build(),
        )
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .manage(config)
        .manage(Runtime::default())
        .invoke_handler(tauri::generate_handler![
            hide_window,
            quit,
            painted,
            get_keybindings,
            get_ui,
            get_window_look,
            get_today,
            save_day
        ])
        .setup(move |app| {
            // The single-instance plugin has already exited a second process, so `--quit` here
            // means "no instance was running": nothing to stop.
            if quit_on_start {
                log::info!("quit (--quit, no running instance)");
                log::logger().flush();
                app.handle().exit(0);
                return Ok(());
            }

            for note in notes {
                log::warn!("config: {note}");
            }

            let config = app.state::<Config>();
            let mode = config.mode();
            log::info!(
                "starting mode={} window={}x{} anchor={} tint={} tint_opacity={} shadow={} shortcut={:?} check={:?} cycle_priority={:?} priority_theme={} priority_circle={} right_zone_check={} tray={} spellcheck={} autostart={} level={level} console={console}",
                mode.name(),
                config.window.width,
                config.window.height,
                config.window.vertical_anchor,
                config.window.tint,
                config.window.tint_opacity,
                config.window.shadow,
                config.shortcut.toggle,
                config.keybindings.toggle_done,
                config.keybindings.cycle_priority,
                config.ui.priority_theme,
                config.ui.priority_circle,
                config.ui.right_zone_check,
                config.ui.show_tray_icon,
                config.ui.spellcheck,
                config.startup.launch_at_login,
            );

            let (shortcut_label, shortcut_problem) =
                register_shortcut(app.handle(), &config.shortcut.toggle);

            if config.ui.show_tray_icon {
                match tray::build(
                    app.handle(),
                    &shortcut_label,
                    shortcut_problem.as_deref(),
                ) {
                    Ok(()) => log::info!("tray created"),
                    Err(err) => log::error!("could not create the tray icon: {err}"),
                }
            }

            apply_autostart(app.handle());

            // Before any window exists, so the first `get_today` has the day already loaded.
            open_day(app.handle());

            if mode != Mode::Cold {
                let window = window::create(app.handle(), &config.window)?;
                log::info!("window {} created hidden", window.label());
                if mode == Mode::Hybrid {
                    platform::set_memory_level(&window, true);
                }
            }

            #[cfg(debug_assertions)]
            log::info!("blur-hide: off in debug builds, so devtools does not dismiss the window");

            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("dot failed to build");

    // Cold and hybrid destroy the last window; that must not end the app.
    app.run(|app, event| match event {
        RunEvent::ExitRequested { api, code, .. } if code.is_none() => api.prevent_exit(),
        RunEvent::Exit => {
            // Before the logger, so a failed save is still written to the log file.
            flush(app);
            log::logger().flush();
        }
        _ => {}
    });
}

fn resolve_level(
    debug: bool,
    level_arg: Option<&str>,
    config: &Config,
    notes: &mut Vec<String>,
) -> log::LevelFilter {
    if debug {
        return log::LevelFilter::Debug;
    }

    let config_level = match logging::parse_level(&config.logging.level) {
        Some(level) => level,
        None => {
            notes.push(format!(
                "logging.level {:?} is not a level; using info",
                config.logging.level
            ));
            log::LevelFilter::Info
        }
    };

    match level_arg {
        Some(text) => match logging::parse_level(text) {
            Some(level) => level,
            None => {
                notes.push(format!(
                    "--log {text:?} is not a level; using the config value"
                ));
                config_level
            }
        },
        None => config_level,
    }
}

/// Returns the label that was actually registered, and a short message for the tray when
/// registration fails; the detail goes to the log.
fn register_shortcut(app: &AppHandle, configured: &str) -> (String, Option<String>) {
    let fallback = DEFAULT_SHORTCUT
        .parse::<Shortcut>()
        .expect("the default shortcut parses");
    let (shortcut, label) = match configured.parse::<Shortcut>() {
        Ok(shortcut) => (shortcut, configured.to_string()),
        Err(err) => {
            log::error!("shortcut {configured:?} is not valid ({err}); using {DEFAULT_SHORTCUT}");
            (fallback, DEFAULT_SHORTCUT.to_string())
        }
    };
    match app.global_shortcut().register(shortcut) {
        Ok(()) => {
            log::info!("shortcut {label:?} registered");
            (label, None)
        }
        Err(err) => {
            log::error!("could not register {label:?}: {err}");
            let problem = format!("shortcut {label} unavailable");
            (label, Some(problem))
        }
    }
}

/// The config is the only toggle; dev builds are skipped so they never register target/debug.
fn apply_autostart(app: &AppHandle) {
    use tauri_plugin_autostart::ManagerExt;

    let wanted = app.state::<Config>().startup.launch_at_login;
    if cfg!(debug_assertions) {
        log::info!("autostart: skipped in dev builds (config wants {wanted})");
        return;
    }

    let autolaunch = app.autolaunch();
    let enabled = autolaunch.is_enabled().unwrap_or(false);
    if enabled == wanted {
        log::info!("autostart: already {}", on_off(wanted));
        return;
    }
    match if wanted {
        autolaunch.enable()
    } else {
        autolaunch.disable()
    } {
        Ok(()) => log::info!("autostart: turned {}", on_off(wanted)),
        Err(err) => log::error!("autostart: could not turn {}: {err}", on_off(wanted)),
    }
}

fn on_off(value: bool) -> &'static str {
    if value { "on" } else { "off" }
}

/// The lifecycle lock: a poisoned one still serialises, so recover instead of panicking.
fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|err| err.into_inner())
}

/// Loads the current logical day, then prunes, before any window exists (PRD §6.6).
fn open_day(app: &AppHandle) {
    let config = app.state::<Config>();
    let today = day::today(config.behavior.day_start_hour);
    let storage = Storage::new(paths::days_dir());
    let items = storage.load(today);
    log::info!("day loaded day={today} items={}", items.len());
    app.manage(storage);
    app.manage(LiveList::new(today, items));
    prune_days(app);
}

/// Keeps the days folder to the retention window on every open. Runs on each show, so a
/// window left open across midnight still prunes for the day it next opens on.
fn prune_days(app: &AppHandle) {
    let Some(storage) = app.try_state::<Storage>() else {
        return;
    };
    let config = app.state::<Config>();
    let today = day::today(config.behavior.day_start_hour);
    let pruned = storage.prune(today, config.behavior.history_retention_days as usize);
    if pruned > 0 {
        log::info!("pruned {pruned} day files day={today}");
    } else {
        log::debug!("pruned 0 day files day={today}");
    }
}

/// Rollover, only in the show path and only before the window is presented (PRD §6.6).
fn roll_over(app: &AppHandle) {
    let (Some(live), Some(storage)) = (app.try_state::<LiveList>(), app.try_state::<Storage>())
    else {
        return;
    };
    let config = app.state::<Config>();
    let today = day::today(config.behavior.day_start_hour);
    if let Some(old) = live.rollover(&storage, today) {
        log::info!("rollover from={old} to={today}");
    }
}

/// Writes the live snapshot now, skipping the debounce. Safe before setup has finished.
fn flush(app: &AppHandle) {
    if let (Some(live), Some(storage)) = (app.try_state::<LiveList>(), app.try_state::<Storage>()) {
        live.flush(&storage);
    }
}

fn toggle(app: &AppHandle) {
    match app.get_webview_window("main") {
        Some(window) if window.is_visible().unwrap_or(false) => dismiss(app),
        _ => show(app),
    }
}

fn show(app: &AppHandle) {
    let config = app.state::<Config>();
    let mode = config.mode();
    let started = Instant::now();
    let runtime = app.state::<Runtime>();

    // A pending hybrid destroy is now stale.
    runtime.generation.fetch_add(1, Ordering::SeqCst);
    // Taken by `painted`, so a cold window can report as soon as its page mounts.
    *lock(&runtime.show_started) = Some(started);

    // The check-and-act is one step with `dismiss` and the idle destroyer: a show can never
    // land between that destroyer's check and its destroy.
    {
        let _lifecycle = lock(&runtime.lifecycle);

        // A second launch or tray Open on a visible window only returns focus; re-presenting
        // would reload the day and clear the caret while the owner is typing.
        if let Some(window) = app.get_webview_window("main")
            && window.is_visible().unwrap_or(false)
        {
            let _ = window.set_focus();
            return;
        }

        // A window left open across the rollover keeps its list; only an open swaps days.
        roll_over(app);
        prune_days(app);

        if let Some(window) = app.get_webview_window("main") {
            if mode == Mode::Hybrid {
                // Posted to the main thread; `show` is queued behind it, so the order holds.
                platform::set_memory_level(&window, false);
            }
            present(app, &window, started, mode);
            return;
        }

        if mode == Mode::Warm {
            log::warn!("show: warm mode has no window");
            return;
        }
    }

    // Creation must not block the caller (hotkey, tray, second launch) on the main thread,
    // and the lifecycle lock stays off it so a dismiss cannot deadlock on creation.
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let config = app.state::<Config>();
        match window::create(&app, &config.window) {
            Ok(window) => {
                // Re-taken after creation, so the destroyer cannot slip in before the show.
                let runtime = app.state::<Runtime>();
                let _lifecycle = lock(&runtime.lifecycle);
                present(&app, &window, started, mode);
            }
            Err(err) => log::error!("could not create the window: {err}"),
        }
    });
}

fn present(app: &AppHandle, window: &WebviewWindow, started: Instant, mode: Mode) {
    if let Err(err) = window::place(window, &app.state::<Config>().window) {
        log::warn!("could not place the window: {err}");
    }
    if let Err(err) = window.show() {
        log::error!("show failed: {err}");
    }
    if let Err(err) = window.set_focus() {
        log::warn!("focus failed: {err}");
    }
    // For warm this is the dispatch time; `paint` is the comparable number across modes.
    log::info!(
        "show mode={} show_ms={:.1}",
        mode.name(),
        started.elapsed().as_secs_f64() * 1000.0
    );
    let _ = app.emit_to("main", "window-shown", ());
}

fn dismiss(app: &AppHandle) {
    let config = app.state::<Config>();
    let mode = config.mode();
    let runtime = app.state::<Runtime>();
    // Held across the visibility check and the hide, so no show can interleave.
    let _lifecycle = lock(&runtime.lifecycle);
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    if !window.is_visible().unwrap_or(false) {
        return;
    }

    let started = Instant::now();
    match mode {
        Mode::Cold => {
            let _ = window.destroy();
        }
        Mode::Hybrid => {
            platform::set_memory_level(&window, true);
            let _ = window.hide();
            schedule_idle_destroy(app, config.behavior.hybrid_idle_destroy_minutes);
        }
        Mode::Warm => {
            let _ = window.hide();
        }
    }
    log::info!(
        "hide mode={} hide_ms={:.1}",
        mode.name(),
        started.elapsed().as_secs_f64() * 1000.0
    );
    // The window is already gone or hidden, so the write never depends on the webview.
    flush(app);
}

/// One sleeping thread per hide, cancelled by the generation counter on the next show.
fn schedule_idle_destroy(app: &AppHandle, minutes: i64) {
    if minutes <= 0 {
        return;
    }
    let generation = app
        .state::<Runtime>()
        .generation
        .fetch_add(1, Ordering::SeqCst)
        + 1;
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs((minutes as u64).saturating_mul(60)));
        let runtime = app.state::<Runtime>();
        // The same lock as show and dismiss: check and destroy are one act.
        let _lifecycle = lock(&runtime.lifecycle);
        if runtime.generation.load(Ordering::SeqCst) != generation {
            return;
        }
        if let Some(window) = app.get_webview_window("main")
            && !window.is_visible().unwrap_or(true)
            && window.destroy().is_ok()
        {
            log::info!("hybrid: window destroyed after {minutes} min hidden");
            // The webview is gone, so the hidden list is Rust's to write now.
            flush(&app);
        }
    });
}

fn quit_app(app: &AppHandle) {
    flush(app);
    log::info!("quit");
    log::logger().flush();
    app.exit(0);
}

#[tauri::command]
fn hide_window(app: AppHandle) {
    dismiss(&app);
}

#[tauri::command]
fn quit(app: AppHandle) {
    quit_app(&app);
}

/// The window-local keys React matches against, in the config file's spelling.
#[tauri::command]
fn get_keybindings(config: tauri::State<Config>) -> config::Keybindings {
    config.keybindings.clone()
}

/// The screen settings React reads once: the spellcheck underline.
#[tauri::command]
fn get_ui(config: tauri::State<Config>) -> config::Ui {
    config.ui.clone()
}

/// The card tint and whether acrylic was applied; false means the solid fallback.
#[derive(serde::Serialize)]
struct WindowLook {
    tint: String,
    tint_opacity: f64,
    acrylic: bool,
}

#[tauri::command]
fn get_window_look(config: tauri::State<Config>, runtime: tauri::State<Runtime>) -> WindowLook {
    WindowLook {
        tint: config.window.tint.clone(),
        tint_opacity: config.window.tint_opacity,
        acrylic: runtime.acrylic.load(Ordering::SeqCst),
    }
}

/// `get_today`'s payload: the loaded logical day as `YYYY-MM-DD`, and its Items.
#[derive(serde::Serialize)]
struct Today {
    day: String,
    items: Vec<Item>,
}

/// The loaded day. It never swaps days; a rollover only happens in the show path.
#[tauri::command]
fn get_today(live: tauri::State<LiveList>) -> Today {
    let (day, items) = live.get();
    Today {
        day: day.to_string(),
        items,
    }
}

/// The whole list after every mutation. Rust stamps the day; the frontend never sends one.
#[tauri::command]
fn save_day(app: AppHandle, items: Vec<Item>) {
    let Some(live) = app.try_state::<LiveList>() else {
        return;
    };
    // Every save replaces the pending payload; the live timer picks the newest one up, so a
    // burst of edits leaves one sleeping thread, not one per keystroke.
    if !live.snapshot(items) {
        return;
    }
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_millis(SAVE_DEBOUNCE_MS));
            if let (Some(live), Some(storage)) =
                (app.try_state::<LiveList>(), app.try_state::<Storage>())
                && live.write_if_current(&storage)
            {
                return;
            }
        }
    });
}

/// The frontend says a frame has been painted; the press timestamp lives in Rust.
#[tauri::command]
fn painted(app: AppHandle) {
    let runtime = app.state::<Runtime>();
    match lock(&runtime.show_started).take() {
        Some(started) => log::info!(
            "paint paint_ms={:.1}",
            started.elapsed().as_secs_f64() * 1000.0
        ),
        None => log::debug!("paint: no show in flight"),
    }
}
