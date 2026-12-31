//! Premium interactive server card (`14px` radius, `104px` deterministic artwork header).

use iced::widget::{button, column, container, image, row, stack, text, tooltip, Space};
use iced::{Alignment, Background, Border, Color, ContentFit, Element, Length, Padding};
use psm_core::models::{Server, ServerStatus};
use psm_theme::appearance::with_alpha;
use psm_theme::component_styles::button::ButtonVariant;
use psm_theme::typography::{inter, jetbrains_mono};
use psm_theme::{borders, radius, spacing, MaterialVariant, ThemeConfig};
use psm_ui::assets::{cached_server_card_artwork, icon_sized, Icon};
use psm_ui::components::buttons::{icon_button, ui_button, ButtonProps, ButtonSize};
use psm_ui::components::data::{status_indicator, ServerVisualStatus};

use crate::dashboard::actions::PendingServerAction;
use crate::dashboard::config;
use crate::dashboard::health::{evaluate_server_health, HealthState};
use crate::dashboard::metrics::{
    format_connection_address, format_mib, format_uptime, ServerMetrics,
};
use crate::dashboard::DashboardMessage;
use crate::message::Message;
use crate::shell::routing::truncate_label;

pub fn view<'a>(
    cfg: &ThemeConfig,
    server: &'a Server,
    metrics: Option<&'a ServerMetrics>,
    pending: Option<PendingServerAction>,
    favorite: bool,
    installing: bool,
    allow_artwork: bool,
) -> Element<'a, Message> {
    let c = cfg.colors();
    let cfg_copy = *cfg;

    let visual_status = resolve_visual_status(&server.status, pending, installing);
    let (health, health_reason) = evaluate_server_health(server, metrics);

    // 1. Artwork header (`104px`) with deterministic local asset, scrim, status pill, and favorite star.
    let status_badge: Element<'a, Message> = if allow_artwork {
        let backing = with_alpha(c.background_secondary, 0.90);
        container(status_indicator(cfg, visual_status))
            .style(move |_| container::Style {
                background: Some(Background::Color(backing)),
                border: Border {
                    radius: radius::PILL.into(),
                    ..Border::default()
                },
                ..container::Style::default()
            })
            .into()
    } else {
        status_indicator(cfg, visual_status)
    };
    let top_badges = row![
        status_badge,
        Space::new().width(Length::Fill),
        tag_pill(
            cfg,
            if server.is_remote { "Remote" } else { "Local" },
            if server.is_remote {
                c.accent_secondary
            } else {
                c.text_secondary
            },
        ),
        favorite_btn(cfg, server.id, favorite),
    ]
    .spacing(spacing::XS)
    .align_y(Alignment::Center);

    let name_truncated = truncate_label(&server.name, 30);
    let name_text = text(name_truncated)
        .font(inter(iced::font::Weight::Semibold))
        .size(cfg.scaled_font(15.0))
        .wrapping(text::Wrapping::None)
        .color(if allow_artwork {
            Color::WHITE
        } else {
            c.text_primary
        });
    let name_el: Element<'a, Message> = if server.name.chars().count() > 30 {
        let cfg_tip = *cfg;
        tooltip(
            name_text,
            container(
                text(&server.name)
                    .size(cfg.scaled_font(11.0))
                    .color(c.text_primary),
            )
            .padding(Padding::from([4.0, 8.0]))
            .style(move |_| {
                psm_theme::component_styles::surface::material_style(
                    &cfg_tip,
                    MaterialVariant::TooltipSurface,
                )
            }),
            tooltip::Position::Top,
        )
        .into()
    } else {
        name_text.into()
    };

    let overlay_content = column![
        top_badges,
        Space::new().height(Length::Fill),
        row![
            name_el,
            Space::new().width(Length::Fill),
            tag_pill(cfg, &server.branch, c.accent),
        ]
        .spacing(spacing::XS)
        .align_y(Alignment::Center),
    ]
    .padding(Padding::from([10.0, 12.0]))
    .width(Length::Fill)
    .height(Length::Fixed(config::SERVER_CARD_ART_HEIGHT));

    let banner: Element<'a, Message> = if allow_artwork && !cfg.a11y.reduced_transparency {
        if let Some(handle) = cached_server_card_artwork(server.id) {
            stack![
                image(handle)
                    .width(Length::Fill)
                    .height(Length::Fixed(config::SERVER_CARD_ART_HEIGHT))
                    .content_fit(ContentFit::Cover),
                overlay_content,
            ]
            .width(Length::Fill)
            .height(Length::Fixed(config::SERVER_CARD_ART_HEIGHT))
            .into()
        } else {
            plain_banner(cfg, overlay_content)
        }
    } else {
        plain_banner(cfg, overlay_content)
    };

    // 2. Primary verified statistics (2×2 compact grid — unknown values stay "—").
    let players_text = match metrics.and_then(|m| m.players_online) {
        Some(p) => format!("{p} / {}", server.max_players),
        None if server.is_remote => "Not reported".to_string(),
        None => format!("— / {}", server.max_players),
    };
    let cpu_text = match metrics.and_then(|m| m.cpu_usage_pct) {
        Some(v) => format!("{v:.1}%"),
        None if server.is_remote => "Not reported".to_string(),
        None => "—".to_string(),
    };
    let ram_text = match metrics.and_then(|m| m.memory_mib) {
        Some(v) => format_mib(v),
        None if server.is_remote => "Not reported".to_string(),
        None => "—".to_string(),
    };
    let uptime_text = match metrics.and_then(|m| m.uptime_seconds) {
        Some(v) => format_uptime(v),
        None => "—".to_string(),
    };

    let stats_grid = column![
        row![
            metric_cell(cfg, Icon::Users, "Players", players_text),
            metric_cell(cfg, Icon::Cpu, "CPU", cpu_text),
        ]
        .spacing(spacing::SM),
        row![
            metric_cell(cfg, Icon::MemoryStick, "Memory", ram_text),
            metric_cell(cfg, Icon::Clock, "Uptime", uptime_text),
        ]
        .spacing(spacing::SM),
    ]
    .spacing(6.0);

    // 3. Optional evidence-based health warning line.
    let mut body = column![stats_grid].spacing(10.0).width(Length::Fill);
    if matches!(health, HealthState::Attention | HealthState::Critical) {
        if let Some(reason) = health_reason {
            let hc = if health == HealthState::Critical {
                c.danger
            } else {
                c.warning
            };
            body = body.push(
                container(
                    row![
                        icon_sized(Icon::AlertTriangle, 12.0, hc),
                        text(reason).size(cfg.scaled_font(11.0)).color(hc),
                    ]
                    .spacing(5.0)
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding(Padding::from([4.0, 8.0]))
                .style(move |_| container::Style {
                    background: Some(Background::Color(with_alpha(hc, 0.12))),
                    border: Border {
                        color: with_alpha(hc, 0.35),
                        width: 1.0,
                        radius: radius::SMALL.into(),
                    },
                    ..container::Style::default()
                }),
            );
        }
    }

    // 4. Safe connection address row (guards `0.0.0.0`, never exposes RCON passwords).
    let (addr_display, copyable) =
        format_connection_address(&server.host, server.ports.game_port, server.is_remote);
    let mut addr_row = row![
        icon_sized(Icon::Globe, 12.0, c.text_muted),
        text(addr_display.clone())
            .font(jetbrains_mono(iced::font::Weight::Normal))
            .size(cfg.scaled_font(11.0))
            .color(c.text_secondary)
            .width(Length::Fill),
    ]
    .spacing(6.0)
    .align_y(Alignment::Center);
    if copyable {
        addr_row = addr_row.push(icon_button(
            cfg,
            Icon::Copy,
            ButtonSize::Compact,
            "Copy game address",
            Some(Message::Dashboard(DashboardMessage::CopyConnectionAddress(
                addr_display,
            ))),
        ));
    }
    body = body.push(addr_row);

    // 5. Context-sensitive quick actions (nested buttons never trigger card open).
    let actions_row = build_actions(cfg, server, pending, installing);
    body = body.push(actions_row);

    let full_card = column![
        banner,
        container(body)
            .padding(Padding::from([12.0, 14.0]))
            .width(Length::Fill),
    ]
    .width(Length::Fill);

    let card_border = match health {
        HealthState::Critical => with_alpha(c.danger, 0.55),
        HealthState::Attention => with_alpha(c.warning, 0.48),
        _ => with_alpha(c.border_default, if c.is_dark() { 0.45 } else { 0.72 }),
    };

    button(full_card)
        .padding(0)
        .width(Length::Fill)
        .style(move |_, status| {
            let base = psm_theme::component_styles::surface::material_style(
                &cfg_copy,
                MaterialVariant::ContentSurface,
            );
            button::Style {
                background: base.background,
                text_color: c.text_primary,
                border: Border {
                    color: if matches!(status, button::Status::Hovered) {
                        with_alpha(c.accent, 0.55)
                    } else {
                        card_border
                    },
                    width: borders::HAIRLINE,
                    radius: config::SERVER_CARD_RADIUS.into(),
                },
                shadow: base.shadow,
                snap: true,
            }
        })
        .on_press(Message::Dashboard(DashboardMessage::OpenServer(server.id)))
        .into()
}

