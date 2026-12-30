//! Accessibility preferences and contrast targets.

use iced::{Border, Color};

use crate::borders;

pub const MIN_TEXT_CONTRAST: f32 = 4.5;
pub const MIN_LARGE_TEXT_CONTRAST: f32 = 3.0;
pub const MIN_CONTROL_CONTRAST: f32 = 3.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AccessibilityPrefs {
    pub high_contrast: bool,
    pub reduced_motion: bool,
    pub reduced_transparency: bool,
    pub text_scale: f32,
}

impl Default for AccessibilityPrefs {
    fn default() -> Self {
        Self {
            high_contrast: false,
            reduced_motion: false,
            reduced_transparency: false,
            text_scale: 1.0,
        }
    }
}

impl AccessibilityPrefs {
    /// Clamps font scaling safely to `0.85..=1.35` so text never becomes unreadable or overflows fatally.
    pub fn clamped_text_scale(self) -> f32 {
        self.text_scale.clamp(0.85, 1.35)
    }
}

/// Returns a consistent high-visibility focus border.
pub fn focus_border(focus_color: Color, radius: f32) -> Border {
    Border {
        color: focus_color,
        width: borders::FOCUS,
        radius: radius.into(),
    }
}
