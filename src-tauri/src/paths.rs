use std::path::{Path, PathBuf};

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

/// The live config: the dev file in dev builds, the installed file otherwise.
pub fn config_file() -> PathBuf {
    if cfg!(debug_assertions) {
        dev_config_file()
    } else {
        installed_config_file()
    }
}

/// The tracked dev config at the repo root. Never shipped and never read by a release
/// build; edit it alongside `src-tauri/config.template.toml`.
pub fn dev_config_file() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("config.dev.toml")
}

/// The config a release build reads: `%APPDATA%\dot\config.toml` on Windows.
pub fn installed_config_file() -> PathBuf {
    app_dir().join("config.toml")
}

pub fn logs_dir() -> PathBuf {
    app_dir().join("logs")
}

/// Dev builds keep their days at the repo root so testing never touches the real list.
pub fn days_dir() -> PathBuf {
    if cfg!(debug_assertions)
        && let Some(root) = Path::new(env!("CARGO_MANIFEST_DIR")).parent()
    {
        return root.join("days");
    }
    app_dir().join("days")
}
