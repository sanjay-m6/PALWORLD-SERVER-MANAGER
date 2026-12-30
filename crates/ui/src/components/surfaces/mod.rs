//! Layered glass surfaces, cards, interactive cards, dividers, and expandable sections.

use iced::widget::{button, column, container, row, text, Space};
use iced::{Alignment, Background, Border, Element, Length, Padding};
use psm_theme::component_styles::surface::material_style;
use psm_theme::typography::{inter, TypographyRole};
use psm_theme::{borders, radius, spacing, MaterialVariant, ThemeConfig};

use crate::assets::{icon_sized, Icon};

pub fn glass_surface<'a, M: 'a>(
    cfg: &ThemeConfig,
    variant: MaterialVariant,
    padding: f32,
    content: impl Into<Element<'a, M>>,
) -> Element<'a, M> {
    let cfg_copy = *cfg;
    container(content)
        .width(Length::Fill)
        .padding(Padding::from(padding))
        .style(move |_| material_style(&cfg_copy, variant))
        .into()
}

pub fn card<'a, M: 'a>(cfg: &ThemeConfig, content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    glass_surface(
        cfg,
        MaterialVariant::ContentSurface,
        cfg.density.card_padding(),
        content,
    )
}

pub fn elevated_card<'a, M: 'a>(
    cfg: &ThemeConfig,
    content: impl Into<Element<'a, M>>,
) -> Element<'a, M> {
    glass_surface(
        cfg,
        MaterialVariant::ElevatedCard,
        cfg.density.card_padding(),
        content,
    )
}

pub fn interactive_card<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    selected: bool,
    content: impl Into<Element<'a, M>>,
    on_press: M,
) -> Element<'a, M> {
    let c = cfg.colors();
    let pad = cfg.density.card_padding();
    button(
        container(content)
            .width(Length::Fill)
            .padding(Padding::from(pad)),
    )
    .width(Length::Fill)
    .padding(Padding::from(0.0))
    .style(move |_, status| {
        let bg = if selected {
            c.surface_selected
        } else if matches!(status, button::Status::Hovered) {
            c.surface_elevated
        } else {
            c.surface
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: c.text_primary,
            border: Border {
                color: if selected {
                    c.accent
                } else if matches!(status, button::Status::Hovered) {
                    c.border_strong
                } else {
                    c.border_subtle
                },
                width: borders::HAIRLINE,
                radius: radius::LARGE.into(),
            },
            ..button::Style::default()
        }
    })
    .on_press(on_press)
    .into()
}

pub fn divider<'a, M: 'a>(cfg: &ThemeConfig) -> Element<'a, M> {
    let c = cfg.colors();
    container(Space::new().width(Length::Fill).height(Length::Fixed(1.0)))
        .style(move |_| container::Style {
            background: Some(Background::Color(c.border_subtle)),
            ..container::Style::default()
        })
        .into()
}

pub fn expandable_section<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    title: &'a str,
    expanded: bool,
    on_toggle: M,
    body: impl Into<Element<'a, M>>,
) -> Element<'a, M> {
    let c = cfg.colors();
    let spec = TypographyRole::CardTitle.spec();
    let header = button(
        row![
            text(title)
                .font(inter(spec.weight))
                .size(cfg.scaled_font(spec.size))
                .color(c.text_primary)
                .width(Length::Fill),
            icon_sized(
                if expanded {
                    Icon::ChevronUp
                } else {
                    Icon::ChevronDown
                },
                16.0,
                c.text_secondary,
            ),
        ]
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding(Padding::from([spacing::SM, spacing::MD]))
    .style(move |_, status| button::Style {
        background: Some(Background::Color(
            if matches!(status, button::Status::Hovered) {
                c.surface_interactive
            } else {
                iced::Color::TRANSPARENT
            },
        )),
        border: Border {
            radius: radius::MEDIUM.into(),
            ..Border::default()
        },
        ..button::Style::default()
    })
    .on_press(on_toggle);

    let mut col = column![header].spacing(spacing::SM);
    if expanded {
        col = col.push(container(body).padding(Padding {
            top: 0.0,
            right: spacing::MD,
            bottom: spacing::MD,
            left: spacing::MD,
        }));
    }
    card(cfg, col)
}
