//! Central workspace route views strictly scoped to Phase 4.
//!
//! Moves real foundation diagnostics and read-only server inventory into the shell
//! without implementing Phase 5+ dashboards, wizards, editors, or lifecycle controls.

use iced::widget::{column, container, image, row, text, Space};
use iced::{Alignment, Background, Border, Element, Length, Padding};
use psm_core::models::ServerStatus;
use psm_platform::ClosePolicy;
use psm_theme::appearance::with_alpha;
use psm_theme::component_styles::button::ButtonVariant;
use psm_theme::component_styles::notification::FeedbackTone;
use psm_theme::typography::{inter, jetbrains_mono, TypographyRole};
use psm_theme::{radius, spacing, ThemeConfig};
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::components::buttons::{ui_button, ButtonProps, ButtonSize};
use psm_ui::components::data::{key_value_row, status_indicator, ServerVisualStatus};
use psm_ui::components::feedback::{empty_state_panel, error_state_panel};
use psm_ui::components::navigation::section_header;
use psm_ui::components::surfaces::{card, elevated_card, interactive_card};
use psm_ui::responsive::wrap_layout;

use crate::main_logo_handle;
use crate::message::Message;
use crate::navigation::{Route, RouteAvailability, ServerSection};
use crate::shell::shortcuts::SHORTCUT_REFERENCE;
use crate::shell::{BackgroundPolicy, ShellMessage};
use crate::state::{AppState, InitPhase};
use crate::views::shell::unavailable;

pub fn active_route_view(state: &AppState) -> Element<'_, Message> {
    let route = state.shell.history.current();
    let cfg = &state.theme;

    match route {
        Route::Dashboard => crate::views::dashboard::view(state),
        Route::Servers => servers_view(state, cfg),
        Route::CreateServer => crate::views::server_wizard::view(state),
        Route::Installations => crate::views::installations::view(state),
        Route::ServerDetail { server_id, section } => {
            server_detail_view(state, cfg, server_id, section)
        }
        Route::Settings => settings_shell_view(state, cfg),
        Route::Help => help_view(state, cfg),
        Route::About => about_view(state, cfg),
        other => {
            let desc = other.descriptor();
            let summary = match desc.availability {
                RouteAvailability::Unavailable { summary, .. } => summary,
                _ => "This feature is being prepared for a future release.",
            };
            unavailable::view(
                cfg,
                desc.icon,
                desc.page_title,
                summary,
                Route::Dashboard,
                "Return to Dashboard",
            )
        }
    }
}

fn servers_view<'a>(state: &'a AppState, cfg: &ThemeConfig) -> Element<'a, Message> {
    card(
        cfg,
        column![
            row![
                section_header(
                    cfg,
                    "Registered Servers",
                    Some("Read-only inventory from palworld_manager.db. Select a server to inspect metadata and contextual sections."),
                ),
                Space::new().width(Length::Fill),
                chip(
                    cfg,
                    Icon::Server,
                    format!("{} total", state.servers.len()),
                    FeedbackTone::Neutral,
                ),
            ]
            .align_y(Alignment::Center),
            render_server_list(state, cfg, usize::MAX),
        ]
        .spacing(spacing::MD),
    )
}

fn server_detail_view<'a>(
    state: &'a AppState,
    cfg: &ThemeConfig,
    server_id: i64,
    section: ServerSection,
) -> Element<'a, Message> {
    let Some(srv) = state.servers.iter().find(|s| s.id == server_id) else {
        return unavailable::view(
            cfg,
            Icon::Server,
            "Server Unavailable",
            "The requested server record is no longer present in the loaded inventory.",
            Route::Servers,
            "Back to Servers",
        );
    };

    if section != ServerSection::Overview {
        let summary = match section.availability() {
            RouteAvailability::Unavailable { summary, .. } => summary,
            _ => "This feature is being prepared for a future release.",
        };
        return unavailable::view(
            cfg,
            section.icon(),
            section.label(),
            summary,
            Route::ServerDetail {
                server_id,
                section: ServerSection::Overview,
            },
            "Back to Server Overview",
        );
    }

    let c = cfg.colors();
    let visual = map_server_status(&srv.status);

    let header = card(
        cfg,
        row![
            icon_sized(Icon::Server, 26.0, c.accent),
            column![
                text(&srv.name)
                    .font(inter(iced::font::Weight::Semibold))
                    .size(cfg.scaled_font(TypographyRole::SectionTitle.spec().size))
                    .color(c.text_primary),
                text(srv.install_path.display().to_string())
                    .font(jetbrains_mono(iced::font::Weight::Normal))
                    .size(cfg.scaled_font(11.5))
                    .color(c.text_secondary),
            ]
            .spacing(2.0)
            .width(Length::Fill),
            status_indicator(cfg, visual),
        ]
        .spacing(spacing::MD)
        .align_y(Alignment::Center),
    );

    let meta = card(
        cfg,
        column![
            section_header(
                cfg,
                "Server Details (Read-Only)",
                Some("Lifecycle controls and live telemetry are being prepared for a future release."),
            ),
            key_value_row(cfg, "Server ID", srv.id.to_string()),
            key_value_row(cfg, "Install Path", srv.install_path.display().to_string()),
            key_value_row(cfg, "Game Port", srv.ports.game_port.to_string()),
            key_value_row(cfg, "Query Port", srv.ports.query_port.to_string()),
            key_value_row(cfg, "RCON Port", srv.ports.rcon_port.to_string()),
            key_value_row(cfg, "Branch", &srv.branch),
            key_value_row(
                cfg,
                "Auto Start",
                if srv.auto_start { "Enabled" } else { "Disabled" },
            ),
            key_value_row(
                cfg,
                "Auto Restart",
                if srv.auto_restart { "Enabled" } else { "Disabled" },
            ),
        ]
        .spacing(spacing::SM),
    );

    column![header, meta]
        .spacing(spacing::LG)
        .width(Length::Fill)
        .into()
}

