use iced::widget::button;
use iced::{Background, Border, Color, Shadow};

use crate::appearance::{with_alpha, ThemeConfig};
use crate::{borders, radius};

pub fn nav_item_style(
    cfg: &ThemeConfig,
    selected: bool,
    focused: bool,
    status: button::Status,
) -> button::Style {
    let c = cfg.colors();
    let (bg, fg, border_color) = if selected {
        (c.surface_selected, c.accent, with_alpha(c.accent, 0.45))
    } else {
        match status {
            button::Status::Hovered => (
                c.surface_interactive,
                c.text_primary,
                with_alpha(c.border_default, 0.35),
            ),
            button::Status::Pressed => (c.surface_elevated, c.text_primary, c.border_default),
            button::Status::Disabled => (Color::TRANSPARENT, c.text_disabled, Color::TRANSPARENT),
            button::Status::Active => (Color::TRANSPARENT, c.text_secondary, Color::TRANSPARENT),
        }
    };

    button::Style {
        background: Some(Background::Color(bg)),
        text_color: fg,
        border: Border {
            color: if focused { c.focus_ring } else { border_color },
            width: if focused {
                borders::FOCUS
            } else {
                borders::HAIRLINE
            },
            radius: radius::MEDIUM.into(),
        },
        shadow: Shadow::default(),
        snap: true,
    }
}
