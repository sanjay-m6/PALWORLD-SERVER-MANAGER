//! Appearance modes, runtime theme configuration, and Phase 1 compatibility `Palette`.

use iced::{theme::Palette as IcedPalette, Color, Theme};

use crate::accessibility::AccessibilityPrefs;
use crate::density::Density;
use crate::glass::{MaterialCapability, MaterialVariant};
use crate::motion::MotionPreference;
use crate::semantic::SemanticColors;

/// Supported appearance modes across normal, opaque fallback, light, and high-contrast themes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AppearanceMode {
    #[default]
    DarkGlass,
    DarkOpaqueFallback,
    LightGlass,
    LightOpaque,
    HighContrast,
}

impl AppearanceMode {
    pub const ALL: &'static [AppearanceMode] = &[
        AppearanceMode::DarkGlass,
        AppearanceMode::DarkOpaqueFallback,
        AppearanceMode::LightGlass,
        AppearanceMode::LightOpaque,
        AppearanceMode::HighContrast,
    ];

    pub fn label(self) -> &'static str {
        match self {
            AppearanceMode::DarkGlass => "Dark Glass",
            AppearanceMode::DarkOpaqueFallback => "Dark Opaque",
            AppearanceMode::LightGlass => "Light Glass",
            AppearanceMode::LightOpaque => "Light Opaque",
            AppearanceMode::HighContrast => "High Contrast",
        }
    }

    pub fn toggle(self) -> Self {
        match self {
            AppearanceMode::DarkGlass => AppearanceMode::DarkOpaqueFallback,
            AppearanceMode::DarkOpaqueFallback => AppearanceMode::LightGlass,
            AppearanceMode::LightGlass => AppearanceMode::LightOpaque,
            AppearanceMode::LightOpaque => AppearanceMode::HighContrast,
            AppearanceMode::HighContrast => AppearanceMode::DarkGlass,
        }
    }

    pub fn is_glass(self) -> bool {
        matches!(self, AppearanceMode::DarkGlass | AppearanceMode::LightGlass)
    }

    pub fn semantic(self) -> SemanticColors {
        SemanticColors::for_mode(self, false)
    }

    /// Backwards-compatible Phase 1 palette projection.
    pub fn palette(self) -> Palette {
        let s = self.semantic();
        Palette {
            bg_primary: s.background,
            bg_secondary: s.background_secondary,
            surface: s.surface,
            surface_elevated: s.surface_elevated,
            border: s.border_subtle,
            accent_primary: s.accent,
            accent_secondary: s.accent_secondary,
            success: s.success,
            warning: s.warning,
            danger: s.danger,
            text_primary: s.text_primary,
            text_secondary: s.text_secondary,
        }
    }

    pub fn iced_theme(self) -> Theme {
        let s = self.semantic();
        Theme::custom(
            self.label().to_string(),
            IcedPalette {
                background: s.background,
                text: s.text_primary,
                primary: s.accent,
                success: s.success,
                warning: s.warning,
                danger: s.danger,
            },
        )
    }
}

/// Complete resolved theme context threaded through `psm-ui` widgets.
#[derive(Debug, Clone, Copy)]
pub struct ThemeConfig {
    pub mode: AppearanceMode,
    pub density: Density,
    pub a11y: AccessibilityPrefs,
    pub safe_mode: bool,
    pub has_cached_backdrop: bool,
    pub animation_speed: f32,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            mode: AppearanceMode::DarkGlass,
            density: Density::Comfortable,
            a11y: AccessibilityPrefs::default(),
            safe_mode: false,
            has_cached_backdrop: false,
            animation_speed: 1.0,
        }
    }
}

impl ThemeConfig {
    pub fn effective_mode(&self) -> AppearanceMode {
        if self.a11y.high_contrast {
            AppearanceMode::HighContrast
        } else if self.safe_mode && self.mode.is_glass() {
            match self.mode {
                AppearanceMode::LightGlass => AppearanceMode::LightOpaque,
                _ => AppearanceMode::DarkOpaqueFallback,
            }
        } else {
            self.mode
        }
    }

    pub fn colors(&self) -> SemanticColors {
        SemanticColors::for_mode(self.effective_mode(), self.a11y.reduced_transparency)
    }

    pub fn material_capability(&self) -> MaterialCapability {
        let mode = self.effective_mode();
        if self.safe_mode || self.a11y.reduced_transparency || !mode.is_glass() {
            MaterialCapability::Level4OpaqueFallback
        } else if self.has_cached_backdrop {
            MaterialCapability::Level2CachedBackdrop
        } else {
            MaterialCapability::Level3TranslucentTint
        }
    }

    pub fn glass(&self, variant: MaterialVariant) -> crate::glass::GlassSpec {
        crate::glass::resolve_glass(variant, self)
    }

    pub fn motion_preference(&self) -> MotionPreference {
        if self.a11y.reduced_motion {
            MotionPreference::Reduced
        } else {
            MotionPreference::Full
        }
    }

    pub fn scaled_font(&self, base_px: f32) -> f32 {
        (base_px * self.a11y.clamped_text_scale()).round()
    }

    pub fn iced_theme(&self) -> Theme {
        self.effective_mode().iced_theme()
    }
}

/// Phase 1 compatibility palette struct.
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg_primary: Color,
    pub bg_secondary: Color,
    pub surface: Color,
    pub surface_elevated: Color,
    pub border: Color,
    pub accent_primary: Color,
    pub accent_secondary: Color,
    pub success: Color,
    pub warning: Color,
    pub danger: Color,
    pub text_primary: Color,
    pub text_secondary: Color,
}

/// Converts a `0xRRGGBB` hex constant plus alpha into an `iced::Color`.
pub const fn rgb(hex: u32, alpha: f32) -> Color {
    let r = ((hex >> 16) & 0xFF) as f32 / 255.0;
    let g = ((hex >> 8) & 0xFF) as f32 / 255.0;
    let b = (hex & 0xFF) as f32 / 255.0;
    Color { r, g, b, a: alpha }
}

/// Returns the same color with overridden alpha.
pub const fn with_alpha(c: Color, alpha: f32) -> Color {
    Color { a: alpha, ..c }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycles_through_all_five_modes() {
        let m = AppearanceMode::DarkGlass;
        assert_eq!(m.toggle(), AppearanceMode::DarkOpaqueFallback);
        assert_eq!(m.toggle().toggle(), AppearanceMode::LightGlass);
        assert_eq!(m.toggle().toggle().toggle(), AppearanceMode::LightOpaque);
        assert_eq!(
            m.toggle().toggle().toggle().toggle(),
            AppearanceMode::HighContrast
        );
        assert_eq!(
            m.toggle().toggle().toggle().toggle().toggle(),
            AppearanceMode::DarkGlass
        );
    }

    #[test]
    fn safe_mode_selects_level4_opaque_fallback() {
        let cfg = ThemeConfig {
            mode: AppearanceMode::DarkGlass,
            safe_mode: true,
            has_cached_backdrop: true,
            ..ThemeConfig::default()
        };
        assert_eq!(cfg.effective_mode(), AppearanceMode::DarkOpaqueFallback);
        assert_eq!(
            cfg.material_capability(),
            MaterialCapability::Level4OpaqueFallback
        );
    }
}
