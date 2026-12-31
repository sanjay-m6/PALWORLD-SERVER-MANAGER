//! Solid (`a = 1.0`) elevated Dashboard overlays: lifecycle confirmation dialogs,
//! safe server context menu, and presentation preferences popover.

use iced::widget::{button, column, container, mouse_area, opaque, row, text, Space};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding};
use psm_core::models::ServerStatus;
use psm_theme::appearance::with_alpha;
use psm_theme::component_styles::button::ButtonVariant;
use psm_theme::typography::{inter, TypographyRole};
use psm_theme::{radius, spacing, Density, MaterialVariant, ThemeConfig};
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::components::buttons::{icon_button, ui_button, ButtonProps, ButtonSize};

use crate::dashboard::actions::ConfirmServerDialog;
use crate::dashboard::filters::{DashboardLayout, ServerSort};
use crate::dashboard::metrics::ChartTimeRange;
use crate::dashboard::DashboardMessage;
use crate::message::Message;
use crate::shell::metrics;
use crate::state::AppState;

/// Renders the highest-priority open Dashboard overlay above the workspace chrome.
/// Uses solid `a = 1.0` elevated backgrounds to prevent WGPU linear-sRGB alpha ghosting.
pub fn view(state: &AppState) -> Option<Element<'_, Message>> {
    if let Some(ref dialog) = state.dashboard.confirm_dialog {
        return Some(confirm_dialog_overlay(&state.theme, dialog));
    }
    if let Some(server_id) = state.dashboard.context_menu_server_id {
        return Some(context_menu_overlay(state, server_id));
    }
    if state.dashboard.preferences_open {
        return Some(preferences_overlay(state));
    }
    None
}

fn confirm_dialog_overlay<'a>(
    cfg: &ThemeConfig,
    dialog: &'a ConfirmServerDialog,
) -> Element<'a, Message> {
    let c = cfg.colors();
    let cfg_copy = *cfg;

    let (title, body_line, players_note, cta_label, cta_variant, ic, accent) = match dialog {
        ConfirmServerDialog::Stop {
            server_name,
            known_players,
            ..
        } => (
            format!("Stop \"{server_name}\"?"),
            "The server will be stopped gracefully using the manager's shutdown workflow.",
            match known_players {
                Some(p) if *p > 0 => Some(format!(
                    "{p} connected player(s) may be disconnected when shutdown completes."
                )),
                Some(_) => Some("No connected players are currently reported.".to_string()),
                None => Some(
                    "Connected players may be disconnected if the server is occupied.".to_string(),
                ),
            },
            "Stop Server",
            ButtonVariant::Destructive,
            Icon::Square,
            c.danger,
        ),
        ConfirmServerDialog::Restart {
            server_name,
            known_players,
            ..
        } => (
            format!("Restart \"{server_name}\"?"),
            "The server will save, shut down gracefully, and start back up automatically.",
            match known_players {
                Some(p) if *p > 0 => Some(format!(
                    "{p} connected player(s) will be temporarily disconnected during restart."
                )),
                _ => Some("Players will be unable to connect briefly during restart.".to_string()),
            },
            "Restart Server",
            ButtonVariant::Primary,
            Icon::RotateCw,
            c.warning,
        ),
    };

    let mut content = column![
        row![
            container(icon_sized(ic, 18.0, accent))
                .width(Length::Fixed(34.0))
                .height(Length::Fixed(34.0))
                .align_x(Alignment::Center)
                .align_y(Alignment::Center)
                .style(move |_| container::Style {
                    background: Some(Background::Color(with_alpha(accent, 0.16))),
                    border: Border {
                        color: with_alpha(accent, 0.4),
                        width: 1.0,
                        radius: radius::MEDIUM.into(),
                    },
                    ..container::Style::default()
                }),
            text(title)
                .font(inter(iced::font::Weight::Semibold))
                .size(cfg.scaled_font(TypographyRole::CardTitle.spec().size))
                .color(c.text_primary)
                .width(Length::Fill),
            icon_button(
                cfg,
                Icon::X,
                ButtonSize::Compact,
                "Cancel (Escape)",
                Some(Message::Dashboard(DashboardMessage::CancelConfirmDialog)),
            ),
        ]
        .spacing(spacing::SM)
        .align_y(Alignment::Center),
        text(body_line)
            .size(cfg.scaled_font(12.5))
            .color(c.text_secondary),
    ]
    .spacing(spacing::MD);

    if let Some(note) = players_note {
        content = content.push(
            container(
                row![
                    icon_sized(Icon::AlertTriangle, 13.0, accent),
                    text(note).size(cfg.scaled_font(12.0)).color(c.text_primary),
                ]
                .spacing(6.0)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding(Padding::from([8.0, 10.0]))
            .style(move |_| container::Style {
                background: Some(Background::Color(with_alpha(accent, 0.1))),
                border: Border {
                    color: with_alpha(accent, 0.35),
                    width: 1.0,
                    radius: radius::SMALL.into(),
                },
                ..container::Style::default()
            }),
        );
    }

    content = content.push(
        row![
            Space::new().width(Length::Fill),
            ui_button(
                cfg,
                ButtonProps::new("Cancel")
                    .variant(ButtonVariant::Secondary)
                    .size(ButtonSize::Small)
                    .on_press(Message::Dashboard(DashboardMessage::CancelConfirmDialog)),
            ),
            ui_button(
                cfg,
                ButtonProps::new(cta_label)
                    .variant(cta_variant)
                    .size(ButtonSize::Small)
                    .leading(ic)
                    .on_press(Message::Dashboard(DashboardMessage::ConfirmDialogProceed)),
            ),
        ]
        .spacing(spacing::SM)
        .align_y(Alignment::Center),
    );

    let panel = container(content)
        .width(Length::Fixed(460.0))
        .padding(Padding::from(spacing::XL))
        .style(move |_| {
            let mut s = psm_theme::component_styles::surface::material_style(
                &cfg_copy,
                MaterialVariant::ModalGlass,
            );
            s.background = Some(Background::Color(Color {
                a: 1.0,
                ..cfg_copy.colors().surface_elevated
            }));
            s.border = Border {
                color: with_alpha(c.border_strong, 0.8),
                width: 1.0,
                radius: radius::LARGE.into(),
            };
            s
        });

    mouse_area(
        container(opaque(panel))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .style(move |_| container::Style {
                background: Some(Background::Color(with_alpha(c.overlay_scrim, 0.62))),
                ..container::Style::default()
            }),
    )
    .on_press(Message::Dashboard(DashboardMessage::CancelConfirmDialog))
    .into()
}

