//! Four aligned overview statistic cards (`~112px` height) strictly grounded in real state.

use iced::widget::{button, column, container, row, text, Space};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding};
use psm_theme::appearance::with_alpha;
use psm_theme::typography::{inter, jetbrains_mono, TypographyRole};
use psm_theme::{borders, opacity, radius, spacing, MaterialVariant, ThemeConfig};
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::responsive::Breakpoint;

use crate::dashboard::config;
use crate::dashboard::filters::ServerFilter;
use crate::dashboard::DashboardMessage;
use crate::message::Message;
use crate::state::AppState;

pub fn view(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let stats = state.dashboard.overview_stats(&state.servers);
    let bp = state.shell.breakpoint;

    let total_sub = format!(
        "{} local · {} remote",
        stats.local_servers, stats.remote_servers
    );
    let running_sub = if stats.crashed_servers > 0 {
        format!(
            "{} stopped · {} trans. · {} crashed",
            stats.stopped_servers, stats.transitional_servers, stats.crashed_servers
        )
    } else {
        format!(
            "{} stopped · {} transitional",
            stats.stopped_servers, stats.transitional_servers
        )
    };

    let (players_value, players_sub) = match (stats.known_players, stats.known_capacity) {
        (Some(p), Some(cap)) if cap > 0 => {
            let cov = if stats.running_servers > stats.reporting_online_servers {
                format!(
                    "Cap {cap} · {}/{} online reporting",
                    stats.reporting_online_servers, stats.running_servers
                )
            } else {
                format!(
                    "Capacity {cap} · {} reporting",
                    stats.reporting_online_servers
                )
            };
            (p.to_string(), cov)
        }
        (Some(p), _) => (
            p.to_string(),
            format!(
                "{}/{} online reporting",
                stats.reporting_online_servers, stats.running_servers
            ),
        ),
        (None, _) if stats.running_servers == 0 => {
            ("—".to_string(), "No online servers reporting".to_string())
        }
        (None, _) => (
            "—".to_string(),
            format!("0/{} online reporting", stats.running_servers),
        ),
    };

    let ops_sub = if stats.active_operations == 0 {
        "No active jobs".to_string()
    } else {
        format!(
            "{} install · {} backup",
            stats.active_installs, stats.active_backups
        )
    };

    let cards = vec![
        stat_card(
            cfg,
            "Total Servers",
            stats.total_servers.to_string(),
            total_sub,
            Icon::Server,
            c.accent,
            Some(Message::Dashboard(DashboardMessage::SetFilter(
                ServerFilter::All,
            ))),
        ),
        stat_card(
            cfg,
            "Running Servers",
            stats.running_servers.to_string(),
            running_sub,
            Icon::Activity,
            if stats.crashed_servers > 0 {
                c.danger
            } else if stats.running_servers > 0 {
                c.success
            } else {
                c.text_muted
            },
            Some(Message::Dashboard(DashboardMessage::SetFilter(
                ServerFilter::Online,
            ))),
        ),
        stat_card(
            cfg,
            "Online Players",
            players_value,
            players_sub,
            Icon::Users,
            c.accent_secondary,
            None,
        ),
        stat_card(
            cfg,
            "Active Operations",
            stats.active_operations.to_string(),
            ops_sub,
            Icon::Layers,
            if stats.active_operations > 0 {
                c.information
            } else {
                c.text_muted
            },
            None,
        ),
    ];

    let cols = if bp == Breakpoint::Compact {
        if cfg.a11y.clamped_text_scale() >= 1.25 {
            1
        } else {
            2
        }
    } else {
        4
    };

    let mut grid = column![].spacing(config::CARD_GAP).width(Length::Fill);
    let mut iter = cards.into_iter();
    loop {
        let mut r = row![].spacing(config::CARD_GAP).width(Length::Fill);
        let mut count = 0usize;
        for _ in 0..cols {
            if let Some(item) = iter.next() {
                r = r.push(container(item).width(Length::FillPortion(1)));
                count += 1;
            } else if count > 0 {
                r = r.push(Space::new().width(Length::FillPortion(1)));
            }
        }
        if count == 0 {
            break;
        }
        grid = grid.push(r);
    }
    grid.into()
}

fn stat_card<'a>(
    cfg: &ThemeConfig,
    label: &'static str,
    value: String,
    sublabel: String,
    ic: Icon,
    accent: Color,
    on_press: Option<Message>,
) -> Element<'a, Message> {
    let c = cfg.colors();
    let cfg_copy = *cfg;

    let chip = container(icon_sized(ic, 15.0, accent))
        .width(Length::Fixed(30.0))
        .height(Length::Fixed(30.0))
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .style(move |_| container::Style {
            background: Some(Background::Color(with_alpha(accent, opacity::BADGE_FILL))),
            border: Border {
                color: with_alpha(accent, 0.34),
                width: borders::HAIRLINE,
                radius: radius::MEDIUM.into(),
            },
            ..container::Style::default()
        });

    let body = column![
        row![
            text(label)
                .font(inter(iced::font::Weight::Medium))
                .size(cfg.scaled_font(TypographyRole::Caption.spec().size))
                .color(c.text_secondary)
                .width(Length::Fill),
            chip,
        ]
        .align_y(Alignment::Center),
        text(value)
            .font(jetbrains_mono(iced::font::Weight::Semibold))
            .size(cfg.scaled_font(TypographyRole::Metric.spec().size))
            .color(c.text_primary),
        text(sublabel)
            .size(cfg.scaled_font(11.0))
            .color(c.text_muted),
    ]
    .spacing(4.0)
    .width(Length::Fill);

    let card_inner = container(body)
        .width(Length::Fill)
        .height(Length::Fixed(config::STAT_CARD_MIN_HEIGHT))
        .padding(Padding::from([14.0, spacing::LG]));

    if let Some(msg) = on_press {
        button(card_inner)
            .width(Length::Fill)
            .padding(0)
            .style(move |_, status| {
                let base = psm_theme::component_styles::surface::material_style(
                    &cfg_copy,
                    MaterialVariant::ContentSurface,
                );
                let bg = match status {
                    button::Status::Hovered => c.surface_elevated,
                    button::Status::Pressed => c.surface_selected,
                    _ => base
                        .background
                        .and_then(|b| match b {
                            Background::Color(col) => Some(col),
                            _ => None,
                        })
                        .unwrap_or(c.surface),
                };
                button::Style {
                    background: Some(Background::Color(bg)),
                    text_color: c.text_primary,
                    border: Border {
                        color: if matches!(status, button::Status::Hovered) {
                            with_alpha(accent, 0.5)
                        } else {
                            base.border.color
                        },
                        width: borders::HAIRLINE,
                        radius: radius::LARGE.into(),
                    },
                    shadow: base.shadow,
                    snap: true,
                }
            })
            .on_press(msg)
            .into()
    } else {
        card_inner
            .style(move |_| {
                psm_theme::component_styles::surface::material_style(
                    &cfg_copy,
                    MaterialVariant::ContentSurface,
                )
            })
            .into()
    }
}
