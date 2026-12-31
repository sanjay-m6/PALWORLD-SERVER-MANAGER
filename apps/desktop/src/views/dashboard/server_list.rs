//! Paginated compact server table view (`25` rows/page) for large inventories (100–250 servers).

use iced::widget::{button, column, container, row, text, Space};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding};
use psm_core::models::{Server, ServerStatus};
use psm_theme::appearance::with_alpha;
use psm_theme::component_styles::button::ButtonVariant;
use psm_theme::typography::{inter, jetbrains_mono};
use psm_theme::{borders, radius, spacing, MaterialVariant, ThemeConfig};
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::components::buttons::{icon_button, ui_button, ButtonProps, ButtonSize};
use psm_ui::components::data::{pagination, status_indicator, ServerVisualStatus};

use crate::dashboard::actions::PendingServerAction;
use crate::dashboard::filters::ServerSort;
use crate::dashboard::metrics::{format_mib, format_uptime, ServerMetrics};
use crate::dashboard::DashboardMessage;
use crate::message::Message;
use crate::shell::routing::truncate_label;
use crate::state::AppState;

pub const LIST_PAGE_SIZE: usize = 25;

pub fn view<'a>(state: &'a AppState, visible_ids: &[i64]) -> Element<'a, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let cfg_copy = *cfg;
    let dash = &state.dashboard;

    let total_pages = visible_ids.len().div_ceil(LIST_PAGE_SIZE).max(1);
    let page = dash.list_page.min(total_pages - 1);
    let start = page * LIST_PAGE_SIZE;
    let end = (start + LIST_PAGE_SIZE).min(visible_ids.len());
    let slice = &visible_ids[start..end];

    let header = container(
        row![
            sort_header(
                cfg,
                "Server",
                3,
                Some(ServerSort::Name),
                dash.sort,
                dash.sort_desc
            ),
            sort_header(
                cfg,
                "Status",
                2,
                Some(ServerSort::Status),
                dash.sort,
                dash.sort_desc
            ),
            sort_header(
                cfg,
                "Players",
                1,
                Some(ServerSort::Players),
                dash.sort,
                dash.sort_desc
            ),
            sort_header(
                cfg,
                "CPU",
                1,
                Some(ServerSort::Cpu),
                dash.sort,
                dash.sort_desc
            ),
            sort_header(
                cfg,
                "Memory",
                1,
                Some(ServerSort::Memory),
                dash.sort,
                dash.sort_desc
            ),
            sort_header(
                cfg,
                "Uptime",
                1,
                Some(ServerSort::Uptime),
                dash.sort,
                dash.sort_desc
            ),
            sort_header(cfg, "Branch", 1, None, dash.sort, dash.sort_desc),
            container(
                text("Actions")
                    .font(inter(iced::font::Weight::Semibold))
                    .size(cfg.scaled_font(11.0))
                    .color(c.text_secondary),
            )
            .width(Length::Fixed(146.0))
            .align_x(Alignment::End),
        ]
        .spacing(spacing::SM)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding(Padding::from([8.0, 12.0]))
    .style(move |_| container::Style {
        background: Some(Background::Color(with_alpha(c.background_secondary, 0.9))),
        border: Border {
            color: with_alpha(c.border_subtle, 0.8),
            width: borders::HAIRLINE,
            radius: radius::SMALL.into(),
        },
        ..container::Style::default()
    });

    let mut rows = column![].spacing(2.0).width(Length::Fill);
    let row_h = dash.prefs.density.row_height().max(42.0);
    for &id in slice {
        let Some(srv) = state.servers.iter().find(|s| s.id == id) else {
            continue;
        };
        let metrics = dash.server_metrics.get(&id);
        let pending = dash.pending_actions.get(id);
        let installing = dash
            .active_installs
            .get(&id)
            .is_some_and(|i| i.is_installing);
        let fav = dash.prefs.favorites.contains(&id);
        rows = rows.push(table_row(
            cfg, srv, metrics, pending, installing, fav, row_h,
        ));
    }

    let mut card_col = column![header, rows].spacing(4.0).width(Length::Fill);
    if total_pages > 1 {
        card_col = card_col.push(
            container(
                row![
                    text(format!(
                        "Showing {}–{} of {} servers",
                        start + 1,
                        end,
                        visible_ids.len()
                    ))
                    .size(cfg.scaled_font(11.5))
                    .color(c.text_muted),
                    Space::new().width(Length::Fill),
                    pagination(cfg, page, total_pages, |p| {
                        Message::Dashboard(DashboardMessage::ListPageChanged(p))
                    }),
                ]
                .align_y(Alignment::Center)
                .width(Length::Fill),
            )
            .padding(Padding::from([6.0, 4.0])),
        );
    }

    container(card_col)
        .width(Length::Fill)
        .padding(Padding::from(spacing::SM))
        .style(move |_| {
            psm_theme::component_styles::surface::material_style(
                &cfg_copy,
                MaterialVariant::ContentSurface,
            )
        })
        .into()
}

