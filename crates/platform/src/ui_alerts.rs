//! Native fatal error alert fallback for GUI startup failures (no console window in release).

/// Displays a critical error message box on Windows, or prints to stderr elsewhere.
pub fn show_fatal_error(title: &str, body: &str) {
    eprintln!("[FATAL] {}: {}", title, body);

    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};

        let title_w: Vec<u16> = OsStr::new(title)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let body_w: Vec<u16> = OsStr::new(body)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();

        // SAFETY: Both pointers reference valid null-terminated UTF-16 slices that outlive
        // the synchronous MessageBoxW call, and hwnd is null (no owner window).
        unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                body_w.as_ptr(),
                title_w.as_ptr(),
                MB_OK | MB_ICONERROR,
            );
        }
    }
}
