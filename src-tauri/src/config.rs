use serde::Deserialize;

const DEFAULT_CONFIG: &str = include_str!("../config.default.toml");

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Config {
    pub window: Window,
    pub shortcut: Shortcut,
    pub logging: Logging,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(default)]
pub struct Window {
    pub width: f64,
    pub height: f64,
    /// The window's centre as a fraction of the monitor work area.
    pub vertical_anchor: f64,
}

impl Default for Window {
    fn default() -> Self {
        Self {
            width: 560.0,
            height: 420.0,
            vertical_anchor: 0.42,
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(default)]
pub struct Shortcut {
    pub toggle: String,
}

impl Default for Shortcut {
    fn default() -> Self {
        Self {
            toggle: "Alt+Shift+N".into(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(default)]
pub struct Logging {
    pub level: String,
}

impl Default for Logging {
    fn default() -> Self {
        Self {
            level: "info".into(),
        }
    }
}

/// Reads the config file, writing it with defaults when it is missing.
/// A broken file is reported and left alone, and the defaults are used instead.
pub fn load() -> (Config, Vec<String>) {
    let path = crate::paths::config_file();

    if !path.exists() {
        if let Some(parent) = path.parent()
            && let Err(err) = std::fs::create_dir_all(parent)
        {
            return (
                Config::default(),
                vec![format!("could not create {}: {err}", parent.display())],
            );
        }
        if let Err(err) = std::fs::write(&path, DEFAULT_CONFIG) {
            return (
                Config::default(),
                vec![format!("could not write {}: {err}", path.display())],
            );
        }
    }

    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(err) => {
            return (
                Config::default(),
                vec![format!("could not read {}: {err}", path.display())],
            );
        }
    };

    let mut config = match toml::from_str::<Config>(&text) {
        Ok(config) => config,
        Err(err) => {
            return (
                Config::default(),
                vec![format!("{} is not valid: {err}", path.display())],
            );
        }
    };

    let mut notes = Vec::new();
    validate(&mut config, &mut notes);
    (config, notes)
}

/// A hand-edited file is a trust boundary: out-of-range numbers fall back to defaults.
fn validate(config: &mut Config, notes: &mut Vec<String>) {
    let fallback = Window::default();

    if !(config.window.width.is_finite() && config.window.width > 0.0) {
        notes.push(format!(
            "window.width {} is not a positive number; using {}",
            config.window.width, fallback.width
        ));
        config.window.width = fallback.width;
    }
    if !(config.window.height.is_finite() && config.window.height > 0.0) {
        notes.push(format!(
            "window.height {} is not a positive number; using {}",
            config.window.height, fallback.height
        ));
        config.window.height = fallback.height;
    }
    if !config.window.vertical_anchor.is_finite() {
        notes.push(format!(
            "window.vertical_anchor {} is not a number; using {}",
            config.window.vertical_anchor, fallback.vertical_anchor
        ));
        config.window.vertical_anchor = fallback.vertical_anchor;
    } else {
        let clamped = config.window.vertical_anchor.clamp(0.0, 1.0);
        if clamped != config.window.vertical_anchor {
            notes.push(format!(
                "window.vertical_anchor {} is outside 0..1; using {clamped}",
                config.window.vertical_anchor
            ));
            config.window.vertical_anchor = clamped;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_file_matches_defaults() {
        assert_eq!(
            toml::from_str::<Config>(DEFAULT_CONFIG).expect("the shipped file parses"),
            Config::default()
        );
    }

    #[test]
    fn a_partial_file_keeps_the_other_defaults() {
        let config: Config =
            toml::from_str("[window]\nwidth = 700\n").expect("partial file parses");
        assert_eq!(config.window.width, 700.0);
        assert_eq!(config.window.height, Window::default().height);
        assert_eq!(config.shortcut.toggle, "Alt+Shift+N");
    }

    #[test]
    fn broken_toml_is_an_error() {
        assert!(toml::from_str::<Config>("[window\nwidth =").is_err());
    }

    #[test]
    fn out_of_range_numbers_fall_back() {
        let mut config = Config::default();
        config.window.width = -1.0;
        config.window.vertical_anchor = 9.0;
        let mut notes = Vec::new();

        validate(&mut config, &mut notes);

        assert_eq!(config.window.width, Window::default().width);
        assert_eq!(config.window.vertical_anchor, 1.0);
        assert_eq!(notes.len(), 2);
    }
}
