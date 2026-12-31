//! Phase 7 — Production Installation Manager workspace views inside the Phase 4 shell.

pub mod active_card;
pub mod console;
pub mod preflight_diagnostics;
pub mod queue_history;
pub mod steamcmd_setup;
pub mod transfer_chart;

use iced::widget::{button, column, container, mouse_area, opaque, row, text, Space};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding};
use psm_theme::appearance::with_alpha;
use psm_theme::component_styles::button::ButtonVariant;
use psm_theme::component_styles::notification::FeedbackTone;
use psm_theme::typography::{inter, jetbrains_mono, TypographyRole};
use psm_theme::{radius, spacing, MaterialVariant, ThemeConfig};
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::components::buttons::{icon_button, ui_button, ButtonProps, ButtonSize};
use psm_ui::components::overlays::inline_alert;
use psm_ui::responsive::Breakpoint;

use crate::installations::{ConfirmInstallAction, InstallTab, InstallationsMessage};
use crate::message::Message;
use crate::state::AppState;

pub fn view(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let inst = &state.installations;
    let compact = state.shell.breakpoint == Breakpoint::Compact;

    // Top overview KPI cards using real manager/history counts.
    let stats = if compact {
        column![
            row![
                stat_pill(cfg, Icon::Download, "Active", inst.active_count(), c.accent),
                stat_pill(cfg, Icon::Clock, "Queued", inst.queued.len(), c.information),
            ]
            .spacing(spacing::SM),
            row![
                stat_pill(
                    cfg,
                    Icon::CircleCheck,
                    "Completed",
                    inst.completed_count(),
                    c.success
                ),
                stat_pill(cfg, Icon::CircleX, "Failed", inst.failed_count(), c.danger),
            ]
            .spacing(spacing::SM),
        ]
        .spacing(spacing::SM)
        .into()
    } else {
        Element::from(
            row![
                stat_pill(cfg, Icon::Download, "Active", inst.active_count(), c.accent),
                stat_pill(cfg, Icon::Clock, "Queued", inst.queued.len(), c.information),
                stat_pill(
                    cfg,
                    Icon::CircleCheck,
                    "Completed",
                    inst.completed_count(),
                    c.success
                ),
                stat_pill(cfg, Icon::CircleX, "Failed", inst.failed_count(), c.danger),
            ]
            .spacing(spacing::MD)
            .width(Length::Fill),
        )
    };

    let tabs = tab_bar(state);

    let mut body = column![stats, tabs]
        .spacing(spacing::LG)
        .width(Length::Fill);

    if let Some((is_err, ref msg)) = inst.notice {
        body = body.push(inline_alert(
            cfg,
            if is_err {
                FeedbackTone::Danger
            } else {
                FeedbackTone::Info
            },
            if is_err { "Attention" } else { "Status" },
            msg.as_str(),
            Some((
                "Dismiss",
                Message::Installations(InstallationsMessage::DismissNotice),
            )),
        ));
    }

    let tab_content: Element<'_, Message> = match inst.tab {
        InstallTab::Active => active_tab_view(state),
        InstallTab::Queue => queue_history::queue_view(state),
        InstallTab::History => queue_history::history_view(state),
        InstallTab::SteamCmd => steamcmd_setup::view(state),
    };

    body.push(tab_content).into()
}

fn active_tab_view(state: &AppState) -> Element<'_, Message> {
    let inst = &state.installations;
    let compact = state.shell.breakpoint == Breakpoint::Compact;

    let mut col = column![].spacing(spacing::LG).width(Length::Fill);

    // Recovery cards surface interrupted prior sessions without deleting partial data.
    if !inst.recovery.is_empty() {
        col = col.push(queue_history::recovery_strip(state));
    }

    // Server selector strip when multiple servers exist.
    if !state.servers.is_empty() {
        col = col.push(server_selector_strip(state));
    }

    // Primary active job card OR selected server readiness card.
    col = col.push(active_card::view(state));

    // Side-by-side transfer chart + queue summary on wide viewports, stacked on compact.
    let selected_id = inst.selected_server(&state.servers).map(|s| s.id);
    if let Some(sid) = selected_id {
        let chart = transfer_chart::view(state, sid);
        let side_queue = preflight_diagnostics::view(state);
        if compact {
            col = col.push(chart).push(side_queue);
        } else {
            col = col.push(
                row![
                    container(chart).width(Length::FillPortion(6)),
                    container(side_queue).width(Length::FillPortion(5)),
                ]
                .spacing(spacing::MD)
                .width(Length::Fill),
            );
        }
        col = col.push(console::view(state, sid));
    }

    col.into()
}

