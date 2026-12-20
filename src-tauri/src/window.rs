use crate::config::Window as WindowConfig;
use crate::platform;
use tauri::{AppHandle, PhysicalPosition, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

/// Created hidden from async Rust, never from a synchronous command (deadlock risk on Windows).
pub fn create(app: &AppHandle, config: &WindowConfig) -> tauri::Result<WebviewWindow> {
    let window = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
        .title("dot.")
        .inner_size(config.width, config.height)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .visible(false)
        .focused(false)
        .build()?;

    // Cold and hybrid recreate the window, so the handler belongs to every creation.
    {
        use tauri::{Manager, WindowEvent};

        let hidden = window.clone();
        window.on_window_event(move |event| match event {
            // PRD §6.4: closing the window never exits the app, so Alt+F4 hides instead.
            // `destroy` skips this event, so cold mode still destroys its window.
            WindowEvent::CloseRequested { api, .. } => {
                api.prevent_close();
                crate::dismiss(hidden.app_handle());
            }
            // Off in dev builds, so opening devtools does not dismiss the window.
            #[cfg(not(debug_assertions))]
            WindowEvent::Focused(false) if hidden.is_visible().unwrap_or(false) => {
                crate::dismiss(hidden.app_handle());
            }
            _ => {}
        });
    }

    Ok(window)
}

/// Called on every show: the monitor under the mouse can change while the window is warm.
pub fn place(window: &WebviewWindow, config: &WindowConfig) -> tauri::Result<()> {
    let (cursor_x, cursor_y) = platform::cursor_pos();
    let Some(monitor) = window
        .monitor_from_point(cursor_x, cursor_y)?
        .or_else(|| window.current_monitor().ok().flatten())
    else {
        log::warn!("no monitor found; leaving the window where it is");
        return Ok(());
    };

    let area = monitor.work_area();
    let size = window.inner_size()?;
    let (width, height) = (size.width as i32, size.height as i32);

    // Clamp to the work area so a small screen or a far-down anchor cannot push the window off it.
    let max_x = area.position.x + (area.size.width as i32 - width).max(0);
    let max_y = area.position.y + (area.size.height as i32 - height).max(0);
    let x = (area.position.x + (area.size.width as i32 - width) / 2).clamp(area.position.x, max_x);
    let y = (area.position.y + (area.size.height as f64 * config.vertical_anchor) as i32
        - height / 2)
        .clamp(area.position.y, max_y);

    window.set_position(PhysicalPosition::new(x, y))?;
    log::info!(
        "placed at {x},{y} on {} ({}x{})",
        monitor.name().map(String::as_str).unwrap_or("?"),
        area.size.width,
        area.size.height
    );
    Ok(())
}
