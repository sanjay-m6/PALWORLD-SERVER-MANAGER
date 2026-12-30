use iced::widget::{button, column, container, row, text};
use iced::{Background, Border, Element, Length, Padding, Shadow};
use psm_theme::{
    appearance::{with_alpha, Palette},
    radius, spacing, typography,
};

use crate::button::primary_button;

pub fn section_title<'a, M: 'a>(label: impl Into<String>, palette: Palette) -> Element<'a, M> {
    text(label.into())
        .size(typography::TITLE_MD)
        .color(palette.text_primary)
        .into()
}

pub fn kv_row<'a, M: 'a>(
    label: impl Into<String>,
    value: impl Into<String>,
    palette: Palette,
) -> Element<'a, M> {
    row![
        text(label.into())
            .size(typography::CAPTION)
            .color(palette.text_secondary)
            .width(Length::FillPortion(2)),
        text(value.into())
            .size(typography::CAPTION)
            .color(palette.text_primary)
            .width(Length::FillPortion(3)),
    ]
    .spacing(spacing::SM)
    .into()
}

pub fn empty_state<'a, M: 'a>(
    title: impl Into<String>,
    body: impl Into<String>,
    palette: Palette,
) -> Element<'a, M> {
    container(
        column![
            text(title.into())
                .size(typography::TITLE_MD)
                .color(palette.text_primary),
            text(body.into())
                .size(typography::CAPTION)
                .color(palette.text_secondary),
        ]
        .spacing(spacing::XS),
    )
    .width(Length::Fill)
    .padding(Padding::from(spacing::LG))
    .style(move |_| container::Style {
        background: Some(Background::Color(palette.bg_secondary)),
        border: Border {
            color: palette.border,
            width: 1.0,
            radius: radius::BUTTON.into(),
        },
        text_color: Some(palette.text_primary),
        shadow: Shadow::default(),
        snap: true,
    })
    .into()
}

pub fn error_banner<'a, M: Clone + 'a>(
    title: impl Into<String>,
    message: impl Into<String>,
    hint: impl Into<String>,
    retry_label: &'a str,
    on_retry: M,
    palette: Palette,
) -> Element<'a, M> {
    let fg = palette.danger;
    container(
        column![
            text(title.into()).size(typography::TITLE_MD).color(fg),
            text(message.into())
                .size(typography::CAPTION)
                .color(palette.text_primary),
            text(hint.into())
                .size(typography::MICRO)
                .color(palette.text_secondary),
            button(text(retry_label).size(typography::CAPTION))
                .padding(Padding::from([spacing::SM, spacing::LG]))
                .style(move |_, status| primary_button(palette, status))
                .on_press(on_retry),
        ]
        .spacing(spacing::SM),
    )
    .width(Length::Fill)
    .padding(Padding::from(spacing::LG))
    .style(move |_| container::Style {
        background: Some(Background::Color(with_alpha(fg, 0.12))),
        border: Border {
            color: with_alpha(fg, 0.5),
            width: 1.0,
            radius: radius::PANEL.into(),
        },
        text_color: Some(palette.text_primary),
        shadow: Shadow::default(),
        snap: true,
    })
    .into()
}
