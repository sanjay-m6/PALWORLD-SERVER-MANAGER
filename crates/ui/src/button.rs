use iced::widget::button;
use iced::{Background, Border, Shadow};
use psm_theme::{
    appearance::{with_alpha, Palette},
    radius,
    tokens::border,
};

pub fn primary_button(palette: Palette, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => with_alpha(palette.accent_primary, 0.88),
        button::Status::Pressed => with_alpha(palette.accent_primary, 0.72),
        button::Status::Disabled => with_alpha(palette.accent_primary, 0.35),
        button::Status::Active => palette.accent_primary,
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: palette.bg_primary,
        border: Border {
            color: palette.accent_primary,
            width: border::HAIRLINE,
            radius: radius::BUTTON.into(),
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn secondary_button(palette: Palette, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => palette.surface_elevated,
        button::Status::Pressed => palette.bg_secondary,
        button::Status::Disabled => with_alpha(palette.surface, 0.5),
        button::Status::Active => palette.surface,
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: palette.text_primary,
        border: Border {
            color: palette.border,
            width: border::HAIRLINE,
            radius: radius::BUTTON.into(),
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn nav_button(palette: Palette, active: bool, status: button::Status) -> button::Style {
    let bg = if active {
        with_alpha(palette.accent_primary, 0.16)
    } else {
        match status {
            button::Status::Hovered => with_alpha(palette.surface_elevated, 0.7),
            button::Status::Pressed => palette.surface,
            _ => iced::Color::TRANSPARENT,
        }
    };
    let border_color = if active {
        with_alpha(palette.accent_primary, 0.5)
    } else {
        iced::Color::TRANSPARENT
    };
    let text_color = if active {
        palette.accent_primary
    } else {
        palette.text_secondary
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color,
        border: Border {
            color: border_color,
            width: border::HAIRLINE,
            radius: radius::BUTTON.into(),
        },
        shadow: Shadow::default(),
        snap: true,
    }
}
