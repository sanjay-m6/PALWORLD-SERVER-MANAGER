//! Design tokens defining the Liquid Glass + Windows Fluent dark identity.

/// Color hex constants matching `docs/UI_GUIDELINES.md`.
pub mod color {
    pub const BG_PRIMARY: u32 = 0x0B_10_19;
    pub const BG_SECONDARY: u32 = 0x11_19_25;
    pub const SURFACE: u32 = 0x18_23_31;
    pub const SURFACE_ELEVATED: u32 = 0x1F_2D_3F;
    pub const BORDER_SUBTLE: u32 = 0x2B_3A_4F;
    pub const ACCENT_PRIMARY: u32 = 0x38_D5_F5;
    pub const ACCENT_SECONDARY: u32 = 0x81_8C_F8;
    pub const SUCCESS: u32 = 0x34_D3_99;
    pub const WARNING: u32 = 0xFB_BF_24;
    pub const DANGER: u32 = 0xF8_71_71;
    pub const TEXT_PRIMARY: u32 = 0xF4_F7_FB;
    pub const TEXT_SECONDARY: u32 = 0xA0_AE_C0;
}

/// Opacity constants keeping translucent surfaces readable with clear contrast.
pub mod opacity {
    pub const GLASS_SURFACE: f32 = 0.86;
    pub const GLASS_SURFACE_ELEVATED: f32 = 0.92;
    pub const GLASS_BORDER: f32 = 0.35;
    pub const BADGE_FILL: f32 = 0.16;
    pub const OPAQUE: f32 = 1.0;
}

/// Spacing scale based on a 4px / 8px grid.
pub mod spacing {
    pub const XS: f32 = 4.0;
    pub const SM: f32 = 8.0;
    pub const MD: f32 = 12.0;
    pub const LG: f32 = 16.0;
    pub const XL: f32 = 20.0;
    pub const XXL: f32 = 24.0;
    pub const XXXL: f32 = 32.0;
}

/// Corner radii tokens (logical pixels).
pub mod radius {
    pub const WINDOW: f32 = 16.0;
    pub const PANEL: f32 = 14.0;
    pub const BUTTON: f32 = 9.0;
    pub const PILL: f32 = 999.0;
}

/// Border width tokens.
pub mod border {
    pub const HAIRLINE: f32 = 1.0;
    pub const EMPHASIS: f32 = 1.5;
}

/// Typography tokens (system fallback in Phase 1; local Inter / JetBrains Mono in Phase 2).
pub mod typography {
    pub const UI_FONT_FAMILY: &str = "Inter";
    pub const MONO_FONT_FAMILY: &str = "JetBrains Mono";
    pub const TITLE_XL: f32 = 24.0;
    pub const TITLE_LG: f32 = 18.0;
    pub const TITLE_MD: f32 = 15.0;
    pub const BODY: f32 = 13.5;
    pub const CAPTION: f32 = 12.0;
    pub const MICRO: f32 = 11.0;
}

/// Standard animation duration tokens (milliseconds) reserved for Phase 2+.
pub mod animation_ms {
    pub const BUTTON_HOVER: u64 = 120;
    pub const BUTTON_PRESS: u64 = 80;
    pub const DROPDOWN: u64 = 150;
    pub const SIDEBAR_EXPAND: u64 = 220;
    pub const TAB_TRANSITION: u64 = 180;
    pub const MODAL_OPEN: u64 = 200;
    pub const NOTIFICATION: u64 = 240;
    pub const PAGE_TRANSITION: u64 = 220;
    pub const SPLASH_TRANSITION: u64 = 300;
    pub const CHART_TRANSITION: u64 = 350;
}
