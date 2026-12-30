use iced::widget::text_input;
use iced::{Background, Border};

use crate::appearance::ThemeConfig;
use crate::{borders, radius};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InputStateKind {
    #[default]
    Normal,
    Error,
    Success,
    ReadOnly,
}

pub fn text_input_style(
    cfg: &ThemeConfig,
    kind: InputStateKind,
    status: text_input::Status,
) -> text_input::Style {
    let c = cfg.colors();
    let border_color = match (kind, status) {
        (InputStateKind::Error, _) => c.danger,
        (InputStateKind::Success, _) => c.success,
        (_, text_input::Status::Focused { .. }) => c.focus_ring,
        (_, text_input::Status::Hovered) => c.border_strong,
        (_, text_input::Status::Disabled) => c.border_subtle,
        _ => c.border_default,
    };
    let border_width = match status {
        text_input::Status::Focused { .. } => borders::FOCUS,
        _ => borders::HAIRLINE,
    };
    let background = match (kind, status) {
        (InputStateKind::ReadOnly, _) => c.background_secondary,
        (_, text_input::Status::Disabled) => c.surface_disabled,
        _ => c.surface,
    };
    let value = match status {
        text_input::Status::Disabled => c.text_disabled,
        _ => c.text_primary,
    };

    text_input::Style {
        background: Background::Color(background),
        border: Border {
            color: border_color,
            width: border_width,
            radius: radius::MEDIUM.into(),
        },
        icon: c.text_secondary,
        placeholder: c.text_muted,
        value,
        selection: iced::Color {
            a: 0.28,
            ..c.accent
        },
    }
}
