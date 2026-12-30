use iced::widget::button;
use iced::{Background, Border, Color, Shadow};

use crate::appearance::{with_alpha, ThemeConfig};
use crate::semantic::SemanticColors;
use crate::{borders, radius};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonVariant {
    #[default]
    Primary,
    Secondary,
    Ghost,
    Outline,
    Destructive,
    Success,
    IconOnly,
    Text,
    Toolbar,
}

pub fn style(
    cfg: &ThemeConfig,
    variant: ButtonVariant,
    selected: bool,
    focused: bool,
    status: button::Status,
) -> button::Style {
    let c: SemanticColors = cfg.colors();
    let base_border = |color: Color| Border {
        color: if focused { c.focus_ring } else { color },
        width: if focused {
            borders::FOCUS
        } else {
            borders::HAIRLINE
        },
        radius: radius::MEDIUM.into(),
    };

    let (bg, fg, border_color) = match variant {
        ButtonVariant::Primary => match status {
            button::Status::Hovered => (c.accent_hover, c.accent_foreground, c.accent_hover),
            button::Status::Pressed => (c.accent_pressed, c.accent_foreground, c.accent_pressed),
            button::Status::Disabled => (c.surface_disabled, c.text_disabled, c.border_subtle),
            button::Status::Active => (c.accent, c.accent_foreground, c.accent),
        },
        ButtonVariant::Secondary => match status {
            button::Status::Hovered => (c.surface_elevated, c.text_primary, c.border_default),
            button::Status::Pressed => (c.surface_interactive, c.text_primary, c.border_strong),
            button::Status::Disabled => (c.surface_disabled, c.text_disabled, c.border_subtle),
            button::Status::Active => (
                if selected {
                    c.surface_selected
                } else {
                    c.surface
                },
                if selected { c.accent } else { c.text_primary },
                if selected { c.accent } else { c.border_default },
            ),
        },
        ButtonVariant::Ghost | ButtonVariant::IconOnly | ButtonVariant::Toolbar => match status {
            button::Status::Hovered => (
                c.surface_interactive,
                c.text_primary,
                with_alpha(c.border_default, 0.5),
            ),
            button::Status::Pressed => (c.surface_selected, c.accent, with_alpha(c.accent, 0.45)),
            button::Status::Disabled => (Color::TRANSPARENT, c.text_disabled, Color::TRANSPARENT),
            button::Status::Active => (
                if selected {
                    c.surface_selected
                } else {
                    Color::TRANSPARENT
                },
                if selected { c.accent } else { c.text_secondary },
                if selected {
                    with_alpha(c.accent, 0.55)
                } else {
                    Color::TRANSPARENT
                },
            ),
        },
        ButtonVariant::Outline => match status {
            button::Status::Hovered => (with_alpha(c.accent, 0.10), c.accent, c.accent),
            button::Status::Pressed => (with_alpha(c.accent, 0.18), c.accent, c.accent_pressed),
            button::Status::Disabled => (Color::TRANSPARENT, c.text_disabled, c.border_subtle),
            button::Status::Active => (
                if selected {
                    c.surface_selected
                } else {
                    Color::TRANSPARENT
                },
                if selected { c.accent } else { c.text_primary },
                if selected { c.accent } else { c.border_strong },
            ),
        },
        ButtonVariant::Destructive => match status {
            button::Status::Hovered => (with_alpha(c.danger, 0.88), c.background, c.danger),
            button::Status::Pressed => (with_alpha(c.danger, 0.72), c.background, c.danger),
            button::Status::Disabled => (c.surface_disabled, c.text_disabled, c.border_subtle),
            button::Status::Active => (
                if c.is_dark() {
                    with_alpha(c.danger, 0.16)
                } else {
                    c.danger
                },
                if c.is_dark() { c.danger } else { Color::WHITE },
                c.danger,
            ),
        },
        ButtonVariant::Success => match status {
            button::Status::Hovered => (with_alpha(c.success, 0.88), c.background, c.success),
            button::Status::Pressed => (with_alpha(c.success, 0.72), c.background, c.success),
            button::Status::Disabled => (c.surface_disabled, c.text_disabled, c.border_subtle),
            button::Status::Active => (
                if c.is_dark() {
                    with_alpha(c.success, 0.16)
                } else {
                    c.success
                },
                if c.is_dark() { c.success } else { Color::WHITE },
                c.success,
            ),
        },
        ButtonVariant::Text => match status {
            button::Status::Hovered => (Color::TRANSPARENT, c.accent_hover, Color::TRANSPARENT),
            button::Status::Pressed => (Color::TRANSPARENT, c.accent_pressed, Color::TRANSPARENT),
            button::Status::Disabled => (Color::TRANSPARENT, c.text_disabled, Color::TRANSPARENT),
            button::Status::Active => (Color::TRANSPARENT, c.accent, Color::TRANSPARENT),
        },
    };

    button::Style {
        background: Some(Background::Color(bg)),
        text_color: fg,
        border: base_border(border_color),
        shadow: Shadow::default(),
        snap: true,
    }
}