fn plain_banner<'a>(
    cfg: &ThemeConfig,
    overlay_content: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    let c = cfg.colors();
    container(overlay_content)
        .width(Length::Fill)
        .height(Length::Fixed(config::SERVER_CARD_ART_HEIGHT))
        .style(move |_| container::Style {
            background: Some(Background::Color(c.background_secondary)),
            border: Border {
                color: with_alpha(c.border_subtle, 0.6),
                width: 0.0,
                radius: iced::border::Radius {
                    top_left: config::SERVER_CARD_RADIUS,
                    top_right: config::SERVER_CARD_RADIUS,
                    bottom_right: 0.0,
                    bottom_left: 0.0,
                },
            },
            ..container::Style::default()
        })
        .into()
}

fn resolve_visual_status(
    status: &ServerStatus,
    pending: Option<PendingServerAction>,
    installing: bool,
) -> ServerVisualStatus {
    if installing {
        return ServerVisualStatus::Installing;
    }
    if let Some(p) = pending {
        return match p {
            PendingServerAction::Starting => ServerVisualStatus::Starting,
            PendingServerAction::Stopping => ServerVisualStatus::Stopping,
            PendingServerAction::Restarting => ServerVisualStatus::Restarting,
            PendingServerAction::Refreshing => ServerVisualStatus::Unknown,
        };
    }
    match status {
        ServerStatus::Running | ServerStatus::Online => ServerVisualStatus::Online,
        ServerStatus::Starting => ServerVisualStatus::Starting,
        ServerStatus::Stopping => ServerVisualStatus::Stopping,
        ServerStatus::Restarting => ServerVisualStatus::Restarting,
        ServerStatus::Updating => ServerVisualStatus::Updating,
        ServerStatus::Crashed => ServerVisualStatus::Crashed,
        ServerStatus::Stopped => ServerVisualStatus::Offline,
    }
}