fn settings_shell_view<'a>(state: &'a AppState, cfg: &ThemeConfig) -> Element<'a, Message> {
    let tray_available = state.shell.tray_status.is_available();

    let appearance_card = card(
        cfg,
        column![
            section_header(
                cfg,
                "Appearance & Backdrop",
                Some("Active desktop shell preferences. Full settings, localization, and updater arrive in a future release."),
            ),
            row![
                text("Appearance Mode")
                    .size(cfg.scaled_font(TypographyRole::BodySmall.spec().size))
                    .color(cfg.colors().text_primary)
                    .width(Length::Fill),
                ui_button(
                    cfg,
                    ButtonProps::new(cfg.mode.label())
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Small)
                        .leading(Icon::Palette)
                        .on_press(Message::Shell(ShellMessage::CycleAppearance)),
                ),
            ]
            .align_y(Alignment::Center),
            column![
                text("Background Policy")
                    .size(cfg.scaled_font(TypographyRole::BodySmall.spec().size))
                    .color(cfg.colors().text_primary),
                wrap_layout(
                    BackgroundPolicy::ALL
                        .iter()
                        .map(|&policy| {
                            let selected = state.shell.background_policy == policy;
                            ui_button(
                                cfg,
                                ButtonProps::new(policy.label())
                                    .variant(if selected {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Secondary
                                    })
                                    .size(ButtonSize::Compact)
                                    .selected(selected)
                                    .on_press(Message::Shell(ShellMessage::SetBackgroundPolicy(
                                        policy,
                                    ))),
                            )
                        })
                        .collect(),
                    spacing::SM,
                ),
            ]
            .spacing(spacing::XS),
        ]
        .spacing(spacing::MD),
    );

    let window_card = card(
        cfg,
        column![
            section_header(
                cfg,
                "Window & System Tray Behavior",
                Some("Closing the manager window never terminates independently running PalServer processes."),
            ),
            row![
                text("When clicking Close")
                    .size(cfg.scaled_font(TypographyRole::BodySmall.spec().size))
                    .color(cfg.colors().text_primary)
                    .width(Length::Fill),
                row![
                    ui_button(
                        cfg,
                        ButtonProps::new("Exit manager")
                            .variant(if state.shell.close_policy == ClosePolicy::ExitManager {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Secondary
                            })
                            .size(ButtonSize::Compact)
                            .on_press(Message::Shell(ShellMessage::SetClosePolicy(
                                ClosePolicy::ExitManager,
                            ))),
                    ),
                    {
                        let mut p = ButtonProps::new("Hide to tray")
                            .variant(if state.shell.close_policy == ClosePolicy::HideToTray {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Secondary
                            })
                            .size(ButtonSize::Compact);
                        if tray_available {
                            p = p.on_press(Message::Shell(ShellMessage::SetClosePolicy(
                                ClosePolicy::HideToTray,
                            )));
                        }
                        ui_button(cfg, p)
                    },
                ]
                .spacing(spacing::XS),
            ]
            .align_y(Alignment::Center),
            key_value_row(cfg, "System Tray Status", state.shell.tray_status.label()),
            key_value_row(
                cfg,
                "Sidebar Default",
                if state.shell.sidebar.user_collapsed {
                    "Collapsed"
                } else {
                    "Expanded"
                },
            ),
            key_value_row(
                cfg,
                "Decoration Policy",
                state.shell.decorations.intended_policy().label(),
            ),
        ]
        .spacing(spacing::MD),
    );

    column![appearance_card, window_card]
        .spacing(spacing::LG)
        .width(Length::Fill)
        .into()
}

