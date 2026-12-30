//! Backwards-compatible Phase 1 token facade re-exporting updated Phase 2 values.

pub use crate::borders as border;
pub use crate::opacity;
pub use crate::palette::dark as color_dark;
pub use crate::radius;
pub use crate::spacing;
pub use crate::typography;

pub mod color {
    use crate::palette::dark;
    pub const BG_PRIMARY: u32 = dark::BG_PRIMARY;
    pub const BG_SECONDARY: u32 = dark::BG_SECONDARY;
    pub const SURFACE: u32 = dark::SURFACE;
    pub const SURFACE_ELEVATED: u32 = dark::SURFACE_ELEVATED;
    pub const SURFACE_SELECTED: u32 = dark::SURFACE_SELECTED;
    pub const BORDER_SUBTLE: u32 = dark::BORDER_SUBTLE;
    pub const ACCENT_PRIMARY: u32 = dark::ACCENT_PRIMARY;
    pub const ACCENT_SECONDARY: u32 = dark::ACCENT_SECONDARY;
    pub const SUCCESS: u32 = dark::SUCCESS;
    pub const WARNING: u32 = dark::WARNING;
    pub const DANGER: u32 = dark::DANGER;
    pub const TEXT_PRIMARY: u32 = dark::TEXT_PRIMARY;
    pub const TEXT_SECONDARY: u32 = dark::TEXT_SECONDARY;
    pub const TEXT_MUTED: u32 = dark::TEXT_MUTED;
}

pub mod animation_ms {
    use crate::motion::MotionDurations;
    pub const BUTTON_HOVER: u64 = MotionDurations::BUTTON_HOVER_MS;
    pub const BUTTON_PRESS: u64 = MotionDurations::BUTTON_PRESS_MS;
    pub const CHECKBOX: u64 = MotionDurations::CHECKBOX_MS;
    pub const TOGGLE: u64 = MotionDurations::TOGGLE_MS;
    pub const DROPDOWN: u64 = MotionDurations::DROPDOWN_MS;
    pub const TOOLTIP: u64 = MotionDurations::TOOLTIP_MS;
    pub const TAB_INDICATOR: u64 = MotionDurations::TAB_INDICATOR_MS;
    pub const SIDEBAR_EXPAND: u64 = MotionDurations::SIDEBAR_EXPAND_MS;
    pub const MODAL_OPEN: u64 = MotionDurations::MODAL_MS;
    pub const NOTIFICATION: u64 = MotionDurations::TOAST_MS;
    pub const PAGE_TRANSITION: u64 = MotionDurations::PAGE_TRANSITION_MS;
    pub const SPLASH_TRANSITION: u64 = MotionDurations::SPLASH_TRANSITION_MS;
    pub const CHART_TRANSITION: u64 = MotionDurations::CHART_TRANSITION_MS;
}
