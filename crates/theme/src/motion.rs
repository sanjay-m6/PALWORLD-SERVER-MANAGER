//! Standard motion durations and reduced-motion preferences.

use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MotionPreference {
    #[default]
    Full,
    Reduced,
}

#[derive(Debug, Clone, Copy)]
pub struct MotionDurations;

impl MotionDurations {
    pub const BUTTON_HOVER_MS: u64 = 120;
    pub const BUTTON_PRESS_MS: u64 = 80;
    pub const TITLE_BAR_HOVER_MS: u64 = 100;
    pub const NAV_HOVER_MS: u64 = 120;
    pub const NAV_INDICATOR_MS: u64 = 180;
    pub const TOOLBAR_TRANSITION_MS: u64 = 160;
    pub const CHECKBOX_MS: u64 = 140;
    pub const TOGGLE_MS: u64 = 180;
    pub const DROPDOWN_MS: u64 = 160;
    pub const TOOLTIP_MS: u64 = 120;
    pub const TAB_INDICATOR_MS: u64 = 200;
    pub const SIDEBAR_COLLAPSE_MS: u64 = 220;
    pub const SIDEBAR_EXPAND_MS: u64 = 240;
    pub const PALETTE_OPEN_MS: u64 = 180;
    pub const PALETTE_CLOSE_MS: u64 = 140;
    pub const DRAWER_OPEN_MS: u64 = 240;
    pub const DRAWER_CLOSE_MS: u64 = 180;
    pub const MODAL_MS: u64 = 220;
    pub const TOAST_ENTER_MS: u64 = 240;
    pub const TOAST_MS: u64 = 260;
    pub const ROUTE_TRANSITION_MS: u64 = 200;
    pub const PAGE_TRANSITION_MS: u64 = 220;
    pub const STATUS_UPDATE_MS: u64 = 120;
    pub const PROGRESS_MS: u64 = 300;
    pub const SPLASH_TRANSITION_MS: u64 = 300;
    pub const SPLASH_WINDOW_APPEAR_MS: u64 = 160;
    pub const SPLASH_LOGO_APPEAR_MS: u64 = 240;
    pub const SPLASH_TITLE_REVEAL_MS: u64 = 200;
    pub const SPLASH_SUBTITLE_APPEAR_MS: u64 = 180;
    pub const SPLASH_STATUS_TRANSITION_MS: u64 = 120;
    pub const SPLASH_PROGRESS_INTERP_MS: u64 = 180;
    pub const SPLASH_EXIT_MS: u64 = 160;
    pub const MAIN_WINDOW_APPEAR_MS: u64 = 200;
    pub const CHART_TRANSITION_MS: u64 = 350;

    /// Applies reduced-motion collapse and gallery animation-speed multiplier.
    pub fn resolve(base_ms: u64, pref: MotionPreference, speed_multiplier: f32) -> Duration {
        match pref {
            MotionPreference::Reduced => Duration::ZERO,
            MotionPreference::Full => {
                let speed = speed_multiplier.clamp(0.25, 4.0);
                Duration::from_millis((base_ms as f32 / speed).round() as u64)
            }
        }
    }
}
