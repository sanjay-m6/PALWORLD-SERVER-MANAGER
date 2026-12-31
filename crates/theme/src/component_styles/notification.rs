use iced::widget::container;
use iced::{Background, Border, Color};

use crate::appearance::{with_alpha, ThemeConfig};
use crate::elevation::Elevation;
use crate::{borders, radius};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeedbackTone {
    Info,
    Success,
    Warning,
    Danger,
    Neutral,
}

impl FeedbackTone {
    pub fn color(self, cfg: &ThemeConfig) -> Color {
        let c = cfg.colors();
        match self {
            FeedbackTone::Info => c.information,
            FeedbackTone::Success => c.success,
            FeedbackTone::Warning => c.warning,
            FeedbackTone::Danger => c.danger,
            FeedbackTone::Neutral => c.text_secondary,
        }
    }
}

pub fn alert_container(cfg: &ThemeConfig, tone: FeedbackTone) -> container::Style {
    let c = cfg.colors();
    let fg = tone.color(cfg);
    let fill_alpha = if c.is_dark() { 0.10 } else { 0.08 };
    container::Style {
        background: Some(Background::Color(with_alpha(fg, fill_alpha))),
        border: Border {
            color: with_alpha(fg, 0.55),
            width: borders::HAIRLINE,
            radius: radius::LARGE.into(),
        },
        text_color: Some(c.text_primary),
        shadow: Elevation::Low.shadow(c.shadow),
        snap: true,
    }
}

pub fn toast_container(cfg: &ThemeConfig, tone: FeedbackTone) -> container::Style {
    let c = cfg.colors();
    let fg = tone.color(cfg);
    container::Style {
        // Solid fill avoids linear-sRGB ghosting of bright text underneath floating toasts.
        background: Some(Background::Color(with_alpha(c.surface_elevated, 1.0))),
        border: Border {
            color: with_alpha(fg, 0.65),
            width: borders::HAIRLINE,
            radius: radius::LARGE.into(),
        },
        text_color: Some(c.text_primary),
        shadow: Elevation::Floating.shadow(c.shadow),
        snap: true,
    }
}
