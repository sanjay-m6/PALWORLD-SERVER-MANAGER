//! Window geometry, monitor clamping, and splash-to-main window transition policy.

use iced::{window, Point, Size};

pub const SPLASH_WIDTH: f32 = 600.0;
pub const SPLASH_HEIGHT: f32 = 340.0;
pub const SPLASH_COMPACT_WIDTH: f32 = 520.0;
pub const SPLASH_COMPACT_HEIGHT: f32 = 300.0;
pub const SPLASH_ERROR_MIN_HEIGHT: f32 = 396.0;
pub const SPLASH_ERROR_EXPANDED_HEIGHT: f32 = 532.0;

pub const MAIN_DEFAULT_WIDTH: f32 = 1400.0;
pub const MAIN_DEFAULT_HEIGHT: f32 = 900.0;
pub const MAIN_MIN_WIDTH: f32 = 1024.0;
pub const MAIN_MIN_HEIGHT: f32 = 640.0;

/// Computes splash window logical dimensions adapted for compact viewports or large text.
pub fn splash_window_size(
    monitor_size: Option<Size>,
    text_scale: f32,
    compact_requested: bool,
) -> Size {
    let scale = text_scale.clamp(0.85, 1.35);
    let mut base_w = if compact_requested {
        SPLASH_COMPACT_WIDTH
    } else {
        SPLASH_WIDTH
    };
    let mut base_h = if compact_requested {
        SPLASH_COMPACT_HEIGHT
    } else {
        SPLASH_HEIGHT
    };

    if scale > 1.12 {
        base_h = (base_h + (scale - 1.0) * 140.0).min(430.0);
        if !compact_requested {
            base_w = (base_w + (scale - 1.0) * 80.0).min(680.0);
        }
    }

    if let Some(mon) = monitor_size {
        let max_w = (mon.width - 48.0).max(400.0);
        let max_h = (mon.height - 64.0).max(260.0);
        base_w = base_w.min(max_w);
        base_h = base_h.min(max_h);
    }

    Size::new(base_w.round(), base_h.round())
}

/// Computes recovery-panel dimensions so error explanations and technical details fit comfortably.
pub fn recovery_window_size(details_expanded: bool, text_scale: f32) -> Size {
    let extra_h = ((text_scale.clamp(0.85, 1.35) - 1.0).max(0.0) * 90.0).round();
    let h = if details_expanded {
        SPLASH_ERROR_EXPANDED_HEIGHT + extra_h
    } else {
        SPLASH_ERROR_MIN_HEIGHT + extra_h
    };
    Size::new(SPLASH_WIDTH, h)
}

/// Computes the target main-window size safely clamped to the active monitor work area.
#[cfg_attr(not(test), allow(dead_code))]
pub fn main_window_size(monitor_size: Option<Size>) -> Size {
    match monitor_size {
        Some(mon) => {
            let max_w = (mon.width - 32.0).max(MAIN_MIN_WIDTH.min(mon.width));
            let max_h = (mon.height - 64.0).max(MAIN_MIN_HEIGHT.min(mon.height));
            Size::new(
                MAIN_DEFAULT_WIDTH.min(max_w).round(),
                MAIN_DEFAULT_HEIGHT.min(max_h).round(),
            )
        }
        None => Size::new(MAIN_DEFAULT_WIDTH, MAIN_DEFAULT_HEIGHT),
    }
}

/// Computes a centered top-left window position for `target_size` on `monitor_size`.
#[cfg_attr(not(test), allow(dead_code))]
pub fn centered_position(monitor_size: Size, target_size: Size) -> Point {
    let x = ((monitor_size.width - target_size.width) * 0.5).max(0.0);
    let y = ((monitor_size.height - target_size.height) * 0.5).max(0.0);
    Point::new(x.round(), y.round())
}

/// Builds initial borderless, centered, non-resizable splash window settings.
///
/// Uses an opaque native window backing by default on Linux/non-composited environments
/// to prevent black corner artifacts; on Windows 11 DWM rounded corners are requested cleanly
/// without unsafe hacks.
pub fn splash_window_settings(
    icon: Option<window::Icon>,
    size: Size,
    transparent: bool,
) -> window::Settings {
    #[cfg(target_os = "windows")]
    let platform_specific = window::settings::PlatformSpecific {
        drag_and_drop: true,
        skip_taskbar: false,
        undecorated_shadow: false,
        corner_preference: window::settings::platform::CornerPreference::Round,
    };
    #[cfg(target_os = "linux")]
    let platform_specific = window::settings::PlatformSpecific {
        application_id: psm_platform::APP_IDENTIFIER.to_string(),
        override_redirect: false,
    };
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    let platform_specific = window::settings::PlatformSpecific::default();

    window::Settings {
        size,
        min_size: Some(size),
        max_size: Some(size),
        position: window::Position::Centered,
        visible: true,
        resizable: false,
        closeable: true,
        minimizable: false,
        decorations: false,
        transparent,
        level: window::Level::Normal,
        icon,
        platform_specific,
        exit_on_close_request: false,
        ..window::Settings::default()
    }
}

/// Builds native decorated main-window settings (used by `--ui-gallery` and handoff specs).
#[cfg_attr(not(feature = "ui-gallery"), allow(dead_code))]
pub fn main_window_settings(icon: Option<window::Icon>) -> window::Settings {
    window::Settings {
        size: Size::new(MAIN_DEFAULT_WIDTH, MAIN_DEFAULT_HEIGHT),
        min_size: Some(Size::new(MAIN_MIN_WIDTH, MAIN_MIN_HEIGHT)),
        position: window::Position::Centered,
        decorations: true,
        resizable: true,
        exit_on_close_request: false,
        icon,
        ..window::Settings::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splash_and_main_sizes_respect_monitor_and_text_scale() {
        assert_eq!(
            splash_window_size(None, 1.0, false),
            Size::new(SPLASH_WIDTH, SPLASH_HEIGHT)
        );
        assert_eq!(
            splash_window_size(None, 1.0, true),
            Size::new(SPLASH_COMPACT_WIDTH, SPLASH_COMPACT_HEIGHT)
        );
        let scaled = splash_window_size(None, 1.35, false);
        assert!(scaled.height > SPLASH_HEIGHT);

        let small_mon = Some(Size::new(1280.0, 720.0));
        let main = main_window_size(small_mon);
        assert!(main.width <= 1280.0 && main.height <= 720.0);
        assert!(main.width >= MAIN_MIN_WIDTH && main.height >= MAIN_MIN_HEIGHT);

        let pos = centered_position(Size::new(1920.0, 1080.0), Size::new(1400.0, 900.0));
        assert_eq!(pos, Point::new(260.0, 90.0));
    }

    #[test]
    fn splash_settings_are_borderless_fixed_and_not_always_on_top() {
        let s = splash_window_settings(None, Size::new(600.0, 340.0), false);
        assert!(!s.decorations);
        assert!(!s.resizable);
        assert!(!s.minimizable);
        assert_eq!(s.level, window::Level::Normal);
        assert!(!s.exit_on_close_request);
    }
}
