//! Windows-specific glue. Everything here is throwaway spike code.

#[cfg(windows)]
pub fn attach_console() -> bool {
    use windows::core::w;
    use windows::Win32::Foundation::INVALID_HANDLE_VALUE;
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, FILE_GENERIC_READ, FILE_GENERIC_WRITE, FILE_SHARE_READ, FILE_SHARE_WRITE,
        OPEN_EXISTING,
    };
    use windows::Win32::System::Console::{
        AttachConsole, SetStdHandle, ATTACH_PARENT_PROCESS, STD_ERROR_HANDLE, STD_OUTPUT_HANDLE,
    };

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
        ) {
            if handle != INVALID_HANDLE_VALUE {
                let _ = SetStdHandle(STD_OUTPUT_HANDLE, handle);
                let _ = SetStdHandle(STD_ERROR_HANDLE, handle);
                return true;
            }
        }
        false
    }
}

#[cfg(not(windows))]
pub fn attach_console() -> bool {
    false
}

#[cfg(windows)]
pub fn foreground_title() -> String {
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowTextW};

    unsafe {
        let hwnd = GetForegroundWindow();
        let mut buf = [0u16; 256];
        let len = GetWindowTextW(hwnd, &mut buf);
        if len <= 0 {
            return String::new();
        }
        String::from_utf16_lossy(&buf[..len as usize])
    }
}

#[cfg(not(windows))]
pub fn foreground_title() -> String {
    String::new()
}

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

/// Best effort: WebView2 memory usage target level. Needs WebView2 >= 1.0.1823.32.
#[cfg(windows)]
pub fn set_memory_level(win: &tauri::WebviewWindow, low: bool) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL, ICoreWebView2_19,
    };
    use windows::core::Interface;

    let _ = win.with_webview(move |platform| unsafe {
        let core = match platform.controller().CoreWebView2() {
            Ok(core) => core,
            Err(e) => {
                log::warn!("CoreWebView2 unavailable: {e}");
                return;
            }
        };
        let core19 = match core.cast::<ICoreWebView2_19>() {
            Ok(core19) => core19,
            Err(e) => {
                log::warn!("ICoreWebView2_19 unavailable: {e}");
                return;
            }
        };
        let level = COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL(if low { 1 } else { 0 });
        match core19.SetMemoryUsageTargetLevel(level) {
            Ok(()) => log::info!("memory target level = {}", if low { "low" } else { "normal" }),
            Err(e) => log::warn!("memory target level failed: {e}"),
        }
    });
}

#[cfg(not(windows))]
pub fn set_memory_level(_win: &tauri::WebviewWindow, _low: bool) {}