fn server_selector_strip(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let selected_id = state
        .installations
        .selected_server(&state.servers)
        .map(|s| s.id);

    let mut chips = row![].spacing(spacing::XS).align_y(Alignment::Center);
    for srv in state.servers.iter().take(8) {
        let is_sel = selected_id == Some(srv.id);
        let is_busy = state
            .installations
            .active_jobs
            .iter()
            .any(|j| j.server_id == srv.id && j.lifecycle.is_active());
        chips = chips.push(
            button(
                row![
                    icon_sized(
                        if srv.is_remote {
                            Icon::Network
                        } else if is_busy {
                            Icon::Download
                        } else {
                            Icon::Server
                        },
                        12.0,
                        if is_sel {
                            c.accent_foreground
                        } else {
                            c.text_secondary
                        }
                    ),
                    text(&srv.name)
                        .font(inter(if is_sel {
                            iced::font::Weight::Semibold
                        } else {
                            iced::font::Weight::Medium
                        }))
                        .size(cfg.scaled_font(11.5))
                        .color(if is_sel {
                            c.accent_foreground
                        } else {
                            c.text_primary
                        }),
                ]
                .spacing(5.0)
                .align_y(Alignment::Center),
            )
            .padding(Padding::from([5.0, 11.0]))
            .style(move |_, status| button::Style {
                background: Some(Background::Color(if is_sel {
                    c.accent
                } else {
                    match status {
                        button::Status::Hovered => with_alpha(c.surface_interactive, 0.8),
                        _ => with_alpha(c.background_secondary, 0.72),
                    }
                })),
                border: Border {
                    color: if is_sel {
                        c.accent
                    } else {
                        with_alpha(c.border_default, 0.5)
                    },
                    width: 1.0,
                    radius: radius::PILL.into(),
                },
                text_color: c.text_primary,
                ..button::Style::default()
            })
            .on_press(Message::Installations(InstallationsMessage::SelectServer(
                srv.id,
            ))),
        );
    }
    chips.into()
}

fn tab_bar(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let active = state.installations.tab;

    let mut r = row![].spacing(spacing::XS).align_y(Alignment::Center);
    for &tab in InstallTab::ALL {
        let is_sel = active == tab;
        let badge = match tab {
            InstallTab::Active => state.installations.active_count(),
            InstallTab::Queue => state.installations.queued.len(),
            InstallTab::History => state.installations.history.len(),
            InstallTab::SteamCmd => 0,
        };
        let label = if badge > 0 {
            format!("{} ({badge})", tab.label())
        } else {
            tab.label().to_string()
        };
        r = r.push(
            button(
                text(label)
                    .font(inter(if is_sel {
                        iced::font::Weight::Semibold
                    } else {
                        iced::font::Weight::Medium
                    }))
                    .size(cfg.scaled_font(12.5))
                    .color(if is_sel {
                        c.text_primary
                    } else {
                        c.text_secondary
                    }),
            )
            .padding(Padding::from([7.0, 14.0]))
            .style(move |_, status| button::Style {
                background: Some(Background::Color(if is_sel {
                    with_alpha(c.accent, 0.16)
                } else {
                    match status {
                        button::Status::Hovered => with_alpha(c.surface_interactive, 0.65),
                        _ => Color::TRANSPARENT,
                    }
                })),
                border: Border {
                    color: if is_sel {
                        with_alpha(c.accent, 0.55)
                    } else {
                        Color::TRANSPARENT
                    },
                    width: 1.0,
                    radius: radius::MEDIUM.into(),
                },
                text_color: c.text_primary,
                ..button::Style::default()
            })
            .on_press(Message::Installations(InstallationsMessage::SelectTab(tab))),
        );
    }

    container(r)
        .width(Length::Fill)
        .padding(Padding::from([4.0, 6.0]))
        .style(move |_| container::Style {
            background: Some(Background::Color(with_alpha(c.background_secondary, 0.6))),
            border: Border {
                color: with_alpha(c.border_subtle, 0.65),
                width: 1.0,
                radius: radius::MEDIUM.into(),
            },
            ..container::Style::default()
        })
        .into()
}

