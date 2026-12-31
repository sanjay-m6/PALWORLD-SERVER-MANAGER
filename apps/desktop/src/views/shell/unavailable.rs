//! Reusable, honest surface for future-release modules registered in the shell.

use iced::widget::{column, container, row, text, Space};
use iced::{Alignment, Background, Border, Element, Length, Padding};
use psm_theme::appearance::with_alpha;
use psm_theme::component_styles::button::ButtonVariant;
use psm_theme::typography::{inter, TypographyRole};
use psm_theme::{radius, spacing, ThemeConfig};
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::components::buttons::{ui_button, ButtonProps, ButtonSize};
use psm_ui::components::surfaces::card;

use crate::message::Message;
use crate::navigation::Route;
use crate::shell::ShellMessage;

pub fn view<'a>(
    cfg: &ThemeConfig,
    icon: Icon,
    title: &'static str,
    summary: &'static str,
    return_route: Route,
    return_label: &'static str,
) -> Element<'a, Message> {
    let c = cfg.colors();

    let badge = container(
        row![
            icon_sized(Icon::Clock, 12.0, c.accent),
            text("Upcoming release")
                .font(inter(iced::font::Weight::Medium))
                .size(cfg.scaled_font(11.0))
                .color(c.accent),
        ]
        .spacing(5.0)
        .align_y(Alignment::Center),
    )
    .padding(Padding::from([3.0, 9.0]))
    .style(move |_| container::Style {
        background: Some(Background::Color(with_alpha(c.accent, 0.14))),
        border: Border {
            color: with_alpha(c.accent, 0.35),
            width: 1.0,
            radius: radius::PILL.into(),
        },
        ..container::Style::default()
    });

    let body = column![
        container(icon_sized(icon, 28.0, c.accent))
            .width(Length::Fixed(60.0))
            .height(Length::Fixed(60.0))
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .style(move |_| container::Style {
                background: Some(Background::Color(with_alpha(c.accent, 0.12))),
                border: Border {
                    color: with_alpha(c.accent, 0.30),
                    width: 1.0,
                    radius: radius::LARGE.into(),
                },
                ..container::Style::default()
            }),
        badge,
        text(title)
            .font(inter(iced::font::Weight::Semibold))
            .size(cfg.scaled_font(TypographyRole::SectionTitle.spec().size))
            .color(c.text_primary),
        text("This feature is being prepared for a future release.")
            .font(inter(iced::font::Weight::Medium))
            .size(cfg.scaled_font(TypographyRole::Body.spec().size))
            .color(c.text_secondary),
        container(
            text(summary)
                .size(cfg.scaled_font(TypographyRole::BodySmall.spec().size))
                .color(c.text_muted),
        )
        .max_width(520.0),
        Space::new().height(spacing::XS),
        ui_button(
            cfg,
            ButtonProps::new(return_label)
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Small)
                .leading(Icon::ArrowLeft)
                .on_press(Message::Shell(ShellMessage::Navigate(return_route))),
        ),
    ]
    .spacing(spacing::MD)
    .align_x(Alignment::Center)
    .width(Length::Fill);

    card(
        cfg,
        container(body)
            .width(Length::Fill)
            .padding(Padding::from([spacing::XXXL, spacing::XL]))
            .align_x(Alignment::Center),
    )
}
