//! Desktop capability detection and isolated OS work-area queries.

use crate::window_state::{DecorationPolicy, ScreenBounds};

/// Honest capability report exposed to diagnostics, About, and shell fallback logic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlatformCapabilities {
    pub os_name: &'static str,
    pub decoration_policy: DecorationPolicy,
    pub frameless_supported: bool,
    pub edge_resize_supported: bool,
    pub system_menu_supported: bool,
    pub tray_host_expected: bool,
    pub windows_snap_layouts_verified: bool,
    pub fallback_reason: Option<String>,
}

impl PlatformCapabilities {
    /// Detects capabilities for the current host environment without mutating OS state.
    pub fn detect() -> Self {
        #[cfg(target_os = "windows")]
        {
            Self {
                os_name: "Windows",
                decoration_policy: DecorationPolicy::CustomFrameless,
                frameless_supported: true,
                edge_resize_supported: true,
                system_menu_supported: true,
                tray_host_expected: true,
                // Honest: Win32 WM_NCHITTEST HTMAXBUTTON snap-layout hover is not hooked by Iced 0.14.
                windows_snap_layouts_verified: false,
                fallback_reason: None,
            }
        }
        #[cfg(target_os = "linux")]
        {
            let has_x11 = std::env::var_os("DISPLAY").is_some();
            let has_wayland = std::env::var_os("WAYLAND_DISPLAY").is_some();
            if has_x11 && !has_wayland {
                Self {
                    os_name: "Linux (X11)",
                    decoration_policy: DecorationPolicy::CustomFrameless,
                    frameless_supported: true,
                    edge_resize_supported: true,
                    system_menu_supported: false,
                    tray_host_expected: true,
                    windows_snap_layouts_verified: false,
                    fallback_reason: None,
                }
            } else {
                // On Wayland / unrecognized compositors, keep native decorations to guarantee resizing & moves.
                Self {
                    os_name: if has_wayland {
                        "Linux (Wayland)"
                    } else {
                        "Linux"
                    },
                    decoration_policy: DecorationPolicy::NativeDecorations,
                    frameless_supported: false,
                    edge_resize_supported: false,
                    system_menu_supported: false,
                    tray_host_expected: has_wayland,
                    windows_snap_layouts_verified: false,
                    fallback_reason: Some(
                        "Native decorations retained on this display environment to preserve reliable window management."
                            .to_string(),
                    ),
                }
            }
        }
        #[cfg(not(any(target_os = "windows", target_os = "linux")))]
        {
            Self {
                os_name: std::env::consts::OS,
                decoration_policy: DecorationPolicy::NativeDecorations,
                frameless_supported: false,
                edge_resize_supported: false,
                system_menu_supported: false,
                tray_host_expected: false,
                windows_snap_layouts_verified: false,
                fallback_reason: Some(
                    "Native decorations retained on this operating system.".to_string(),
                ),
            }
        }
    }

    /// Returns a capability descriptor representing forced native-decoration fallback (for preview/tests).
    pub fn native_fallback(reason: impl Into<String>) -> Self {
        Self {
            os_name: std::env::consts::OS,
            decoration_policy: DecorationPolicy::NativeDecorations,
            frameless_supported: false,
            edge_resize_supported: false,
            system_menu_supported: false,
            tray_host_expected: false,
            windows_snap_layouts_verified: false,
            fallback_reason: Some(reason.into()),
        }
    }
}

/// Queries the primary monitor work area (excluding taskbar) in logical pixels scaled by `scale_factor`.
/// Returns `None` when unavailable or unsupported.
pub fn primary_work_area(scale_factor: f32) -> Option<ScreenBounds> {
    let scale = if scale_factor.is_finite() && scale_factor > 0.25 {
        scale_factor
    } else {
        1.0
    };
    #[cfg(target_os = "windows")]
    {
        use windows_sys::Win32::Foundation::RECT;
        use windows_sys::Win32::UI::WindowsAndMessaging::{SystemParametersInfoW, SPI_GETWORKAREA};

        let mut rect = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        // SAFETY: `rect` is a properly aligned stack-allocated RECT passed as the output buffer
        // required by `SPI_GETWORKAREA`.
        let ok = unsafe {
            SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut rect as *mut RECT).cast(), 0)
        };
        if ok != 0 {
            let bounds = ScreenBounds::new(
                rect.left as f32 / scale,
                rect.top as f32 / scale,
                (rect.right - rect.left) as f32 / scale,
                (rect.bottom - rect.top) as f32 / scale,
            );
            return bounds.is_valid().then_some(bounds);
        }
        None
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = scale;
        None
    }
}

/// Queries the combined virtual desktop bounding rectangle in logical pixels scaled by `scale_factor`.
/// Returns `None` when unavailable or unsupported.
pub fn virtual_screen_bounds(scale_factor: f32) -> Option<ScreenBounds> {
    let scale = if scale_factor.is_finite() && scale_factor > 0.25 {
        scale_factor
    } else {
        1.0
    };
    #[cfg(target_os = "windows")]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetSystemMetrics, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN,
            SM_YVIRTUALSCREEN,
        };

        // SAFETY: `GetSystemMetrics` takes integer metric IDs and has no pointer preconditions.
        let (x, y, w, h) = unsafe {
            (
                GetSystemMetrics(SM_XVIRTUALSCREEN),
                GetSystemMetrics(SM_YVIRTUALSCREEN),
                GetSystemMetrics(SM_CXVIRTUALSCREEN),
                GetSystemMetrics(SM_CYVIRTUALSCREEN),
            )
        };
        let bounds = ScreenBounds::new(
            x as f32 / scale,
            y as f32 / scale,
            w as f32 / scale,
            h as f32 / scale,
        );
        bounds.is_valid().then_some(bounds)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = scale;
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_returns_consistent_policy() {
        let caps = PlatformCapabilities::detect();
        if caps.frameless_supported {
            assert_eq!(caps.decoration_policy, DecorationPolicy::CustomFrameless);
        } else {
            assert_eq!(caps.decoration_policy, DecorationPolicy::NativeDecorations);
        }
        assert!(!caps.windows_snap_layouts_verified);
    }

    #[test]
    fn native_fallback_sets_reason_and_native_decorations() {
        let caps = PlatformCapabilities::native_fallback("Compositor unsupported");
        assert_eq!(caps.decoration_policy, DecorationPolicy::NativeDecorations);
        assert!(!caps.frameless_supported);
        assert!(caps.fallback_reason.is_some());
    }
}
