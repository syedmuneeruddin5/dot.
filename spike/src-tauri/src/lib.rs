mod platform;
mod stats;
mod window;

use stats::{Config, Mode, Stats, Summary};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

const SHORTCUT: &str = "Alt+Shift+N";

pub fn run() {
    let args: Vec<String> = std::env::args().collect();
    let cfg = Config::from_args(&args);
    let debug = args.iter().any(|a| a == "--debug");
    let selftest = args.iter().any(|a| a == "--selftest");

    // A release build is windowed, so there is no terminal to print to until we borrow the parent's.
    let console_attached = if debug {
        platform::attach_console()
    } else {
        false
    };

    let app = tauri::Builder::default()
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(if debug {
                    log::LevelFilter::Debug
                } else {
                    log::LevelFilter::Info
                })
                .build(),
        )
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state == ShortcutState::Pressed {
                        toggle(app);
                    }
                })
                .build(),
        )
        .invoke_handler(tauri::generate_handler![
            spike_state,
            report_paint,
            spike_hide,
            spike_quit
        ])
        .setup(move |app| {
            app.manage(Mutex::new(Stats::new(cfg)));

            let registered = app.global_shortcut().register(SHORTCUT);
            if let Err(err) = &registered {
                log::error!("shortcut {SHORTCUT} failed to register: {err}");
            }
            app.state::<Mutex<Stats>>().lock().unwrap().shortcut_ok = registered.is_ok();
            log::info!(
                "dot-spike starting mode={} effect={} shadow={} shortcut_ok={} console_attached={console_attached}",
                cfg.mode_name(),
                cfg.effect_name(),
                cfg.shadow,
                registered.is_ok()
            );

            if cfg.mode != Mode::Cold {
                let win = window::create(app.handle(), cfg)?;
                if cfg.mode == Mode::Hybrid {
                    platform::set_memory_level(&win, true);
                }
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("failed to build dot-spike");

    if selftest {
        log::info!("selftest: info line reaches the terminal");
        log::warn!("selftest: warn line reaches the terminal");
        log::error!("selftest: error line reaches the terminal");
        std::process::exit(0);
    }

    app.run(|_, event| {
        // Cold mode has no window while hidden, so closing the last one must not end the process.
        if let tauri::RunEvent::ExitRequested { api, code, .. } = event {
            if code.is_none() {
                api.prevent_exit();
            }
        }
    });
}

fn toggle(app: &AppHandle) {
    let cfg = app.state::<Mutex<Stats>>().lock().unwrap().cfg;

    match app.get_webview_window("main") {
        Some(win) if win.is_visible().unwrap_or(false) => hide(&win, cfg),
        Some(win) => {
            begin_press(app);
            match cfg.mode {
                Mode::Hybrid => {
                    let app = app.clone();
                    tauri::async_runtime::spawn(async move {
                        if let Some(win) = app.get_webview_window("main") {
                            platform::set_memory_level(&win, false);
                            present(&app, &win, cfg);
                        }
                    });
                }
                _ => present(app, &win, cfg),
            }
        }
        None if cfg.mode == Mode::Cold => {
            begin_press(app);
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                match window::create(&app, cfg) {
                    Ok(win) => present(&app, &win, cfg),
                    Err(err) => log::error!("cold window creation failed: {err}"),
                }
            });
        }
        None => log::warn!("toggle with no window in {} mode", cfg.mode_name()),
    }
}

fn begin_press(app: &AppHandle) {
    let source = platform::foreground_title();
    app.state::<Mutex<Stats>>()
        .lock()
        .unwrap()
        .begin_press(source);
}

fn present(app: &AppHandle, win: &WebviewWindow, cfg: Config) {
    if let Err(err) = win.show() {
        log::error!("show failed: {err}");
    }
    let _ = win.set_focus();

    let show_ms = app.state::<Mutex<Stats>>().lock().unwrap().record_show();
    log::info!("show mode={} show_ms={show_ms:.1}", cfg.mode_name());

    let _ = app.emit_to("main", "spike:show", ());
}

fn hide(win: &WebviewWindow, cfg: Config) {
    match cfg.mode {
        Mode::Hybrid => {
            // `with_webview` needs the main thread; the event loop must keep pumping while it waits.
            let win = win.clone();
            tauri::async_runtime::spawn(async move {
                platform::set_memory_level(&win, true);
                let _ = win.hide();
            });
        }
        Mode::Cold => {
            let _ = win.hide();
            let _ = win.destroy();
        }
        Mode::Warm => {
            let _ = win.hide();
        }
    }
    log::info!("hide mode={}", cfg.mode_name());
}

#[tauri::command]
fn spike_state(state: State<Mutex<Stats>>) -> Summary {
    state.lock().unwrap().summary()
}

#[tauri::command]
fn report_paint(state: State<Mutex<Stats>>, focused: bool) -> Summary {
    let mut stats = state.lock().unwrap();
    if let Some(paint_ms) = stats.record_paint(focused) {
        log::info!(
            "paint paint_ms={paint_ms:.1} focus={focused} source={:?}",
            stats.source()
        );
    }
    stats.summary()
}

#[tauri::command]
fn spike_hide(app: AppHandle) {
    let cfg = app.state::<Mutex<Stats>>().lock().unwrap().cfg;
    if let Some(win) = app.get_webview_window("main") {
        hide(&win, cfg);
    }
}

#[tauri::command]
fn spike_quit(app: AppHandle) {
    app.exit(0);
}
