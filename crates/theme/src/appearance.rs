//! Appearance modes and conversion helpers into `iced::Color` / `iced::Theme`.

use iced::{theme::Palette as IcedPalette, Color, Theme};

use crate::tokens::{color, opacity};

/// Supports frosted translucent panels plus a lower-cost solid opaque fallback.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AppearanceMode {
    #[default]
    DarkLiquidGlass,
    DarkOpaqueFallback,
}

impl AppearanceMode {
    pub fn label(self) -> &'static str {
        match self {
            AppearanceMode::DarkLiquidGlass => "Liquid Glass (Dark)",
            AppearanceMode::DarkOpaqueFallback => "Opaque Fallback (Dark)",
        }
    }

    pub fn toggle(self) -> Self {
        match self {
            AppearanceMode::DarkLiquidGlass => AppearanceMode::DarkOpaqueFallback,
            AppearanceMode::DarkOpaqueFallback => AppearanceMode::DarkLiquidGlass,
        }
    }

    pub fn palette(self) -> Palette {
        let surface_alpha = match self {
            AppearanceMode::DarkLiquidGlass => opacity::GLASS_SURFACE,
            AppearanceMode::DarkOpaqueFallback => opacity::OPAQUE,
        };
        let elevated_alpha = match self {
            AppearanceMode::DarkLiquidGlass => opacity::GLASS_SURFACE_ELEVATED,
            AppearanceMode::DarkOpaqueFallback => opacity::OPAQUE,
        };
        let border_alpha = match self {
            AppearanceMode::DarkLiquidGlass => opacity::GLASS_BORDER,
            AppearanceMode::DarkOpaqueFallback => opacity::OPAQUE,
        };
        Palette {
            bg_primary: rgb(color::BG_PRIMARY, 1.0),
            bg_secondary: rgb(color::BG_SECONDARY, 1.0),
            surface: rgb(color::SURFACE, surface_alpha),
            surface_elevated: rgb(color::SURFACE_ELEVATED, elevated_alpha),
            border: rgb(color::BORDER_SUBTLE, border_alpha),
            accent_primary: rgb(color::ACCENT_PRIMARY, 1.0),
            accent_secondary: rgb(color::ACCENT_SECONDARY, 1.0),
            success: rgb(color::SUCCESS, 1.0),
            warning: rgb(color::WARNING, 1.0),
            danger: rgb(color::DANGER, 1.0),
            text_primary: rgb(color::TEXT_PRIMARY, 1.0),
            text_secondary: rgb(color::TEXT_SECONDARY, 1.0),
        }
    }

    pub fn iced_theme(self) -> Theme {
        let p = self.palette();
        Theme::custom(
            self.label().to_string(),
            IcedPalette {
                background: p.bg_primary,
                text: p.text_primary,
                primary: p.accent_primary,
                success: p.success,
                warning: p.warning,
                danger: p.danger,
            },
        )
    }
}

/// Concrete resolved color palette for the active appearance mode.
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
    fn toggle_switches_between_glass_and_opaque() {
        let mode = AppearanceMode::DarkLiquidGlass;
        assert!(mode.palette().surface.a < 1.0);
        let fallback = mode.toggle();
        assert_eq!(fallback, AppearanceMode::DarkOpaqueFallback);
        assert_eq!(fallback.palette().surface.a, 1.0);
    }
}
