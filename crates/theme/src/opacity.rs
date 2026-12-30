//! Opacity tokens tuned for readable frosted glass layers and subtle highlights.

pub const SIDEBAR_GLASS: f32 = 0.84;
pub const TOOLBAR_GLASS: f32 = 0.88;
pub const CONTENT_SURFACE: f32 = 0.90;
pub const ELEVATED_CARD: f32 = 0.93;
pub const FLOATING_SURFACE: f32 = 0.94;
pub const MODAL_GLASS: f32 = 0.96;
pub const DROPDOWN_GLASS: f32 = 0.96;

pub const LIGHT_GLASS_SURFACE: f32 = 0.88;
pub const LIGHT_FLOATING_SURFACE: f32 = 0.95;

pub const BORDER_SUBTLE: f32 = 0.14;
pub const HIGHLIGHT_EDGE: f32 = 0.10;
pub const BADGE_FILL: f32 = 0.16;
pub const HOVER_TINT: f32 = 0.08;
pub const PRESSED_TINT: f32 = 0.14;
pub const OVERLAY_SCRIM_DARK: f32 = 0.62;
pub const OVERLAY_SCRIM_LIGHT: f32 = 0.36;
pub const DISABLED_CONTENT: f32 = 0.50;
pub const OPAQUE: f32 = 1.0;

// Backwards-compatible Phase 1 aliases.
pub const GLASS_SURFACE: f32 = CONTENT_SURFACE;
pub const GLASS_SURFACE_ELEVATED: f32 = ELEVATED_CARD;
pub const GLASS_BORDER: f32 = BORDER_SUBTLE;
