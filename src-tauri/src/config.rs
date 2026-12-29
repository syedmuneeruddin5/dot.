use serde::{Deserialize, Serialize};

/// The shipped template, written to the live config path when that file is missing.
const CONFIG_TEMPLATE: &str = include_str!("../config.template.toml");

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Config {
    pub window: Window,
    pub shortcut: Shortcut,
    pub keybindings: Keybindings,
    pub behavior: Behavior,
    pub ui: Ui,
    pub startup: Startup,
    pub logging: Logging,
}

/// How much of the app stays resident while hidden. See PRD §6.4.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    Warm,
    Cold,
    Hybrid,
}

impl Mode {
    pub fn parse(text: &str) -> Option<Self> {
        Some(match text.trim().to_ascii_lowercase().as_str() {
            "warm" => Self::Warm,
            "cold" => Self::Cold,
            "hybrid" => Self::Hybrid,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Warm => "warm",
            Self::Cold => "cold",
            Self::Hybrid => "hybrid",
        }
    }
}

impl Config {
    /// Validation normalises `run_mode`, so this only falls back if it was skipped.
    pub fn mode(&self) -> Mode {
        Mode::parse(&self.behavior.run_mode).unwrap_or(Mode::Hybrid)
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(default)]
pub struct Window {
    pub width: f64,
    pub height: f64,
    /// The window's centre as a fraction of the monitor work area.
    pub vertical_anchor: f64,
    /// Card tint over the acrylic backdrop, `#rrggbb`.
    pub tint: String,
    /// Tint strength, 0–1.
    pub tint_opacity: f64,
    /// Always on in effect: Windows rounds the window only while it has a shadow.
    pub shadow: bool,
}

impl Default for Window {
    fn default() -> Self {
        Self {
            width: 560.0,
            height: 420.0,
            vertical_anchor: 0.42,
            tint: "#0e0e0f".into(),
            tint_opacity: 0.8,
            shadow: true,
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

/// Window-local keys, in the config spelling. The frontend matches them against the DOM.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct Keybindings {
    pub toggle_done: String,
    pub move_up: String,
    pub move_down: String,
    pub cycle_priority: String,
}

impl Default for Keybindings {
    fn default() -> Self {
        Self {
            toggle_done: "Ctrl+.".into(),
            move_up: "Alt+Up".into(),
            move_down: "Alt+Down".into(),
            cycle_priority: "Alt+P".into(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(default)]
pub struct Behavior {
    pub run_mode: String,
    /// Hybrid only: destroy the hidden window after this many idle minutes. `0` = never.
    pub hybrid_idle_destroy_minutes: i64,
    /// The hour a new logical day starts, 0–23. See PRD §6.2.
    pub day_start_hour: i64,
    /// How many logical days stay on disk.
    pub history_retention_days: i64,
}

impl Default for Behavior {
    fn default() -> Self {
        Self {
            run_mode: "hybrid".into(),
            hybrid_idle_destroy_minutes: 10,
            day_start_hour: 4,
            history_retention_days: 30,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct Ui {
    pub show_tray_icon: bool,
    /// WebView2's red underline; off because it fights the quiet look.
    pub spellcheck: bool,
    /// Priority colour theme: classic | aurora | twilight | ember.
    pub priority_theme: String,
    /// Priority circle style: flat | satin | coin | coin-muted | coin-dark.
    pub priority_circle: String,
    /// Right 40% of an Item toggles the check; false makes the whole row text.
    pub right_zone_check: bool,
}

impl Default for Ui {
    fn default() -> Self {
        Self {
            show_tray_icon: true,
            spellcheck: false,
            priority_theme: "classic".into(),
            priority_circle: "flat".into(),
            right_zone_check: false,
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(default)]
pub struct Startup {
    pub launch_at_login: bool,
}

impl Default for Startup {
    fn default() -> Self {
        Self {
            launch_at_login: true,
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
        if let Err(err) = std::fs::write(&path, CONFIG_TEMPLATE) {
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

/// Beyond this, WebView2 creation fails and the app never starts; a hand-edited file is a
/// trust boundary, so an absurd size falls back rather than reproducing the failure.
const MAX_WINDOW: f64 = 10_000.0;

fn is_hex_colour(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() == 7 && bytes[0] == b'#' && bytes[1..].iter().all(u8::is_ascii_hexdigit)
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
    if config.window.width > MAX_WINDOW {
        notes.push(format!(
            "window.width {} is too large; using {}",
            config.window.width, fallback.width
        ));
        config.window.width = fallback.width;
    }
    if config.window.height > MAX_WINDOW {
        notes.push(format!(
            "window.height {} is too large; using {}",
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
    if !is_hex_colour(&config.window.tint) {
        notes.push(format!(
            "window.tint {:?} is not #rrggbb; using {}",
            config.window.tint, fallback.tint
        ));
        config.window.tint = fallback.tint.clone();
    }
    if !config.window.tint_opacity.is_finite() {
        notes.push(format!(
            "window.tint_opacity {} is not a number; using {}",
            config.window.tint_opacity, fallback.tint_opacity
        ));
        config.window.tint_opacity = fallback.tint_opacity;
    } else {
        let clamped = config.window.tint_opacity.clamp(0.0, 1.0);
        if clamped != config.window.tint_opacity {
            notes.push(format!(
                "window.tint_opacity {} is outside 0..1; using {clamped}",
                config.window.tint_opacity
            ));
            config.window.tint_opacity = clamped;
        }
    }
    if !config.window.shadow {
        notes
            .push("window.shadow cannot be off; the shadow is required for rounded corners".into());
        config.window.shadow = true;
    }

    let bindings = Keybindings::default();
    for (name, value, fallback) in [
        (
            "toggle_done",
            &mut config.keybindings.toggle_done,
            &bindings.toggle_done,
        ),
        (
            "move_up",
            &mut config.keybindings.move_up,
            &bindings.move_up,
        ),
        (
            "move_down",
            &mut config.keybindings.move_down,
            &bindings.move_down,
        ),
        (
            "cycle_priority",
            &mut config.keybindings.cycle_priority,
            &bindings.cycle_priority,
        ),
    ] {
        if value.trim().is_empty() {
            notes.push(format!("keybindings.{name} is empty; using {fallback}"));
            *value = fallback.clone();
        }
    }

    let theme = config.ui.priority_theme.trim().to_ascii_lowercase();
    if matches!(theme.as_str(), "classic" | "aurora" | "twilight" | "ember") {
        config.ui.priority_theme = theme;
    } else {
        notes.push(format!(
            "ui.priority_theme {:?} is not classic, aurora, twilight or ember; using {}",
            config.ui.priority_theme,
            Ui::default().priority_theme
        ));
        config.ui.priority_theme = Ui::default().priority_theme;
    }

    let circle = config.ui.priority_circle.trim().to_ascii_lowercase();
    if matches!(
        circle.as_str(),
        "flat" | "satin" | "coin" | "coin-muted" | "coin-dark"
    ) {
        config.ui.priority_circle = circle;
    } else {
        notes.push(format!(
            "ui.priority_circle {:?} is not flat, satin, coin, coin-muted or coin-dark; using {}",
            config.ui.priority_circle,
            Ui::default().priority_circle
        ));
        config.ui.priority_circle = Ui::default().priority_circle;
    }

    if Mode::parse(&config.behavior.run_mode).is_none() {
        notes.push(format!(
            "behavior.run_mode {:?} is not warm, cold or hybrid; using {}",
            config.behavior.run_mode,
            Behavior::default().run_mode
        ));
        config.behavior.run_mode = Behavior::default().run_mode;
    }
    if config.behavior.hybrid_idle_destroy_minutes < 0 {
        notes.push(format!(
            "behavior.hybrid_idle_destroy_minutes {} is negative; using {}",
            config.behavior.hybrid_idle_destroy_minutes,
            Behavior::default().hybrid_idle_destroy_minutes
        ));
        config.behavior.hybrid_idle_destroy_minutes =
            Behavior::default().hybrid_idle_destroy_minutes;
    }
    if !(0..=23).contains(&config.behavior.day_start_hour) {
        notes.push(format!(
            "behavior.day_start_hour {} is not 0..23; using {}",
            config.behavior.day_start_hour,
            Behavior::default().day_start_hour
        ));
        config.behavior.day_start_hour = Behavior::default().day_start_hour;
    }
    if config.behavior.history_retention_days < 1 {
        notes.push(format!(
            "behavior.history_retention_days {} is below 1; using {}",
            config.behavior.history_retention_days,
            Behavior::default().history_retention_days
        ));
        config.behavior.history_retention_days = Behavior::default().history_retention_days;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_file_matches_defaults() {
        assert_eq!(
            toml::from_str::<Config>(CONFIG_TEMPLATE).expect("the shipped file parses"),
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
        assert!(!config.ui.right_zone_check);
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

    #[test]
    fn an_empty_keybinding_falls_back() {
        let mut config = Config::default();
        config.keybindings.toggle_done = "  ".into();
        let mut notes = Vec::new();

        validate(&mut config, &mut notes);

        assert_eq!(config.keybindings.toggle_done, "Ctrl+.");
        assert_eq!(notes.len(), 1);
    }

    #[test]
    fn empty_move_bindings_fall_back() {
        let mut config = Config::default();
        config.keybindings.move_up = "".into();
        config.keybindings.move_down = " ".into();
        let mut notes = Vec::new();

        validate(&mut config, &mut notes);

        assert_eq!(config.keybindings.move_up, "Alt+Up");
        assert_eq!(config.keybindings.move_down, "Alt+Down");
        assert_eq!(notes.len(), 2);
    }

    #[test]
    fn an_enormous_window_falls_back() {
        let mut config = Config::default();
        config.window.width = 1e300;
        config.window.height = 1e300;
        let mut notes = Vec::new();

        validate(&mut config, &mut notes);

        assert_eq!(config.window.width, Window::default().width);
        assert_eq!(config.window.height, Window::default().height);
        assert_eq!(notes.len(), 2);
    }

    #[test]
    fn run_mode_is_parsed_case_insensitively() {
        assert_eq!(Mode::parse(" Cold "), Some(Mode::Cold));
        assert_eq!(Mode::parse("HYBRID"), Some(Mode::Hybrid));
        assert_eq!(Mode::parse("lukewarm"), None);
    }

    #[test]
    fn an_unknown_run_mode_falls_back_to_hybrid() {
        let mut config = Config::default();
        config.behavior.run_mode = "lukewarm".into();
        let mut notes = Vec::new();

        validate(&mut config, &mut notes);

        assert_eq!(config.mode(), Mode::Hybrid);
        assert_eq!(notes.len(), 1);
    }

    #[test]
    fn a_negative_idle_destroy_falls_back() {
        let mut config = Config::default();
        config.behavior.hybrid_idle_destroy_minutes = -5;
        let mut notes = Vec::new();

        validate(&mut config, &mut notes);

        assert_eq!(
            config.behavior.hybrid_idle_destroy_minutes,
            Behavior::default().hybrid_idle_destroy_minutes
        );
        assert_eq!(notes.len(), 1);
    }

    #[test]
    fn an_out_of_range_day_start_hour_falls_back() {
        let mut config = Config::default();
        config.behavior.day_start_hour = 24;
        let mut notes = Vec::new();

        validate(&mut config, &mut notes);

        assert_eq!(config.behavior.day_start_hour, 4);
        assert_eq!(notes.len(), 1);
    }

    #[test]
    fn a_bad_tint_falls_back() {
        for bad in ["#fff", "0e0e0f", "#0e0e0g", "red", ""] {
            let mut config = Config::default();
            config.window.tint = bad.into();
            let mut notes = Vec::new();

            validate(&mut config, &mut notes);

            assert_eq!(config.window.tint, "#0e0e0f", "input {bad:?}");
            assert_eq!(notes.len(), 1, "input {bad:?}");
        }
    }

    #[test]
    fn a_hex_tint_is_kept() {
        let mut config = Config::default();
        config.window.tint = "#AABBCC".into();
        let mut notes = Vec::new();

        validate(&mut config, &mut notes);

        assert_eq!(config.window.tint, "#AABBCC");
        assert!(notes.is_empty());
    }

    #[test]
    fn tint_opacity_is_clamped_or_reset() {
        let mut config = Config::default();
        config.window.tint_opacity = 1.5;
        let mut notes = Vec::new();
        validate(&mut config, &mut notes);
        assert_eq!(config.window.tint_opacity, 1.0);
        assert_eq!(notes.len(), 1);

        config.window.tint_opacity = -0.2;
        notes.clear();
        validate(&mut config, &mut notes);
        assert_eq!(config.window.tint_opacity, 0.0);
        assert_eq!(notes.len(), 1);

        config.window.tint_opacity = f64::NAN;
        notes.clear();
        validate(&mut config, &mut notes);
        assert_eq!(config.window.tint_opacity, 0.8);
        assert_eq!(notes.len(), 1);
    }

    #[test]
    fn shadow_cannot_be_turned_off() {
        let mut config = Config::default();
        config.window.shadow = false;
        let mut notes = Vec::new();

        validate(&mut config, &mut notes);

        assert!(config.window.shadow);
        assert_eq!(notes.len(), 1);
    }

    #[test]
    fn a_bad_history_retention_falls_back() {
        let mut config = Config::default();
        config.behavior.history_retention_days = 0;
        let mut notes = Vec::new();

        validate(&mut config, &mut notes);

        assert_eq!(config.behavior.history_retention_days, 30);
        assert_eq!(notes.len(), 1);
    }

    #[test]
    fn priority_defaults_match_the_agreed_initial_values() {
        let config = Config::default();

        assert_eq!(config.keybindings.cycle_priority, "Alt+P");
        assert_eq!(config.ui.priority_theme, "classic");
        assert_eq!(config.ui.priority_circle, "flat");
        assert!(!config.ui.right_zone_check);
    }

    #[test]
    fn an_empty_cycle_priority_falls_back() {
        let mut config = Config::default();
        config.keybindings.cycle_priority = " ".into();
        let mut notes = Vec::new();

        validate(&mut config, &mut notes);

        assert_eq!(config.keybindings.cycle_priority, "Alt+P");
        assert_eq!(notes.len(), 1);
    }

    #[test]
    fn priority_theme_is_case_insensitive_and_unknown_falls_back() {
        let mut config = Config::default();
        config.ui.priority_theme = " Twilight ".into();
        let mut notes = Vec::new();

        validate(&mut config, &mut notes);

        assert_eq!(config.ui.priority_theme, "twilight");
        assert!(notes.is_empty());

        config.ui.priority_theme = " Aurora ".into();
        validate(&mut config, &mut notes);
        assert_eq!(config.ui.priority_theme, "aurora");
        assert!(notes.is_empty());

        config.ui.priority_theme = "peony".into();
        validate(&mut config, &mut notes);
        assert_eq!(config.ui.priority_theme, "classic");
        assert_eq!(notes.len(), 1);
    }

    #[test]
    fn priority_circle_is_case_insensitive_and_unknown_falls_back() {
        let mut config = Config::default();
        config.ui.priority_circle = "Coin-Muted".into();
        let mut notes = Vec::new();

        validate(&mut config, &mut notes);

        assert_eq!(config.ui.priority_circle, "coin-muted");
        assert!(notes.is_empty());

        config.ui.priority_circle = "gloss".into();
        validate(&mut config, &mut notes);
        assert_eq!(config.ui.priority_circle, "flat");
        assert_eq!(notes.len(), 1);
    }
}
