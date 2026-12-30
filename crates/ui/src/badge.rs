use iced::widget::{container, text};
use iced::{Background, Border, Element, Padding, Shadow};
use psm_theme::{
    appearance::{with_alpha, Palette},
    opacity, radius, typography,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadgeTone {
    Accent,
    Secondary,
    Success,
    Warning,
    Danger,
    Neutral,
}

/// Renders a compact status pill backed by centralized theme tokens.
pub fn status_badge<'a, M: 'a>(
    label: impl Into<String>,
    tone: BadgeTone,
    palette: Palette,
) -> Element<'a, M> {
    let fg = match tone {
        BadgeTone::Accent => palette.accent_primary,
        BadgeTone::Secondary => palette.accent_secondary,
        BadgeTone::Success => palette.success,
        BadgeTone::Warning => palette.warning,
        BadgeTone::Danger => palette.danger,
        BadgeTone::Neutral => palette.text_secondary,
    };
    let bg = with_alpha(fg, opacity::BADGE_FILL);
    let border_color = with_alpha(fg, 0.45);

    container(text(label.into()).size(typography::MICRO).color(fg))
        .padding(Padding::from([3.0, 10.0]))
        .style(move |_| container::Style {
            background: Some(Background::Color(bg)),
            border: Border {
                color: border_color,
                width: 1.0,
                radius: radius::PILL.into(),
            },
            text_color: Some(fg),
            shadow: Shadow::default(),
            snap: true,
        })
        .into()
}
