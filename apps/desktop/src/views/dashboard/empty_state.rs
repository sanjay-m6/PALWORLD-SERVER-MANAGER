//! Honest empty, no-match, loading-skeleton, and error recovery states for the Dashboard.

use iced::widget::{column, container, image, row, text};
use iced::{Alignment, Background, Border, Element, Length, Padding};
use psm_theme::appearance::with_alpha;
use psm_theme::component_styles::button::ButtonVariant;
use psm_theme::typography::{inter, TypographyRole};
use psm_theme::{radius, spacing, ThemeConfig};
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::components::buttons::{ui_button, ButtonProps, ButtonSize};
use psm_ui::components::feedback::{error_state_panel, skeleton_card};
use psm_ui::components::surfaces::card;

use crate::dashboard::config;
use crate::dashboard::DashboardMessage;
use crate::main_logo_handle;
use crate::message::Message;
use crate::navigation::Route;
use crate::shell::ShellMessage;

pub fn fresh_empty_state<'a>(cfg: &ThemeConfig) -> Element<'a, Message> {
    let c = cfg.colors();
    card(
        cfg,
        container(
            column![
                image(main_logo_handle()).width(56).height(56),
                text("Your server workspace is ready")
                    .font(inter(iced::font::Weight::Semibold))
                    .size(cfg.scaled_font(TypographyRole::SectionTitle.spec().size))
                    .color(c.text_primary),
                text("Create or import a Palworld server to begin managing it here.")
                    .size(cfg.scaled_font(TypographyRole::BodySmall.spec().size))
                    .color(c.text_secondary),
                container(
                    row![
                        icon_sized(Icon::Info, 13.0, c.accent),
                        text("Create a new server metadata profile, import an existing PalServer folder read-only, or connect a remote node.")
                            .size(cfg.scaled_font(11.5))
                            .color(c.text_secondary),
                    ]
                    .spacing(6.0)
                    .align_y(Alignment::Center),
                )
                .padding(Padding::from([6.0, 12.0]))
                .style(move |_| container::Style {
                    background: Some(Background::Color(with_alpha(c.accent, 0.1))),
                    border: Border {
                        color: with_alpha(c.accent, 0.3),
                        width: 1.0,
                        radius: radius::PILL.into(),
                    },
                    ..container::Style::default()
                }),
                row![
                    ui_button(
                        cfg,
                        ButtonProps::new("Create Server")
                            .variant(ButtonVariant::Primary)
                            .size(ButtonSize::Small)
                            .leading(Icon::Plus)
                            .on_press(Message::Shell(ShellMessage::Navigate(
                                Route::CreateServer,
                            ))),
                    ),
                    ui_button(
                        cfg,
                        ButtonProps::new("Open Servers List")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Small)
                            .leading(Icon::Server)
                            .on_press(Message::Shell(ShellMessage::Navigate(Route::Servers))),
                    ),
                ]
                .spacing(spacing::SM),
            ]
            .spacing(spacing::MD)
            .align_x(Alignment::Center),
        )
        .width(Length::Fill)
        .padding(Padding::from([28.0, spacing::LG]))
        .align_x(Alignment::Center),
    )
}

pub fn no_matching_servers<'a>(cfg: &ThemeConfig, query: &'a str) -> Element<'a, Message> {
    let c = cfg.colors();
    let sub = if query.trim().is_empty() {
        "No registered servers match the selected filter.".to_string()
    } else {
        format!("No registered servers match \"{query}\" with the active filters.")
    };
    card(
        cfg,
        container(
            column![
                icon_sized(Icon::Search, 24.0, c.text_muted),
                text("No matching servers")
                    .font(inter(iced::font::Weight::Semibold))
                    .size(cfg.scaled_font(TypographyRole::CardTitle.spec().size))
                    .color(c.text_primary),
                text(sub)
                    .size(cfg.scaled_font(12.0))
                    .color(c.text_secondary),
                ui_button(
                    cfg,
                    ButtonProps::new("Clear filters")
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Small)
                        .on_press(Message::Dashboard(DashboardMessage::ResetFilters)),
                ),
            ]
            .spacing(spacing::SM)
            .align_x(Alignment::Center),
        )
        .width(Length::Fill)
        .padding(Padding::from(spacing::XL))
        .align_x(Alignment::Center),
    )
}

pub fn loading_state<'a>(cfg: &ThemeConfig) -> Element<'a, Message> {
    row![
        container(skeleton_card(cfg, 0.35)).width(Length::FillPortion(1)),
        container(skeleton_card(cfg, 0.55)).width(Length::FillPortion(1)),
        container(skeleton_card(cfg, 0.75)).width(Length::FillPortion(1)),
    ]
    .spacing(config::CARD_GAP)
    .width(Length::Fill)
    .into()
}

pub fn error_state<'a>(cfg: &ThemeConfig, err: &'a str) -> Element<'a, Message> {
    error_state_panel(
        cfg,
        "Dashboard data unavailable",
        err,
        Some(Message::RetryInit),
    )
}