fn stat_pill<'a>(
    cfg: &ThemeConfig,
    ic: Icon,
    label: &'static str,
    count: usize,
    tint: Color,
) -> Element<'a, Message> {
    let c = cfg.colors();
    let cfg_copy = *cfg;
    container(
        row![
            container(icon_sized(ic, 16.0, tint))
                .width(Length::Fixed(34.0))
                .height(Length::Fixed(34.0))
                .align_x(Alignment::Center)
                .align_y(Alignment::Center)
                .style(move |_| container::Style {
                    background: Some(Background::Color(with_alpha(tint, 0.14))),
                    border: Border {
                        color: with_alpha(tint, 0.35),
                        width: 1.0,
                        radius: radius::MEDIUM.into(),
                    },
                    ..container::Style::default()
                }),
            column![
                text(count.to_string())
                    .font(jetbrains_mono(iced::font::Weight::Bold))
                    .size(cfg.scaled_font(18.0))
                    .color(c.text_primary),
                text(label).size(cfg.scaled_font(11.0)).color(c.text_muted),
            ]
            .spacing(0.0),
        ]
        .spacing(spacing::SM)
        .align_y(Alignment::Center),
    )
    .width(Length::FillPortion(1))
    .padding(Padding::from([10.0, 14.0]))
    .style(move |_| {
        psm_theme::component_styles::surface::material_style(
            &cfg_copy,
            MaterialVariant::ContentSurface,
        )
    })
    .into()
}

/// Solid (`a = 1.0`) confirmation overlays owned by the Installation Manager
/// (prevents WGPU linear-sRGB alpha ghosting over text).
pub fn overlay(state: &AppState) -> Option<Element<'_, Message>> {
    if state.installations.active_exit_modal {
        let tray_ok = state.shell.tray_status.is_available();
        let body = if tray_ok {
            "An installation operation is still running. Keep it running in the background or cancel safely before exiting?"
        } else {
            "An installation operation is still running and the system tray is unavailable. Cancel safely before exiting or return to the application?"
        };
        return Some(confirm_shell(
            &state.theme,
            "Installation in progress",
            body,
            if tray_ok {
                Some((
                    "Keep running in tray",
                    ButtonVariant::Primary,
                    Message::Installations(InstallationsMessage::KeepRunningInTray),
                ))
            } else {
                None
            },
            "Cancel and exit",
            ButtonVariant::Destructive,
            Message::Installations(InstallationsMessage::DismissExitModal),
            Message::Installations(InstallationsMessage::CancelAllAndExit),
        ));
    }

    let action = state.installations.pending_confirm.as_ref()?;
    match action {
        ConfirmInstallAction::CancelJob { name, .. } => Some(confirm_shell(
            &state.theme,
            "Cancel active installation?",
            &format!(
                "Cancelling \"{name}\" will stop only the owned SteamCMD process. Partial downloads, saved worlds, and configuration files are preserved."
            ),
            None,
            "Stop installation",
            ButtonVariant::Destructive,
            Message::Installations(InstallationsMessage::CancelModal),
            Message::Installations(InstallationsMessage::ConfirmModal),
        )),
        ConfirmInstallAction::UpdateServer {
            name,
            branch,
            install_path,
            existing_data_detected,
            ..
        } => Some(confirm_shell(
            &state.theme,
            "Update server files?",
            &format!(
                "SteamCMD will update \"{name}\" (branch '{branch}') at {}.{} Custom files and mods are not automatically wiped, and ordinary updates omit 'validate'.",
                install_path.display(),
                if *existing_data_detected {
                    " Existing configuration and worlds were detected and will be preserved."
                } else {
                    ""
                }
            ),
            None,
            "Start Update",
            ButtonVariant::Primary,
            Message::Installations(InstallationsMessage::CancelModal),
            Message::Installations(InstallationsMessage::ConfirmModal),
        )),
        ConfirmInstallAction::ValidateRepair {
            name,
            branch,
            install_path,
            ..
        } => Some(confirm_shell(
            &state.theme,
            "Validate and repair server files?",
            &format!(
                "SteamCMD 'validate' may replace installation files that differ from the official build for \"{name}\" (branch '{branch}') at {}. Existing custom modifications could be affected. Saved worlds and PalWorldSettings.ini are never deleted.",
                install_path.display()
            ),
            None,
            "Validate & Repair",
            ButtonVariant::Destructive,
            Message::Installations(InstallationsMessage::CancelModal),
            Message::Installations(InstallationsMessage::ConfirmModal),
        )),
        ConfirmInstallAction::DismissRecovery { name, .. } => Some(confirm_shell(
            &state.theme,
            "Dismiss recovery notice?",
            &format!(
                "Clearing the recovery banner for \"{name}\" removes only the stale checkpoint row in SQLite. Existing partial files on disk are preserved untouched."
            ),
            None,
            "Dismiss notice",
            ButtonVariant::Secondary,
            Message::Installations(InstallationsMessage::CancelModal),
            Message::Installations(InstallationsMessage::ConfirmModal),
        )),
    }
}

