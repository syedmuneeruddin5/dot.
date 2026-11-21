use std::path::PathBuf;

/// `%APPDATA%\dot` on Windows, the XDG config home elsewhere. Fixed by PRD §6.6,
/// independent of the bundle identifier.
pub fn app_dir() -> PathBuf {
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
    };
    base.unwrap_or_else(|| PathBuf::from(".")).join("dot")
}

pub fn config_file() -> PathBuf {
    app_dir().join("config.toml")
}

pub fn logs_dir() -> PathBuf {
    app_dir().join("logs")
}
