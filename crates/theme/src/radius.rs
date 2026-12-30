//! Corner radius tokens (logical pixels). Use pills only for badges, toggles, and segmented controls.

pub const EXTRA_SMALL: f32 = 4.0;
pub const SMALL: f32 = 6.0;
pub const MEDIUM: f32 = 9.0;
pub const LARGE: f32 = 12.0;
pub const EXTRA_LARGE: f32 = 16.0;
pub const DIALOG: f32 = 18.0;
pub const PILL: f32 = 999.0;

// Backwards-compatible Phase 1 aliases.
pub const WINDOW: f32 = EXTRA_LARGE;
pub const PANEL: f32 = LARGE;
pub const BUTTON: f32 = MEDIUM;