fn context_menu_overlay<'a>(state: &'a AppState, server_id: i64) -> Element<'a, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let cfg_copy = *cfg;
    let Some(srv) = state.servers.iter().find(|s| s.id == server_id) else {
        return Space::new().into();
    };
    let fav = state.dashboard.prefs.favorites.contains(&server_id);
    let busy = state.dashboard.pending_actions.get(server_id).is_some()
        || state
            .dashboard
            .active_installs
            .get(&server_id)
            .is_some_and(|i| i.is_installing);

    let mut menu = column![
        container(
            column![
                text(&srv.name)
                    .font(inter(iced::font::Weight::Semibold))
                    .size(cfg.scaled_font(12.5))
                    .color(c.text_primary),
                text(format!("ID {server_id} · {}", srv.branch))
                    .size(cfg.scaled_font(10.5))
                    .color(c.text_muted),
            ]
            .spacing(1.0),
        )
        .padding(Padding::from([6.0, 10.0])),
        divider(c.border_subtle),
        menu_item(
            cfg,
            Icon::Server,
            "Open server details",
            false,
            Message::Dashboard(DashboardMessage::OpenServer(server_id)),
        ),
        menu_item(
            cfg,
            Icon::RefreshCw,
            "Refresh status",
            false,
            Message::Dashboard(DashboardMessage::RefreshSingleServer(server_id)),
        ),
        menu_item(
            cfg,
            Icon::Sparkles,
            if fav {
                "Remove from favorites"
            } else {
                "Add to favorites"
            },
            fav,
            Message::Dashboard(DashboardMessage::ToggleFavorite(server_id)),
        ),
    ]
    .spacing(2.0);

    if !srv.is_remote {
        menu = menu.push(menu_item(
            cfg,
            Icon::FolderOpen,
            "Open server folder",
            false,
            Message::Dashboard(DashboardMessage::OpenServerFolder(server_id)),
        ));
    }

    if !srv.is_remote && !busy {
        menu = menu.push(divider(c.border_subtle));
        match srv.status {
            ServerStatus::Stopped | ServerStatus::Crashed => {
                menu = menu.push(menu_item(
                    cfg,
                    Icon::Play,
                    "Start server",
                    false,
                    Message::Dashboard(DashboardMessage::RequestStart(server_id)),
                ));
            }
            ServerStatus::Running | ServerStatus::Online => {
                menu = menu.push(menu_item(
                    cfg,
                    Icon::RotateCw,
                    "Restart server…",
                    false,
                    Message::Dashboard(DashboardMessage::RequestRestartConfirm(server_id)),
                ));
                menu = menu.push(menu_item(
                    cfg,
                    Icon::Square,
                    "Stop server…",
                    false,
                    Message::Dashboard(DashboardMessage::RequestStopConfirm(server_id)),
                ));
            }
            _ => {}
        }
    }

    let panel = container(menu)
        .width(Length::Fixed(248.0))
        .padding(Padding::from(spacing::XS))
        .style(move |_| {
            let mut s = psm_theme::component_styles::surface::material_style(
                &cfg_copy,
                MaterialVariant::DropdownGlass,
            );
            s.background = Some(Background::Color(Color {
                a: 1.0,
                ..cfg_copy.colors().surface_elevated
            }));
            s.border = Border {
                color: with_alpha(c.border_strong, 0.72),
                width: 1.0,
                radius: radius::MEDIUM.into(),
            };
            s
        });

    mouse_area(
        container(opaque(panel))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .style(move |_| container::Style {
                background: Some(Background::Color(with_alpha(c.overlay_scrim, 0.35))),
                ..container::Style::default()
            }),
    )
    .on_press(Message::Dashboard(DashboardMessage::ClosePopovers))
    .into()
}

