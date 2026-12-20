use std::path::PathBuf;
use tauri::Wry;
use tauri::plugin::TauriPlugin;
use tauri_plugin_log::{RotationStrategy, Target, TargetKind, TimezoneStrategy};

const MAX_LOG_BYTES: u128 = 5 * 1024 * 1024;

/// File always, plus stdout (which goes nowhere when no console is attached).
pub fn plugin(level: log::LevelFilter, dir: PathBuf) -> TauriPlugin<Wry> {
    tauri_plugin_log::Builder::new()
        .level(level)
        .targets([
            Target::new(TargetKind::Stdout),
            Target::new(TargetKind::Folder {
                path: dir,
                file_name: Some("dot".into()),
            }),
        ])
        .max_file_size(MAX_LOG_BYTES)
        .rotation_strategy(RotationStrategy::KeepOne)
        .timezone_strategy(TimezoneStrategy::UseLocal)
        .build()
}

pub fn parse_level(text: &str) -> Option<log::LevelFilter> {
    Some(match text.trim().to_ascii_lowercase().as_str() {
        "trace" => log::LevelFilter::Trace,
        "debug" => log::LevelFilter::Debug,
        "info" => log::LevelFilter::Info,
        "warn" => log::LevelFilter::Warn,
        "error" => log::LevelFilter::Error,
        _ => return None,
    })
}
