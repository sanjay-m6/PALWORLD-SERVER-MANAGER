//! Semantic color roles and WCAG luminance / contrast ratio helpers.

use iced::Color;

use crate::appearance::{rgb, with_alpha, AppearanceMode};
use crate::opacity;
use crate::palette::{dark, high_contrast, light};

/// All 26 semantic color roles consumed by `psm-ui` components.
#[derive(Debug, Clone, Copy)]
pub struct SemanticColors {
    pub background: Color,
    pub background_secondary: Color,
    pub surface: Color,
    pub surface_elevated: Color,
    pub surface_interactive: Color,
    pub surface_selected: Color,
    pub surface_disabled: Color,
    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_muted: Color,
    pub text_disabled: Color,
    pub accent: Color,
    pub accent_hover: Color,
    pub accent_pressed: Color,
    pub accent_foreground: Color,
    pub accent_secondary: Color,
    pub border_subtle: Color,
    pub border_default: Color,
    pub border_strong: Color,
    pub focus_ring: Color,
    pub success: Color,
    pub warning: Color,
    pub danger: Color,
    pub information: Color,
    pub overlay_scrim: Color,
    pub shadow: Color,
}

impl SemanticColors {
    pub fn for_mode(mode: AppearanceMode, reduced_transparency: bool) -> Self {
        let opaque = reduced_transparency
            || matches!(
                mode,
                AppearanceMode::DarkOpaqueFallback
                    | AppearanceMode::LightOpaque
                    | AppearanceMode::HighContrast
            );

        match mode {
            AppearanceMode::DarkGlass | AppearanceMode::DarkOpaqueFallback => {
                let s_alpha = if opaque {
                    opacity::OPAQUE
                } else {
                    opacity::CONTENT_SURFACE
                };
                let e_alpha = if opaque {
                    opacity::OPAQUE
                } else {
                    opacity::FLOATING_SURFACE
                };
                let b_alpha = if opaque { 0.85 } else { opacity::BORDER_SUBTLE };
                let accent = rgb(dark::ACCENT_PRIMARY, 1.0);
                let bg = rgb(dark::BG_PRIMARY, 1.0);
                Self {
                    background: bg,
                    background_secondary: rgb(dark::BG_SECONDARY, 1.0),
                    surface: rgb(dark::SURFACE, s_alpha),
                    surface_elevated: rgb(dark::SURFACE_ELEVATED, e_alpha),
                    surface_interactive: rgb(dark::SURFACE_INTERACTIVE, e_alpha),
                    surface_selected: rgb(dark::SURFACE_SELECTED, 1.0),
                    surface_disabled: rgb(dark::SURFACE_DISABLED, 0.72),
                    text_primary: rgb(dark::TEXT_PRIMARY, 1.0),
                    text_secondary: rgb(dark::TEXT_SECONDARY, 1.0),
                    text_muted: rgb(dark::TEXT_MUTED, 1.0),
                    text_disabled: rgb(dark::TEXT_DISABLED, 1.0),
                    accent,
                    accent_hover: rgb(dark::ACCENT_HOVER, 1.0),
                    accent_pressed: rgb(dark::ACCENT_PRESSED, 1.0),
                    accent_foreground: readable_on(
                        accent,
                        rgb(dark::ACCENT_FOREGROUND, 1.0),
                        Color::WHITE,
                    ),
                    accent_secondary: rgb(dark::ACCENT_SECONDARY, 1.0),
                    border_subtle: rgb(dark::BORDER_SUBTLE, b_alpha),
                    border_default: rgb(dark::BORDER_DEFAULT, if opaque { 0.9 } else { 0.42 }),
                    border_strong: rgb(dark::BORDER_STRONG, 0.78),
                    focus_ring: accent,
                    success: rgb(dark::SUCCESS, 1.0),
                    warning: rgb(dark::WARNING, 1.0),
                    danger: rgb(dark::DANGER, 1.0),
                    information: rgb(dark::INFO, 1.0),
                    overlay_scrim: rgb(dark::BG_PRIMARY, opacity::OVERLAY_SCRIM_DARK),
                    shadow: rgb(dark::SHADOW, 0.36),
                }
            }
            AppearanceMode::LightGlass | AppearanceMode::LightOpaque => {
                let s_alpha = if opaque {
                    opacity::OPAQUE
                } else {
                    opacity::LIGHT_GLASS_SURFACE
                };
                let e_alpha = if opaque {
                    opacity::OPAQUE
                } else {
                    opacity::LIGHT_FLOATING_SURFACE
                };
                let accent = rgb(light::ACCENT_PRIMARY, 1.0);
                Self {
                    background: rgb(light::BG_PRIMARY, 1.0),
                    background_secondary: rgb(light::BG_SECONDARY, 1.0),
                    surface: rgb(light::SURFACE, s_alpha),
                    surface_elevated: rgb(light::SURFACE_ELEVATED, e_alpha),
                    surface_interactive: rgb(light::SURFACE_INTERACTIVE, 1.0),
                    surface_selected: rgb(light::SURFACE_SELECTED, 1.0),
                    surface_disabled: rgb(light::SURFACE_DISABLED, 0.85),
                    text_primary: rgb(light::TEXT_PRIMARY, 1.0),
                    text_secondary: rgb(light::TEXT_SECONDARY, 1.0),
                    text_muted: rgb(light::TEXT_MUTED, 1.0),
                    text_disabled: rgb(light::TEXT_DISABLED, 1.0),
                    accent,
                    accent_hover: rgb(light::ACCENT_HOVER, 1.0),
                    accent_pressed: rgb(light::ACCENT_PRESSED, 1.0),
                    accent_foreground: readable_on(
                        accent,
                        rgb(light::TEXT_PRIMARY, 1.0),
                        rgb(light::ACCENT_FOREGROUND, 1.0),
                    ),
                    accent_secondary: rgb(light::ACCENT_SECONDARY, 1.0),
                    border_subtle: rgb(light::BORDER_SUBTLE, if opaque { 1.0 } else { 0.85 }),
                    border_default: rgb(light::BORDER_DEFAULT, if opaque { 1.0 } else { 0.72 }),
                    border_strong: rgb(light::BORDER_STRONG, 1.0),
                    focus_ring: accent,
                    success: rgb(light::SUCCESS, 1.0),
                    warning: rgb(light::WARNING, 1.0),
                    danger: rgb(light::DANGER, 1.0),
                    information: rgb(light::INFO, 1.0),
                    overlay_scrim: rgb(light::SHADOW, opacity::OVERLAY_SCRIM_LIGHT),
                    shadow: rgb(light::SHADOW, 0.14),
                }
            }
            AppearanceMode::HighContrast => {
                let accent = rgb(high_contrast::ACCENT_PRIMARY, 1.0);
                Self {
                    background: rgb(high_contrast::BG_PRIMARY, 1.0),
                    background_secondary: rgb(high_contrast::BG_SECONDARY, 1.0),
                    surface: rgb(high_contrast::SURFACE, 1.0),
                    surface_elevated: rgb(high_contrast::SURFACE_ELEVATED, 1.0),
                    surface_interactive: rgb(high_contrast::SURFACE_INTERACTIVE, 1.0),
                    surface_selected: rgb(high_contrast::SURFACE_SELECTED, 1.0),
                    surface_disabled: rgb(high_contrast::SURFACE_DISABLED, 1.0),
                    text_primary: rgb(high_contrast::TEXT_PRIMARY, 1.0),
                    text_secondary: rgb(high_contrast::TEXT_SECONDARY, 1.0),
                    text_muted: rgb(high_contrast::TEXT_MUTED, 1.0),
                    text_disabled: rgb(high_contrast::TEXT_DISABLED, 1.0),
                    accent,
                    accent_hover: rgb(high_contrast::ACCENT_HOVER, 1.0),
                    accent_pressed: rgb(high_contrast::ACCENT_PRESSED, 1.0),
                    accent_foreground: rgb(high_contrast::ACCENT_FOREGROUND, 1.0),
                    accent_secondary: rgb(high_contrast::ACCENT_SECONDARY, 1.0),
                    border_subtle: rgb(high_contrast::BORDER_SUBTLE, 1.0),
                    border_default: rgb(high_contrast::BORDER_DEFAULT, 1.0),
                    border_strong: rgb(high_contrast::BORDER_STRONG, 1.0),
                    focus_ring: rgb(high_contrast::WARNING, 1.0),
                    success: rgb(high_contrast::SUCCESS, 1.0),
                    warning: rgb(high_contrast::WARNING, 1.0),
                    danger: rgb(high_contrast::DANGER, 1.0),
                    information: rgb(high_contrast::INFO, 1.0),
                    overlay_scrim: rgb(high_contrast::BG_PRIMARY, 0.78),
                    shadow: with_alpha(Color::BLACK, 0.0),
                }
            }
        }
    }