fn help_view<'a>(state: &'a AppState, cfg: &ThemeConfig) -> Element<'a, Message> {
    let c = cfg.colors();
    let mut rows = column![].spacing(6.0);
    for spec in SHORTCUT_REFERENCE {
        rows = rows.push(
            container(
                row![
                    container(
                        text(spec.keys)
                            .font(jetbrains_mono(iced::font::Weight::Medium))
                            .size(cfg.scaled_font(11.0))
                            .color(c.accent),
                    )
                    .width(Length::Fixed(180.0)),
                    text(spec.action)
                        .size(cfg.scaled_font(TypographyRole::BodySmall.spec().size))
                        .color(c.text_primary)
                        .width(Length::Fill),
                    text(spec.scope)
                        .size(cfg.scaled_font(11.0))
                        .color(c.text_muted),
                ]
                .spacing(spacing::MD)
                .align_y(Alignment::Center),
            )
            .padding(Padding::from([6.0, 10.0]))
            .style(move |_| container::Style {
                background: Some(Background::Color(with_alpha(c.background_secondary, 0.72))),
                border: Border {
                    color: with_alpha(c.border_subtle, 0.55),
                    width: 1.0,
                    radius: radius::SMALL.into(),
                },
                ..container::Style::default()
            }),
        );
    }

    let shortcuts_card = card(
        cfg,
        column![
            section_header(
                cfg,
                "Keyboard Shortcuts",
                Some("Text-editing shortcuts (Ctrl+C/V/X/A/Z) remain active inside inputs."),
            ),
            rows,
        ]
        .spacing(spacing::MD),
    );

    let diag_card = card(
        cfg,
        column![
            section_header(
                cfg,
                "Troubleshooting & Data Location",
                Some("Your databases, installed servers, and logs are preserved across updates and shutdowns."),
            ),
            key_value_row(
                cfg,
                "Database Path",
                state
                    .db_status
                    .path
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "Not resolved".to_string()),
            ),
            key_value_row(
                cfg,
                "Safe Mode",
                if state.safe_mode { "Active" } else { "Inactive" },
            ),
        ]
        .spacing(spacing::SM),
    );

    column![shortcuts_card, diag_card]
        .spacing(spacing::LG)
        .width(Length::Fill)
        .into()
}

fn about_view<'a>(state: &'a AppState, cfg: &ThemeConfig) -> Element<'a, Message> {
    let c = cfg.colors();
    let header = card(
        cfg,
        row![
            image(main_logo_handle()).width(56).height(56),
            column![
                text("Palworld Server Manager")
                    .font(inter(iced::font::Weight::Semibold))
                    .size(cfg.scaled_font(TypographyRole::PageTitle.spec().size))
                    .color(c.text_primary),
                text(format!(
                    "Version {} · Native Rust Desktop",
                    state.app_version
                ))
                .font(jetbrains_mono(iced::font::Weight::Normal))
                .size(cfg.scaled_font(12.0))
                .color(c.accent),
                text("Licensed under Apache License 2.0 · Copyright © 2026 Sanjay")
                    .size(cfg.scaled_font(TypographyRole::BodySmall.spec().size))
                    .color(c.text_secondary),
            ]
            .spacing(4.0)
            .width(Length::Fill),
        ]
        .spacing(spacing::LG)
        .align_y(Alignment::Center),
    );

    let caps = &state.shell.capabilities;
    let info = card(
        cfg,
        column![
            section_header(cfg, "Runtime & Platform Capabilities", None),
            key_value_row(cfg, "UI Framework", "Iced 0.14.0 + WGPU 27.0.1"),
            key_value_row(cfg, "Window Host", caps.os_name),
            key_value_row(cfg, "Decoration Policy", caps.decoration_policy.label()),
            key_value_row(
                cfg,
                "Edge Resize Support",
                if caps.edge_resize_supported {
                    "Supported"
                } else {
                    "Native host fallback"
                },
            ),
            key_value_row(
                cfg,
                "Material Capability",
                cfg.material_capability().label(),
            ),
            key_value_row(cfg, "System Tray", state.shell.tray_status.label()),
            key_value_row(
                cfg,
                "Windows Snap Layout Hover",
                if caps.windows_snap_layouts_verified {
                    "Verified"
                } else {
                    "Not hooked (Iced 0.14)"
                },
            ),
            key_value_row(
                cfg,
                "Database Journal / FK",
                format!(
                    "{} · FK {}",
                    state
                        .db_status
                        .journal_mode
                        .as_deref()
                        .map(str::to_uppercase)
                        .unwrap_or_else(|| "—".to_string()),
                    if state.db_status.foreign_keys_enabled {
                        "on"
                    } else {
                        "off"
                    }
                ),
            ),
            key_value_row(
                cfg,
                "Startup Init Time",
                state
                    .db_status
                    .last_init_ms
                    .map(|ms| format!("{ms} ms"))
                    .unwrap_or_else(|| "—".to_string()),
            ),
            key_value_row(
                cfg,
                "Pop-out Windows",
                format!("{} active", state.windows.active_popouts()),
            ),
            key_value_row(
                cfg,
                "Accessibility Screen Reader",
                "AccessKit not exposed by Iced 0.14.0",
            ),
        ]
        .spacing(spacing::SM),
    );

    column![header, info]
        .spacing(spacing::LG)
        .width(Length::Fill)
        .into()
}

