use iced::widget::container;
use iced::{Background, Border, Shadow};
use psm_theme::{appearance::Palette, radius, tokens::border};

/// Elevated frosted/opaque panel container using centralized theme tokens.
pub fn panel_container(palette: Palette) -> container::Style {
    container::Style {
        background: Some(Background::Color(palette.surface)),
        border: Border {
            color: palette.border,
            width: border::HAIRLINE,
            radius: radius::PANEL.into(),
        },
        text_color: Some(palette.text_primary),
        shadow: Shadow::default(),
        snap: true,
    }
}

/// Recessed secondary card inside a panel.
pub fn subtle_card(palette: Palette) -> container::Style {
    container::Style {
        background: Some(Background::Color(palette.bg_secondary)),
        border: Border {
            color: palette.border,
            width: border::HAIRLINE,
            radius: radius::BUTTON.into(),
        },
        text_color: Some(palette.text_primary),
        shadow: Shadow::default(),
        snap: true,
    }
}

/// Sidebar navigation surface container.
pub fn sidebar_container(palette: Palette) -> container::Style {
    container::Style {
        background: Some(Background::Color(palette.bg_secondary)),
        border: Border {
            color: palette.border,
            width: border::HAIRLINE,
            radius: 0.0.into(),
        },
        text_color: Some(palette.text_primary),
        shadow: Shadow::default(),
        snap: true,
    }
}
