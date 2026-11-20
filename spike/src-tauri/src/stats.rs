use serde::Serialize;
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Warm,
    Cold,
    Hybrid,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    Acrylic,
    None,
}

#[derive(Clone, Copy)]
pub struct Config {
    pub mode: Mode,
    pub effect: Effect,
    pub shadow: bool,
    pub radius: f64,
}

impl Config {
    pub fn from_args(args: &[String]) -> Self {
        let mut cfg = Config {
            mode: Mode::Warm,
            effect: Effect::Acrylic,
            shadow: true,
            radius: 8.0,
        };
        let mut i = 1;
        while i < args.len() {
            match args[i].as_str() {
                "--mode" if i + 1 < args.len() => {
                    cfg.mode = match args[i + 1].as_str() {
                        "cold" => Mode::Cold,
                        "hybrid" => Mode::Hybrid,
                        _ => Mode::Warm,
                    };
                    i += 2;
                }
                "--effect" if i + 1 < args.len() => {
                    cfg.effect = if args[i + 1] == "none" {
                        Effect::None
                    } else {
                        Effect::Acrylic
                    };
                    i += 2;
                }
                "--shadow" if i + 1 < args.len() => {
                    cfg.shadow = args[i + 1] != "off";
                    i += 2;
                }
                "--radius" if i + 1 < args.len() => {
                    cfg.radius = args[i + 1].parse().unwrap_or(8.0);
                    i += 2;
                }
                _ => i += 1,
            }
        }
        cfg
    }

    pub fn mode_name(&self) -> &'static str {
        match self.mode {
            Mode::Warm => "warm",
            Mode::Cold => "cold",
            Mode::Hybrid => "hybrid",
        }
    }

    pub fn effect_name(&self) -> &'static str {
        match self.effect {
            Effect::Acrylic => "acrylic",
            Effect::None => "solid",
        }
    }
}

pub struct Stats {
    pub cfg: Config,
    pub shortcut_ok: bool,
    presses: u32,
    show_ms: Vec<f64>,
    paint_ms: Vec<f64>,
    last_show: Option<f64>,
    last_paint: Option<f64>,
    last_focus: Option<bool>,
    source: Option<String>,
    pending: Option<Instant>,
}

#[derive(Serialize)]
pub struct Summary {
    mode: &'static str,
    effect: &'static str,
    shadow: bool,
    radius: f64,
    shortcut_ok: bool,
    presses: u32,
    last_show_ms: Option<f64>,
    last_paint_ms: Option<f64>,
    p50_show_ms: Option<f64>,
    p90_show_ms: Option<f64>,
    p50_paint_ms: Option<f64>,
    p90_paint_ms: Option<f64>,
    pending: bool,
    last_focus: Option<bool>,
    source: Option<String>,
}

impl Stats {
    pub fn new(cfg: Config) -> Self {
        Stats {
            cfg,
            shortcut_ok: false,
            presses: 0,
            show_ms: Vec::new(),
            paint_ms: Vec::new(),
            last_show: None,
            last_paint: None,
            last_focus: None,
            source: None,
            pending: None,
        }
    }

    pub fn begin_press(&mut self, source: String) {
        self.presses += 1;
        self.source = Some(source);
        self.pending = Some(Instant::now());
    }

    pub fn source(&self) -> Option<&str> {
        self.source.as_deref()
    }

    /// Milliseconds from the press to `show()` returning.
    pub fn record_show(&mut self) -> f64 {
        let ms = self.pending.map(|p| p.elapsed().as_secs_f64() * 1000.0).unwrap_or(0.0);
        self.show_ms.push(ms);
        self.last_show = Some(round1(ms));
        ms
    }

    /// Milliseconds from the press to the first painted frame. `None` when no press was waiting.
    pub fn record_paint(&mut self, focused: bool) -> Option<f64> {
        let pending = self.pending.take()?;
        let ms = pending.elapsed().as_secs_f64() * 1000.0;
        self.paint_ms.push(ms);
        self.last_paint = Some(round1(ms));
        self.last_focus = Some(focused);
        Some(ms)
    }

    pub fn summary(&self) -> Summary {
        Summary {
            mode: self.cfg.mode_name(),
            effect: self.cfg.effect_name(),
            shadow: self.cfg.shadow,
            radius: if self.cfg.shadow { self.cfg.radius } else { 0.0 },
            shortcut_ok: self.shortcut_ok,
            presses: self.presses,
            last_show_ms: self.last_show,
            last_paint_ms: self.last_paint,
            p50_show_ms: percentile(&self.show_ms, 0.5),
            p90_show_ms: percentile(&self.show_ms, 0.9),
            p50_paint_ms: percentile(&self.paint_ms, 0.5),
            p90_paint_ms: percentile(&self.paint_ms, 0.9),
            pending: self.pending.is_some(),
            last_focus: self.last_focus,
            source: self.source.clone(),
        }
    }
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

fn percentile(values: &[f64], p: f64) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let idx = ((sorted.len() - 1) as f64 * p).round() as usize;
    Some(round1(sorted[idx]))
}