fn metric_cell<'a>(
    cfg: &ThemeConfig,
    ic: Icon,
    label: &'static str,
    value: String,
) -> Element<'a, Message> {
    let c = cfg.colors();
    container(
        row![
            icon_sized(ic, 12.0, c.text_muted),
            column![
                text(label).size(cfg.scaled_font(9.5)).color(c.text_muted),
                text(value)
                    .font(jetbrains_mono(iced::font::Weight::Medium))
                    .size(cfg.scaled_font(11.5))
                    .color(c.text_primary),
            ]
            .spacing(0.0),
        ]
        .spacing(6.0)
        .align_y(Alignment::Center),
    )
    .width(Length::FillPortion(1))
    .padding(Padding::from([5.0, 8.0]))
    .style(move |_| container::Style {
        background: Some(Background::Color(with_alpha(c.background_secondary, 0.58))),
        border: Border {
            color: with_alpha(c.border_subtle, 0.55),
            width: 1.0,
            radius: radius::SMALL.into(),
        },
        ..container::Style::default()
    })
    .into()
}

fn tag_pill<'a>(cfg: &ThemeConfig, label: &'a str, fg: Color) -> Element<'a, Message> {
    let pill_bg = with_alpha(cfg.colors().background_secondary, 0.85);
    container(
        text(label)
            .font(jetbrains_mono(iced::font::Weight::Medium))
            .size(cfg.scaled_font(9.5))
            .color(fg),
    )
    .padding(Padding::from([2.0, 6.0]))
    .style(move |_| container::Style {
        background: Some(Background::Color(pill_bg)),
        border: Border {
            color: with_alpha(fg, 0.35),
            width: 1.0,
            radius: radius::PILL.into(),
        },
        ..container::Style::default()
    })
    .into()
}

