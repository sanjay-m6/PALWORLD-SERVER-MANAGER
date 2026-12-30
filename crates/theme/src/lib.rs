//! Centralized design tokens, semantic themes, glass material specs, and Iced styles.

pub mod accessibility;
pub mod appearance;
pub mod borders;
pub mod component_styles;
pub mod density;
pub mod elevation;
pub mod glass;
pub mod motion;
pub mod opacity;
pub mod palette;
pub mod radius;
pub mod semantic;
pub mod spacing;
pub mod tokens;
pub mod typography;

pub use accessibility::{
    AccessibilityPrefs, MIN_CONTROL_CONTRAST, MIN_LARGE_TEXT_CONTRAST, MIN_TEXT_CONTRAST,
};
pub use appearance::{rgb, with_alpha, AppearanceMode, Palette, ThemeConfig};
pub use density::Density;
pub use elevation::Elevation;
pub use glass::{GlassSpec, MaterialCapability, MaterialVariant};
pub use motion::{MotionDurations, MotionPreference};
pub use semantic::{contrast_ratio, relative_luminance, SemanticColors};
pub use typography::{FontSpec, TypographyRole};

// Backwards-compatible Phase 1 module re-exports.
pub use tokens::{animation_ms, color};
