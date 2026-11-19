use crate::stats::{Config, Effect};
use tauri::window::EffectsBuilder;
use tauri::{AppHandle, PhysicalPosition, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

pub const WIDTH: f64 = 560.0;
pub const HEIGHT: f64 = 420.0;
/// Top edge as a fraction of the monitor work area.
pub const ANCHOR: f64 = 0.42;

pub fn create(app: &AppHandle, cfg: Config) -> tauri::Result<WebviewWindow> {
    let mut builder = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
        .title("dot.")
        .inner_size(WIDTH, HEIGHT)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .skip_taskbar(true)
        .shadow(cfg.shadow)
        .visible(false)
        .focused(false);

    if cfg.effect == Effect::Acrylic {
        builder = builder.effects(EffectsBuilder::new().effect(tauri::window::Effect::Acrylic).build());
    }

    let win = builder.build()?;
    place(&win)?;
    Ok(win)
}

fn place(win: &WebviewWindow) -> tauri::Result<()> {
    let (cursor_x, cursor_y) = crate::platform::cursor_pos();
    let monitor = win
        .monitor_from_point(cursor_x, cursor_y)?
        .or_else(|| win.current_monitor().ok().flatten());

    if let Some(monitor) = monitor {
        let scale = monitor.scale_factor();
        let width = (WIDTH * scale).round() as i32;
        let area = monitor.work_area();
        let x = area.position.x + (area.size.width as i32 - width) / 2;
        let y = area.position.y + (area.size.height as f64 * ANCHOR) as i32;
        win.set_position(PhysicalPosition::new(x, y))?;
        log::info!(
            "placed on monitor {:?} scale={scale} at {x},{y} size={WIDTH}x{HEIGHT}",
            monitor.name()
        );
    }
    Ok(())
}