fn sort_header<'a>(
    cfg: &ThemeConfig,
    label: &'static str,
    portion: u16,
    sort_key: Option<ServerSort>,
    active_sort: ServerSort,
    sort_desc: bool,
) -> Element<'a, Message> {
    let c = cfg.colors();
    let active = sort_key.is_some_and(|k| k == active_sort);
    let mut inner = row![text(label)
        .font(inter(iced::font::Weight::Semibold))
        .size(cfg.scaled_font(11.0))
        .color(if active { c.accent } else { c.text_secondary })]
    .spacing(4.0)
    .align_y(Alignment::Center);

    if sort_key.is_some() {
        let ic = if active {
            if sort_desc {
                Icon::ArrowDown
            } else {
                Icon::ArrowUp
            }
        } else {
            Icon::ArrowUpDown
        };
        inner = inner.push(icon_sized(
            ic,
            11.0,
            if active { c.accent } else { c.text_muted },
        ));
    }

    let cell: Element<'a, Message> = if let Some(key) = sort_key {
        button(inner)
            .padding(Padding::from([2.0, 4.0]))
            .style(move |_, status| button::Style {
                background: Some(Background::Color(match status {
                    button::Status::Hovered => with_alpha(c.surface_interactive, 0.7),
                    _ => Color::TRANSPARENT,
                })),
                border: Border {
                    radius: radius::SMALL.into(),
                    ..Border::default()
                },
                text_color: if active { c.accent } else { c.text_secondary },
                ..button::Style::default()
            })
            .on_press(Message::Dashboard(DashboardMessage::SetSort(key)))
            .into()
    } else {
        container(inner).padding(Padding::from([2.0, 4.0])).into()
    };

    container(cell).width(Length::FillPortion(portion)).into()
}

