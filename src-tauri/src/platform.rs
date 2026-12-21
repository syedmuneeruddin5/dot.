//! Windows-specific glue. Everything else stays portable.

/// A release build is windowed, so borrow the launching terminal's console before logging starts.
#[cfg(windows)]
pub fn attach_console() -> bool {
    use windows::Win32::Foundation::INVALID_HANDLE_VALUE;
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, FILE_GENERIC_READ, FILE_GENERIC_WRITE, FILE_SHARE_READ, FILE_SHARE_WRITE,
        OPEN_EXISTING,
    };
    use windows::Win32::System::Console::{
        ATTACH_PARENT_PROCESS, AttachConsole, STD_ERROR_HANDLE, STD_OUTPUT_HANDLE, SetStdHandle,
    };
    use windows::core::w;

    unsafe {
        if AttachConsole(ATTACH_PARENT_PROCESS).is_err() {
            return false;
        }
        if let Ok(handle) = CreateFileW(
            w!("CONOUT$"),
            FILE_GENERIC_READ.0 | FILE_GENERIC_WRITE.0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            Default::default(),
            None,
        ) && handle != INVALID_HANDLE_VALUE
        {
            let _ = SetStdHandle(STD_OUTPUT_HANDLE, handle);
            let _ = SetStdHandle(STD_ERROR_HANDLE, handle);
            return true;
        }
        false
    }
}

#[cfg(not(windows))]
pub fn attach_console() -> bool {
    false
}

/// Where the mouse is, so the window opens on the monitor the owner is looking at.
#[cfg(windows)]
pub fn cursor_pos() -> (f64, f64) {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

    let mut point = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut point);
    }
    (point.x as f64, point.y as f64)
}

#[cfg(not(windows))]
pub fn cursor_pos() -> (f64, f64) {
    (0.0, 0.0)
}

/// Applies the acrylic backdrop. An error means the OS does not support it, so the
/// frontend can fall back to a solid card (PRD §6.3).
#[cfg(windows)]
pub fn apply_acrylic(window: &tauri::WebviewWindow) -> Result<(), String> {
    window_vibrancy::apply_acrylic(window, None).map_err(|err| err.to_string())
}

#[cfg(not(windows))]
pub fn apply_acrylic(_window: &tauri::WebviewWindow) -> Result<(), String> {
    Err("unsupported platform".into())
}

/// Best effort: WebView2's memory usage target. It is posted to the main thread and returns
/// before it runs, so callers must not assume the level has changed yet (PRD §6.4).
#[cfg(windows)]
pub fn set_memory_level(window: &tauri::WebviewWindow, low: bool) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL, ICoreWebView2_19,
    };
    use windows::core::Interface;

    let _ = window.with_webview(move |platform| unsafe {
        let core = match platform.controller().CoreWebView2() {
            Ok(core) => core,
            Err(err) => {
                log::warn!("memory target: CoreWebView2 unavailable: {err}");
                return;
            }
        };
        let core = match core.cast::<ICoreWebView2_19>() {
            Ok(core) => core,
            Err(err) => {
                log::warn!("memory target: ICoreWebView2_19 unavailable: {err}");
                return;
            }
        };
        let level = COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL(if low { 1 } else { 0 });
        if let Err(err) = core.SetMemoryUsageTargetLevel(level) {
            log::warn!("memory target: {err}");
        }
    });
}

#[cfg(not(windows))]
pub fn set_memory_level(_window: &tauri::WebviewWindow, _low: bool) {}
