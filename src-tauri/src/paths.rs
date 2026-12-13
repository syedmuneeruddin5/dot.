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

/// Dev builds read the project's own `config.toml` so it sits beside the code; a release
/// build keeps the PRD location.
pub fn config_file() -> PathBuf {
    if cfg!(debug_assertions)
        && let Some(root) = Path::new(env!("CARGO_MANIFEST_DIR")).parent()
    {
        return root.join("config.toml");
    }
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
