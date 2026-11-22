use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager};

/// Built once at startup; the icon lives as long as the managed handle does.
/// A failed shortcut registration is surfaced in the tooltip and the menu (PRD §6.5).
pub fn build(app: &AppHandle, shortcut: &str, problem: Option<&str>) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Open", true, None::<&str>)?;
    // Settings is disabled until a later phase (PRD §6.10).
    let settings = MenuItem::with_id(app, "settings", "Settings", false, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = match problem {
        Some(problem) => {
            let warning = MenuItem::with_id(app, "shortcut", problem, false, None::<&str>)?;
            Menu::with_items(app, &[&warning, &open, &settings, &quit])?
        }
        None => Menu::with_items(app, &[&open, &settings, &quit])?,
    };

    let mut builder = TrayIconBuilder::new()
        .tooltip(match problem {
            Some(problem) => format!("dot. — {problem}"),
            None => format!("dot. — {shortcut}"),
        })
        .menu(&menu)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => crate::show(app),
            "quit" => crate::quit_app(app),
            _ => {}
        });

    match app.default_window_icon() {
        Some(icon) => builder = builder.icon(icon.clone()),
        None => log::warn!("tray: no default window icon; the icon may be invisible"),
    }

    app.manage(builder.build(app)?);
    Ok(())
}