fn preferences_overlay(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let cfg_copy = *cfg;
    let p = &state.dashboard.prefs;

    let top_inset = if state.shell.decorations.uses_custom_title_bar() {
        metrics::TITLE_BAR_HEIGHT + metrics::TOOLBAR_HEIGHT + 6.0
    } else {
        metrics::TOOLBAR_HEIGHT + 6.0
    };

    let layout_row = row![
        text("Layout")
            .size(cfg.scaled_font(12.0))
            .color(c.text_secondary)
            .width(Length::Fill),
        chip_btn(
            cfg,
            "Grid",
            p.layout == DashboardLayout::Grid,
            Message::Dashboard(DashboardMessage::SetLayout(DashboardLayout::Grid)),
        ),
        chip_btn(
            cfg,
            "List",
            p.layout == DashboardLayout::List,
            Message::Dashboard(DashboardMessage::SetLayout(DashboardLayout::List)),
        ),
    ]
    .spacing(6.0)
    .align_y(Alignment::Center);

    let density_row = row![
        text("Density")
            .size(cfg.scaled_font(12.0))
            .color(c.text_secondary)
            .width(Length::Fill),
        chip_btn(
            cfg,
            "Comfortable",
            p.density == Density::Comfortable,
            Message::Dashboard(DashboardMessage::SetDensity(Density::Comfortable)),
        ),
        chip_btn(
            cfg,
            "Compact",
            p.density == Density::Compact,
            Message::Dashboard(DashboardMessage::SetDensity(Density::Compact)),
        ),
    ]
    .spacing(6.0)
    .align_y(Alignment::Center);

    let range_row = row![
        text("Chart window")
            .size(cfg.scaled_font(12.0))
            .color(c.text_secondary)
            .width(Length::Fill),
        row(ChartTimeRange::ALL.iter().map(|&r| {
            chip_btn(
                cfg,
                r.label(),
                p.chart_range == r,
                Message::Dashboard(DashboardMessage::SetChartRange(r)),
            )
        }))
        .spacing(4.0),
    ]
    .spacing(6.0)
    .align_y(Alignment::Center);

    let mut sort_pills = row![].spacing(4.0);
    for &s in &[
        ServerSort::Name,
        ServerSort::Status,
        ServerSort::Players,
        ServerSort::Cpu,
        ServerSort::Memory,
    ] {
        sort_pills = sort_pills.push(chip_btn(
            cfg,
            s.label(),
            p.default_sort == s,
            Message::Dashboard(DashboardMessage::SetSort(s)),
        ));
    }

    let panel = container(
        column![
            row![
                icon_sized(Icon::SlidersHorizontal, 15.0, c.accent),
                text("Dashboard Preferences")
                    .font(inter(iced::font::Weight::Semibold))
                    .size(cfg.scaled_font(13.5))
                    .color(c.text_primary)
                    .width(Length::Fill),
                icon_button(
                    cfg,
                    Icon::X,
                    ButtonSize::Compact,
                    "Close preferences",
                    Some(Message::Dashboard(DashboardMessage::ClosePopovers)),
                ),
            ]
            .spacing(spacing::SM)
            .align_y(Alignment::Center),
            divider(c.border_subtle),
            layout_row,
            density_row,
            range_row,
            column![
                text("Default sort")
                    .size(cfg.scaled_font(11.5))
                    .color(c.text_secondary),
                sort_pills,
            ]
            .spacing(4.0),
            divider(c.border_subtle),
            toggle_row(
                cfg,
                "Show performance charts",
                p.show_charts,
                Message::Dashboard(DashboardMessage::ToggleShowCharts),
            ),
            toggle_row(
                cfg,
                "Show active operations",
                p.show_operations,
                Message::Dashboard(DashboardMessage::ToggleShowOperations),
            ),
            toggle_row(
                cfg,
                "Show recent activity",
                p.show_activity,
                Message::Dashboard(DashboardMessage::ToggleShowActivity),
            ),
            divider(c.border_subtle),
            row![
                Space::new().width(Length::Fill),
                ui_button(
                    cfg,
                    ButtonProps::new("Reset layout")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Compact)
                        .on_press(Message::Dashboard(DashboardMessage::ResetPreferences)),
                ),
            ],
        ]
        .spacing(10.0),
    )
    .width(Length::Fixed(348.0))
    .padding(Padding::from(spacing::LG))
    .style(move |_| {
        let mut s = psm_theme::component_styles::surface::material_style(
            &cfg_copy,
            MaterialVariant::DropdownGlass,
        );
        s.background = Some(Background::Color(Color {
            a: 1.0,
            ..cfg_copy.colors().surface_elevated
        }));
        s.border = Border {
            color: with_alpha(c.border_strong, 0.78),
            width: 1.0,
            radius: radius::LARGE.into(),
        };
        s
    });

    mouse_area(
        container(
            column![
                Space::new().height(Length::Fixed(top_inset)),
                row![Space::new().width(Length::Fill), opaque(panel)],
                Space::new().height(Length::Fill),
            ]
            .padding(Padding {
                top: 0.0,
                right: spacing::LG,
                bottom: 0.0,
                left: spacing::LG,
            })
            .width(Length::Fill)
            .height(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(with_alpha(c.overlay_scrim, 0.18))),
            ..container::Style::default()
        }),
    )
    .on_press(Message::Dashboard(DashboardMessage::ClosePopovers))
    .into()
}