fn table_row<'a>(
    cfg: &ThemeConfig,
    server: &'a Server,
    metrics: Option<&'a ServerMetrics>,
    pending: Option<PendingServerAction>,
    installing: bool,
    favorite: bool,
    row_h: f32,
) -> Element<'a, Message> {
    let c = cfg.colors();
    let visual = if installing {
        ServerVisualStatus::Installing
    } else if let Some(p) = pending {
        match p {
            PendingServerAction::Starting => ServerVisualStatus::Starting,
            PendingServerAction::Stopping => ServerVisualStatus::Stopping,
            PendingServerAction::Restarting => ServerVisualStatus::Restarting,
            PendingServerAction::Refreshing => ServerVisualStatus::Unknown,
        }
    } else {
        match server.status {
            ServerStatus::Running | ServerStatus::Online => ServerVisualStatus::Online,
            ServerStatus::Starting => ServerVisualStatus::Starting,
            ServerStatus::Stopping => ServerVisualStatus::Stopping,
            ServerStatus::Restarting => ServerVisualStatus::Restarting,
            ServerStatus::Updating => ServerVisualStatus::Updating,
            ServerStatus::Crashed => ServerVisualStatus::Crashed,
            ServerStatus::Stopped => ServerVisualStatus::Offline,
        }
    };

    let players = match metrics.and_then(|m| m.players_online) {
        Some(p) => format!("{p}/{}", server.max_players),
        None if server.is_remote => "N/R".to_string(),
        None => format!("—/{}", server.max_players),
    };
    let cpu = match metrics.and_then(|m| m.cpu_usage_pct) {
        Some(v) => format!("{v:.1}%"),
        None if server.is_remote => "N/R".to_string(),
        None => "—".to_string(),
    };
    let ram = match metrics.and_then(|m| m.memory_mib) {
        Some(v) => format_mib(v),
        None if server.is_remote => "N/R".to_string(),
        None => "—".to_string(),
    };
    let uptime = match metrics.and_then(|m| m.uptime_seconds) {
        Some(v) => format_uptime(v),
        None => "—".to_string(),
    };

    let name_col = row![
        icon_sized(
            if favorite {
                Icon::Sparkles
            } else {
                Icon::Server
            },
            13.0,
            if favorite { c.warning } else { c.text_muted },
        ),
        column![
            text(truncate_label(&server.name, 28))
                .font(inter(iced::font::Weight::Medium))
                .size(cfg.scaled_font(12.5))
                .color(c.text_primary)
                .wrapping(text::Wrapping::None),
            text(if server.is_remote { "Remote" } else { "Local" })
                .size(cfg.scaled_font(10.0))
                .color(c.text_muted),
        ]
        .spacing(0.0),
    ]
    .spacing(8.0)
    .align_y(Alignment::Center);

    let mut actions = row![].spacing(4.0).align_y(Alignment::Center);
    if !server.is_remote && !installing && pending.is_none() {
        match server.status {
            ServerStatus::Stopped | ServerStatus::Crashed => {
                actions = actions.push(ui_button(
                    cfg,
                    ButtonProps::new("Start")
                        .variant(ButtonVariant::Success)
                        .size(ButtonSize::Compact)
                        .on_press(Message::Dashboard(DashboardMessage::RequestStart(
                            server.id,
                        ))),
                ));
            }
            ServerStatus::Running | ServerStatus::Online => {
                actions = actions.push(ui_button(
                    cfg,
                    ButtonProps::new("Stop")
                        .variant(ButtonVariant::Destructive)
                        .size(ButtonSize::Compact)
                        .on_press(Message::Dashboard(DashboardMessage::RequestStopConfirm(
                            server.id,
                        ))),
                ));
            }
            _ => {}
        }
    }
    actions = actions.push(icon_button(
        cfg,
        Icon::RefreshCw,
        ButtonSize::Compact,
        "Refresh status",
        Some(Message::Dashboard(DashboardMessage::RefreshSingleServer(
            server.id,
        ))),
    ));
    actions = actions.push(icon_button(
        cfg,
        Icon::Ellipsis,
        ButtonSize::Compact,
        "More server actions",
        Some(Message::Dashboard(DashboardMessage::ToggleContextMenu(
            Some(server.id),
        ))),
    ));

    let content = row![
        container(name_col).width(Length::FillPortion(3)),
        container(status_indicator(cfg, visual)).width(Length::FillPortion(2)),
        mono_cell(cfg, players, 1),
        mono_cell(cfg, cpu, 1),
        mono_cell(cfg, ram, 1),
        mono_cell(cfg, uptime, 1),
        container(
            text(&server.branch)
                .font(jetbrains_mono(iced::font::Weight::Normal))
                .size(cfg.scaled_font(11.0))
                .color(c.text_secondary),
        )
        .width(Length::FillPortion(1)),
        container(actions)
            .width(Length::Fixed(146.0))
            .align_x(Alignment::End),
    ]
    .spacing(spacing::SM)
    .align_y(Alignment::Center);

    button(
        container(content)
            .width(Length::Fill)
            .height(Length::Fixed(row_h))
            .padding(Padding::from([0.0, 10.0]))
            .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding(0)
    .style(move |_, status| button::Style {
        background: Some(Background::Color(match status {
            button::Status::Hovered => with_alpha(c.surface_interactive, 0.72),
            button::Status::Pressed => c.surface_selected,
            _ => Color::TRANSPARENT,
        })),
        border: Border {
            color: with_alpha(c.border_subtle, 0.35),
            width: 0.0,
            radius: radius::SMALL.into(),
        },
        text_color: c.text_primary,
        ..button::Style::default()
    })
    .on_press(Message::Dashboard(DashboardMessage::OpenServer(server.id)))
    .into()
}

fn mono_cell<'a>(cfg: &ThemeConfig, value: String, portion: u16) -> Element<'a, Message> {
    let c = cfg.colors();
    container(
        text(value)
            .font(jetbrains_mono(iced::font::Weight::Normal))
            .size(cfg.scaled_font(11.5))
            .color(c.text_primary),
    )
    .width(Length::FillPortion(portion))
    .into()
}
