use crate::config::Window as WindowConfig;
use crate::platform;
use tauri::window::{Effect, EffectsBuilder};
use tauri::{
    AppHandle, Manager, PhysicalPosition, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
};

/// Created hidden from async Rust, never from a synchronous command (deadlock risk on Windows).
pub fn create(app: &AppHandle, config: &WindowConfig) -> tauri::Result<WebviewWindow> {
    let window = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
        .title("dot.")
        .inner_size(config.width, config.height)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .decorations(false)
        .transparent(true)
        .shadow(config.shadow)
        // Set at creation so the first page load sees acrylic already; Tauri swallows the
        // error here, so the direct call below checks support for the fallback.
        .effects(EffectsBuilder::new().effect(Effect::Acrylic).build())
        .always_on_top(true)
        .skip_taskbar(true)
        .visible(false)
        .focused(false)
        .build()?;

    // Cold and hybrid recreate the window, so the acrylic flag is refreshed on every
    // creation. The frontend reads it and falls back to a solid card on false.
    let acrylic = match platform::apply_acrylic(&window) {
        Ok(()) => true,
        Err(err) => {
            log::warn!("acrylic unavailable ({err}); using the solid card");
            false
        }
    };
    app.state::<crate::Runtime>()
        .acrylic
        .store(acrylic, std::sync::atomic::Ordering::SeqCst);

    // Cold and hybrid recreate the window, so the handler belongs to every creation.
    {
        use tauri::{Manager, WindowEvent};

        let event_window = window.clone();
        window.on_window_event(move |event| match event {
            // Alt+F4 quits like Ctrl+Q. `destroy` skips this event, so cold mode still
            // destroys its window on hide.
            WindowEvent::CloseRequested { api, .. } => {
                api.prevent_close();
                crate::quit_app(event_window.app_handle());
            }
            // Off in dev builds, so opening devtools does not dismiss the window.
            #[cfg(not(debug_assertions))]
            WindowEvent::Focused(false) if event_window.is_visible().unwrap_or(false) => {
                crate::dismiss(event_window.app_handle());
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