fn render_server_list<'a>(
    state: &'a AppState,
    cfg: &ThemeConfig,
    max_items: usize,
) -> Element<'a, Message> {
    if state.servers.is_empty() {
        return match state.init_phase {
            InitPhase::Initializing => empty_state_panel(
                cfg,
                "Loading servers...",
                "Reading registered Palworld instances from SQLite.",
                None,
            ),
            InitPhase::Failed(_) => error_state_panel(
                cfg,
                "Server inventory unavailable",
                "Resolve the initialization error above and retry.",
                Some(Message::RetryInit),
            ),
            InitPhase::Ready => empty_state_panel(
                cfg,
                "No servers registered",
                "Existing records in palworld_manager.db appear here automatically. Server creation arrives in a future release.",
                None,
            ),
        };
    }

    let c = cfg.colors();
    let mut list = column![].spacing(spacing::SM);
    for srv in state.servers.iter().take(max_items) {
        let visual = map_server_status(&srv.status);
        let target = Route::ServerDetail {
            server_id: srv.id,
            section: ServerSection::Overview,
        };
        list = list.push(interactive_card(
            cfg,
            false,
            row![
                icon_sized(Icon::Server, 18.0, c.accent),
                column![
                    text(&srv.name)
                        .font(inter(iced::font::Weight::Semibold))
                        .size(cfg.scaled_font(TypographyRole::CardTitle.spec().size))
                        .color(c.text_primary),
                    text(format!(
                        "ID {} · {} · Game {} / Query {} / RCON {}",
                        srv.id,
                        srv.install_path.display(),
                        srv.ports.game_port,
                        srv.ports.query_port,
                        srv.ports.rcon_port
                    ))
                    .font(jetbrains_mono(iced::font::Weight::Normal))
                    .size(cfg.scaled_font(11.0))
                    .color(c.text_secondary),
                ]
                .spacing(2.0)
                .width(Length::Fill),
                status_indicator(cfg, visual),
                icon_sized(Icon::ChevronRight, 14.0, c.text_muted),
            ]
            .spacing(spacing::MD)
            .align_y(Alignment::Center),
            Message::Shell(ShellMessage::Navigate(target)),
        ));
    }

    if state.servers.len() > max_items {
        list = list.push(elevated_card(
            cfg,
            row![
                text(format!(
                    "Showing {max_items} of {} servers.",
                    state.servers.len()
                ))
                .size(cfg.scaled_font(TypographyRole::BodySmall.spec().size))
                .color(c.text_secondary)
                .width(Length::Fill),
                ui_button(
                    cfg,
                    ButtonProps::new("View all servers")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Compact)
                        .on_press(Message::Shell(ShellMessage::Navigate(Route::Servers))),
                ),
            ]
            .align_y(Alignment::Center),
        ));
    }
    list.into()
}

fn map_server_status(status: &ServerStatus) -> ServerVisualStatus {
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

fn chip<'a>(
    cfg: &ThemeConfig,
    ic: Icon,
    label: impl Into<String>,
    tone: FeedbackTone,
) -> Element<'a, Message> {
    let fg = tone.color(cfg);
    let bg = with_alpha(fg, psm_theme::opacity::BADGE_FILL);
    container(
        row![
            icon_sized(ic, 12.0, fg),
            text(label.into())
                .font(inter(iced::font::Weight::Medium))
                .size(cfg.scaled_font(TypographyRole::Badge.spec().size))
                .color(fg),
        ]
        .spacing(5.0)
        .align_y(Alignment::Center),
    )
    .padding(Padding::from([3.0, 9.0]))
    .style(move |_| container::Style {
        background: Some(Background::Color(bg)),
        border: Border {
            color: with_alpha(fg, 0.42),
            width: 1.0,
            radius: radius::PILL.into(),
        },
        ..container::Style::default()
    })
    .into()
}