    /// Returns whether this theme renders dark backgrounds.
    pub fn is_dark(&self) -> bool {
        relative_luminance(self.background) < 0.5
    }
}

/// Computes linear sRGB relative luminance (WCAG 2.1).
pub fn relative_luminance(c: Color) -> f32 {
    let lin = |ch: f32| {
        if ch <= 0.04045 {
            ch / 12.92
        } else {
            ((ch + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b)
}

/// Computes WCAG 2.1 contrast ratio between two opaque colors (range `1.0..=21.0`).
pub fn contrast_ratio(a: Color, b: Color) -> f32 {
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// Alpha-composites `fg` over opaque `bg` for realistic contrast verification.
pub fn composite_over(fg: Color, bg: Color) -> Color {
    let a = fg.a.clamp(0.0, 1.0);
    Color {
        r: fg.r * a + bg.r * (1.0 - a),
        g: fg.g * a + bg.g * (1.0 - a),
        b: fg.b * a + bg.b * (1.0 - a),
        a: 1.0,
    }
}

/// Selects whichever candidate foreground yields higher contrast over `background`.
pub fn readable_on(background: Color, dark_candidate: Color, light_candidate: Color) -> Color {
    if contrast_ratio(background, dark_candidate) >= contrast_ratio(background, light_candidate) {
        dark_candidate
    } else {
        light_candidate
    }
}

/// Linearly interpolates between two colors.
pub fn lerp_color(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_five_modes_meet_body_text_contrast() {
        for &mode in AppearanceMode::ALL {
            let s = SemanticColors::for_mode(mode, false);
            let composited_surface = composite_over(s.surface, s.background);
            let ratio_primary = contrast_ratio(s.text_primary, composited_surface);
            assert!(
                ratio_primary >= 4.5,
                "{mode:?} primary text contrast {ratio_primary:.2} < 4.5"
            );
            let ratio_secondary = contrast_ratio(s.text_secondary, composited_surface);
            assert!(
                ratio_secondary >= 4.5,
                "{mode:?} secondary text contrast {ratio_secondary:.2} < 4.5"
            );
            let ratio_accent_fg = contrast_ratio(s.accent_foreground, s.accent);
            assert!(
                ratio_accent_fg >= 4.5,
                "{mode:?} accent foreground contrast {ratio_accent_fg:.2} < 4.5"
            );
        }
    }

    #[test]
    fn dark_cyan_uses_dark_foreground_not_white() {
        let s = SemanticColors::for_mode(AppearanceMode::DarkGlass, false);
        assert!(
            contrast_ratio(s.accent_foreground, s.accent) > contrast_ratio(Color::WHITE, s.accent)
        );
    }

    #[test]
    fn reduced_transparency_forces_opaque_surfaces() {
        let s = SemanticColors::for_mode(AppearanceMode::DarkGlass, true);
        assert_eq!(s.surface.a, 1.0);
        assert_eq!(s.surface_elevated.a, 1.0);
    }
}