fn menu_item<'a>(
    cfg: &ThemeConfig,
    ic: Icon,
    label: &'static str,
    accented: bool,
    on_press: Message,
) -> Element<'a, Message> {
    let c = cfg.colors();
    let fg = if accented { c.warning } else { c.text_primary };
    button(
        row![
            icon_sized(ic, 14.0, fg),
            text(label).size(cfg.scaled_font(12.0)).color(fg),
        ]
        .spacing(spacing::SM)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding(Padding::from([7.0, 10.0]))
    .style(move |_, status| button::Style {
        background: Some(Background::Color(match status {
            button::Status::Hovered => with_alpha(c.surface_interactive, 0.92),
            _ => Color::TRANSPARENT,
        })),
        border: Border {
            radius: radius::SMALL.into(),
            ..Border::default()
        },
        text_color: fg,
        ..button::Style::default()
    })
    .on_press(on_press)
    .into()
}

fn chip_btn<'a>(
    cfg: &ThemeConfig,
    label: &'static str,
    selected: bool,
    on_press: Message,
) -> Element<'a, Message> {
    let c = cfg.colors();
    button(
        text(label)
            .font(inter(if selected {
                iced::font::Weight::Medium
            } else {
                iced::font::Weight::Normal
            }))
            .size(cfg.scaled_font(11.0))
            .color(if selected {
                c.accent_foreground
            } else {
                c.text_secondary
            }),
    )
    .padding(Padding::from([3.0, 8.0]))
    .style(move |_, status| button::Style {
        background: Some(Background::Color(if selected {
            c.accent
        } else {
            match status {
                button::Status::Hovered => c.surface_interactive,
                _ => with_alpha(c.background_secondary, 0.8),
            }
        })),
        border: Border {
            color: if selected {
                c.accent
            } else {
                with_alpha(c.border_default, 0.4)
            },
            width: 1.0,
            radius: radius::SMALL.into(),
        },
        text_color: if selected {
            c.accent_foreground
        } else {
            c.text_secondary
        },
        ..button::Style::default()
    })
    .on_press(on_press)
    .into()
}

fn toggle_row<'a>(
    cfg: &ThemeConfig,
    label: &'static str,
    enabled: bool,
    on_press: Message,
) -> Element<'a, Message> {
    let c = cfg.colors();
    button(
        row![
            text(label)
                .size(cfg.scaled_font(12.0))
                .color(c.text_primary)
                .width(Length::Fill),
            icon_sized(
                if enabled {
                    Icon::CircleCheck
                } else {
                    Icon::Square
                },
                15.0,
                if enabled { c.accent } else { c.text_muted },
            ),
        ]
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding(Padding::from([4.0, 6.0]))
    .style(move |_, status| button::Style {
        background: Some(Background::Color(match status {
            button::Status::Hovered => with_alpha(c.surface_interactive, 0.7),
            _ => Color::TRANSPARENT,
        })),
        border: Border {
            radius: radius::SMALL.into(),
            ..Border::default()
        },
        text_color: c.text_primary,
        ..button::Style::default()
    })
    .on_press(on_press)
    .into()
}

fn divider<'a>(color: Color) -> Element<'a, Message> {
    container(Space::new().width(Length::Fill).height(Length::Fixed(1.0)))
        .style(move |_| container::Style {
            background: Some(Background::Color(with_alpha(color, 0.7))),
            ..container::Style::default()
        })
        .into()
}