fn favorite_btn<'a>(cfg: &ThemeConfig, server_id: i64, favorite: bool) -> Element<'a, Message> {
    let c = cfg.colors();
    let color = if favorite {
        c.warning
    } else {
        c.text_secondary
    };
    button(
        container(icon_sized(Icon::Sparkles, 12.0, color))
            .width(Length::Fixed(22.0))
            .height(Length::Fixed(22.0))
            .align_x(Alignment::Center)
            .align_y(Alignment::Center),
    )
    .padding(0)
    .style(move |_, status| button::Style {
        background: Some(Background::Color(with_alpha(
            c.background_secondary,
            if matches!(status, button::Status::Hovered) {
                0.95
            } else {
                0.78
            },
        ))),
        border: Border {
            color: if favorite {
                with_alpha(c.warning, 0.5)
            } else {
                with_alpha(c.border_default, 0.35)
            },
            width: 1.0,
            radius: radius::PILL.into(),
        },
        text_color: color,
        ..button::Style::default()
    })
    .on_press(Message::Dashboard(DashboardMessage::ToggleFavorite(
        server_id,
    )))
    .into()
}

fn build_actions<'a>(
    cfg: &ThemeConfig,
    server: &'a Server,
    pending: Option<PendingServerAction>,
    installing: bool,
) -> Element<'a, Message> {
    let mut r = row![].spacing(6.0).align_y(Alignment::Center);

    if server.is_remote {
        r = r.push(ui_button(
            cfg,
            ButtonProps::new("Managed remotely")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Compact)
                .tooltip("Remote server lifecycle controls are not supported locally"),
        ));
    } else if installing {
        r = r.push(ui_button(
            cfg,
            ButtonProps::new("Installing…")
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Compact)
                .loading(true),
        ));
    } else if let Some(p) = pending {
        r = r.push(ui_button(
            cfg,
            ButtonProps::new(p.label())
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Compact)
                .loading(true),
        ));
    } else {
        match server.status {
            ServerStatus::Stopped | ServerStatus::Crashed => {
                r = r.push(ui_button(
                    cfg,
                    ButtonProps::new("Start")
                        .variant(ButtonVariant::Success)
                        .size(ButtonSize::Compact)
                        .leading(Icon::Play)
                        .on_press(Message::Dashboard(DashboardMessage::RequestStart(
                            server.id,
                        ))),
                ));
            }
            ServerStatus::Running | ServerStatus::Online => {
                r = r.push(ui_button(
                    cfg,
                    ButtonProps::new("Stop")
                        .variant(ButtonVariant::Destructive)
                        .size(ButtonSize::Compact)
                        .leading(Icon::Square)
                        .on_press(Message::Dashboard(DashboardMessage::RequestStopConfirm(
                            server.id,
                        ))),
                ));
                r = r.push(ui_button(
                    cfg,
                    ButtonProps::new("Restart")
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Compact)
                        .leading(Icon::RotateCw)
                        .on_press(Message::Dashboard(DashboardMessage::RequestRestartConfirm(
                            server.id,
                        ))),
                ));
            }
            ServerStatus::Starting
            | ServerStatus::Stopping
            | ServerStatus::Restarting
            | ServerStatus::Updating => {
                r = r.push(ui_button(
                    cfg,
                    ButtonProps::new("Busy…")
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Compact)
                        .loading(true),
                ));
            }
        }
    }

    r = r.push(Space::new().width(Length::Fill));
    r = r.push(icon_button(
        cfg,
        Icon::RefreshCw,
        ButtonSize::Compact,
        "Refresh status",
        Some(Message::Dashboard(DashboardMessage::RefreshSingleServer(
            server.id,
        ))),
    ));
    r = r.push(icon_button(
        cfg,
        Icon::Ellipsis,
        ButtonSize::Compact,
        "More server actions",
        Some(Message::Dashboard(DashboardMessage::ToggleContextMenu(
            Some(server.id),
        ))),
    ));

    r.into()
}
