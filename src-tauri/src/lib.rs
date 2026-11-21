mod config;
mod logging;
mod paths;
mod platform;
mod window;

use config::Config;
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

const DEFAULT_SHORTCUT: &str = "Alt+Shift+N";

pub fn run() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut debug = false;
    let mut level_arg: Option<String> = None;
    let mut notes: Vec<String> = Vec::new();

    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--debug" => debug = true,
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

    tauri::Builder::default()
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
        .manage(config)
        .invoke_handler(tauri::generate_handler![hide_window, quit])
        .setup(move |app| {
            for note in notes {
                log::warn!("config: {note}");
            }

            let config = app.state::<Config>();
            log::info!(
                "starting window={}x{} anchor={} shortcut={:?} level={level} console={console}",
                config.window.width,
                config.window.height,
                config.window.vertical_anchor,
                config.shortcut.toggle,
            );

            let fallback = DEFAULT_SHORTCUT
                .parse::<Shortcut>()
                .expect("the default shortcut parses");
            let (shortcut, label) = match config.shortcut.toggle.parse::<Shortcut>() {
                Ok(shortcut) => (shortcut, config.shortcut.toggle.clone()),
                Err(err) => {
                    log::error!(
                        "shortcut {:?} is not valid ({err}); using {DEFAULT_SHORTCUT}",
                        config.shortcut.toggle
                    );
                    (fallback, DEFAULT_SHORTCUT.to_string())
                }
            };
            match app.global_shortcut().register(shortcut) {
                Ok(()) => log::info!("shortcut {label:?} registered"),
                Err(err) => log::error!("could not register {label:?}: {err}"),
            }

            let window = window::create(app.handle(), &config.window)?;
            log::info!("window {} created hidden", window.label());

            #[cfg(not(debug_assertions))]
            {
                use tauri::WindowEvent;

                let hidden = window.clone();
                window.on_window_event(move |event| {
                    if let WindowEvent::Focused(false) = event
                        && hidden.is_visible().unwrap_or(false)
                    {
                        let _ = hidden.hide();
                        log::info!("hide (focus lost)");
                    }
                });
            }
            #[cfg(debug_assertions)]
            log::info!("blur-hide: off in debug builds, so devtools does not dismiss the window");

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("dot failed to run");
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

fn toggle(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        log::error!("no window to toggle");
        return;
    };

    if window.is_visible().unwrap_or(false) {
        let _ = window.hide();
        log::info!("hide (shortcut)");
        return;
    }

    if let Err(err) = window::place(&window, &app.state::<Config>().window) {
        log::warn!("could not place the window: {err}");
    }
    if let Err(err) = window.show() {
        log::error!("show failed: {err}");
    }
    if let Err(err) = window.set_focus() {
        log::warn!("focus failed: {err}");
    }
    log::info!("show");
}

#[tauri::command]
fn hide_window(app: AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
        log::info!("hide (esc)");
    }
}

/// Temporary until the tray and `--quit` arrive in Phase 2.
#[tauri::command]
fn quit(app: AppHandle) {
    log::info!("quit");
    log::logger().flush();
    app.exit(0);
}