#[allow(clippy::too_many_arguments)]
fn confirm_shell<'a>(
    cfg: &ThemeConfig,
    title: &'static str,
    body: &str,
    extra_btn: Option<(&'static str, ButtonVariant, Message)>,
    confirm_label: &'static str,
    confirm_variant: ButtonVariant,
    on_cancel: Message,
    on_confirm: Message,
) -> Element<'a, Message> {
    let c = cfg.colors();
    let cfg_copy = *cfg;
    let body_owned = body.to_string();

    let mut actions = row![
        Space::new().width(Length::Fill),
        ui_button(
            cfg,
            ButtonProps::new("Cancel")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Small)
                .on_press(on_cancel.clone()),
        ),
    ]
    .spacing(spacing::XS);

    if let Some((lbl, var, msg)) = extra_btn {
        actions = actions.push(ui_button(
            cfg,
            ButtonProps::new(lbl)
                .variant(var)
                .size(ButtonSize::Small)
                .on_press(msg),
        ));
    }

    actions = actions.push(ui_button(
        cfg,
        ButtonProps::new(confirm_label)
            .variant(confirm_variant)
            .size(ButtonSize::Small)
            .on_press(on_confirm),
    ));

    let panel = container(
        column![
            row![
                icon_sized(Icon::AlertTriangle, 18.0, c.warning),
                text(title)
                    .font(inter(iced::font::Weight::Semibold))
                    .size(cfg.scaled_font(TypographyRole::CardTitle.spec().size))
                    .color(c.text_primary)
                    .width(Length::Fill),
                icon_button(
                    cfg,
                    Icon::X,
                    ButtonSize::Compact,
                    "Close",
                    Some(on_cancel.clone()),
                ),
            ]
            .spacing(spacing::SM)
            .align_y(Alignment::Center),
            text(body_owned)
                .size(cfg.scaled_font(12.5))
                .color(c.text_secondary),
            actions,
        ]
        .spacing(spacing::MD),
    )
    .width(Length::Fixed(500.0))
    .padding(Padding::from(spacing::XL))
    .style(move |_| {
        let mut s = psm_theme::component_styles::surface::material_style(
            &cfg_copy,
            MaterialVariant::ModalGlass,
        );
        // Solid a = 1.0 background prevents WGPU Bgra8UnormSrgb ghosting over scrolled text.
        s.background = Some(Background::Color(Color {
            a: 1.0,
            ..cfg_copy.colors().surface_elevated
        }));
        s.border = Border {
            color: with_alpha(c.border_strong, 0.85),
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
                background: Some(Background::Color(with_alpha(c.overlay_scrim, 0.65))),
                ..container::Style::default()
            }),
    )
    .on_press(on_cancel)
    .into()
}
