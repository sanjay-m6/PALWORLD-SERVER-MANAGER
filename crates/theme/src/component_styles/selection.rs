use iced::widget::{checkbox, radio, slider};
use iced::{Background, Border};

use crate::appearance::{with_alpha, ThemeConfig};
use crate::{borders, radius};

pub fn checkbox_style(cfg: &ThemeConfig, status: checkbox::Status) -> checkbox::Style {
    let c = cfg.colors();
    let (bg, border_color, icon_color, text_color) = match status {
        checkbox::Status::Active { is_checked: true } => {
            (c.accent, c.accent, c.accent_foreground, c.text_primary)
        }
        checkbox::Status::Hovered { is_checked: true } => (
            c.accent_hover,
            c.accent_hover,
            c.accent_foreground,
            c.text_primary,
        ),
        checkbox::Status::Hovered { is_checked: false } => (
            c.surface_interactive,
            c.accent,
            c.text_primary,
            c.text_primary,
        ),
        checkbox::Status::Disabled { is_checked: true } => (
            c.surface_disabled,
            c.border_subtle,
            c.text_disabled,
            c.text_disabled,
        ),
        checkbox::Status::Disabled { is_checked: false } => (
            c.surface_disabled,
            c.border_subtle,
            c.text_disabled,
            c.text_disabled,
        ),
        checkbox::Status::Active { is_checked: false } => {
            (c.surface, c.border_strong, c.text_primary, c.text_primary)
        }
    };

    checkbox::Style {
        background: Background::Color(bg),
        icon_color,
        border: Border {
            color: border_color,
            width: borders::HAIRLINE,
            radius: radius::EXTRA_SMALL.into(),
        },
        text_color: Some(text_color),
    }
}

pub fn radio_style(cfg: &ThemeConfig, status: radio::Status) -> radio::Style {
    let c = cfg.colors();
    let (dot, border_color, text_color) = match status {
        radio::Status::Active { is_selected: true } => (c.accent, c.accent, c.text_primary),
        radio::Status::Hovered { is_selected: true } => {
            (c.accent_hover, c.accent_hover, c.text_primary)
        }
        radio::Status::Hovered { is_selected: false } => (c.text_muted, c.accent, c.text_primary),
        radio::Status::Active { is_selected: false } => {
            (c.text_muted, c.border_strong, c.text_primary)
        }
    };
    radio::Style {
        background: Background::Color(c.surface),
        dot_color: dot,
        border_width: borders::EMPHASIS,
        border_color,
        text_color: Some(text_color),
    }
}

pub fn slider_style(cfg: &ThemeConfig, status: slider::Status) -> slider::Style {
    let c = cfg.colors();
    let handle_color = match status {
        slider::Status::Hovered | slider::Status::Dragged => c.accent_hover,
        slider::Status::Active => c.accent,
    };
    slider::Style {
        rail: slider::Rail {
            backgrounds: (
                Background::Color(c.accent),
                Background::Color(with_alpha(c.border_default, 0.55)),
            ),
            width: 4.0,
            border: Border {
                radius: radius::PILL.into(),
                ..Border::default()
            },
        },
        handle: slider::Handle {
            shape: slider::HandleShape::Circle { radius: 8.0 },
            background: Background::Color(handle_color),
            border_width: borders::EMPHASIS,
            border_color: c.background,
        },
    }
}
