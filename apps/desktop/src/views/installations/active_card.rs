//! Active installation / server readiness card (`16px` radius, `20px` padding,
//! stage timeline with `28px` indicators, `8px` primary / `4px` secondary bars).

use iced::widget::{column, container, image, row, stack, text, Space};
use iced::{Alignment, Background, Border, Color, ContentFit, Element, Length, Padding};
use psm_core::models::{InstallationReadiness, Server};
use psm_services::installation_engine::{InstallationJobSnapshot, TaskLifecycle};
use psm_theme::appearance::with_alpha;
use psm_theme::component_styles::button::ButtonVariant;
use psm_theme::component_styles::notification::FeedbackTone;
use psm_theme::typography::{inter, jetbrains_mono, TypographyRole};
use psm_theme::{radius, spacing, MaterialVariant, ThemeConfig};
use psm_ui::assets::{cached_server_card_artwork, icon_sized, Icon};
use psm_ui::components::buttons::{ui_button, ButtonProps, ButtonSize};
use psm_ui::components::feedback::{empty_state_panel, indeterminate_progress};
use psm_ui::components::overlays::inline_alert;

use crate::installations::config;
use crate::installations::state::{format_eta, format_opt_bytes, format_opt_speed};
use crate::installations::InstallationsMessage;
use crate::message::Message;
use crate::state::AppState;

const PIPELINE_STAGES: &[(TaskLifecycle, &str)] = &[
    (TaskLifecycle::Preflight, "Preflight"),
    (TaskLifecycle::Connecting, "Connect"),
    (TaskLifecycle::RetrievingManifest, "Manifest"),
    (TaskLifecycle::Allocating, "Storage"),
    (TaskLifecycle::Downloading, "Download"),
    (TaskLifecycle::Verifying, "Verify"),
    (TaskLifecycle::Completed, "Complete"),
];

pub fn view(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let Some(server) = state.installations.selected_server(&state.servers) else {
        return empty_state_panel(
            cfg,
            "No servers registered yet",
            "Create or import a server first, then return here to install, update, or validate files with SteamCMD.",
            Some((
                "Add Server",
                Message::Shell(crate::shell::ShellMessage::Navigate(
                    crate::navigation::Route::CreateServer,
                )),
            )),
        );
    };

    if let Some(job) = state
        .installations
        .active_jobs
        .iter()
        .find(|j| j.server_id == server.id)
    {
        return active_job_card(cfg, server, job);
    }

    idle_server_card(state, server)
}

fn active_job_card<'a>(
    cfg: &ThemeConfig,
    server: &'a Server,
    job: &'a InstallationJobSnapshot,
) -> Element<'a, Message> {
    let c = cfg.colors();
    let cfg_copy = *cfg;

    let art = artwork_badge(server.id, 64.0, 48.0, c.border_subtle);
    let tone_color = match job.lifecycle {
        TaskLifecycle::Completed => c.success,
        TaskLifecycle::Failed | TaskLifecycle::Interrupted => c.danger,
        TaskLifecycle::Cancelled | TaskLifecycle::Cancelling => c.warning,
        _ => c.accent,
    };

    let header = row![
        art,
        column![
            row![
                text(&server.name)
                    .font(inter(iced::font::Weight::Semibold))
                    .size(cfg.scaled_font(TypographyRole::SectionTitle.spec().size))
                    .color(c.text_primary),
                chip(cfg, job.operation.label(), c.accent),
                chip(cfg, job.lifecycle.label(), tone_color),
            ]
            .spacing(spacing::SM)
            .align_y(Alignment::Center),
            text(format!(
                "ID {} · Branch: {} · {}",
                server.id,
                job.branch,
                job.install_path.display()
            ))
            .font(jetbrains_mono(iced::font::Weight::Normal))
            .size(cfg.scaled_font(11.0))
            .color(c.text_muted),
        ]
        .spacing(3.0)
        .width(Length::Fill),
        if job.can_cancel {
            Element::from(ui_button(
                cfg,
                ButtonProps::new("Cancel")
                    .variant(ButtonVariant::Destructive)
                    .size(ButtonSize::Small)
                    .leading(Icon::X)
                    .on_press(Message::Installations(InstallationsMessage::RequestCancel(
                        server.id,
                    ))),
            ))
        } else if matches!(
            job.lifecycle,
            TaskLifecycle::Failed | TaskLifecycle::Cancelled | TaskLifecycle::Interrupted
        ) {
            Element::from(ui_button(
                cfg,
                ButtonProps::new("Retry")
                    .variant(ButtonVariant::Primary)
                    .size(ButtonSize::Small)
                    .leading(Icon::RefreshCw)
                    .on_press(Message::Installations(InstallationsMessage::RetryServer(
                        server.id,
                    ))),
            ))
        } else {
            Element::from(Space::new().width(0.0))
        },
    ]
    .spacing(spacing::MD)
    .align_y(Alignment::Center);

    let timeline = stage_timeline(cfg, job.lifecycle);

    let progress_block: Element<'_, Message> = if let Some(overall) = job.overall_progress {
        let pct_clamped = overall.clamp(0.0, 100.0);
        let stage_bar: Element<'_, Message> = if let Some(sp) = job.stage_progress {
            styled_bar(
                cfg,
                sp / 100.0,
                config::SECONDARY_BAR_H,
                with_alpha(c.information, 0.9),
            )
        } else {
            Space::new().height(0.0).into()
        };
        column![
            row![
                text(&job.status_text)
                    .size(cfg.scaled_font(12.5))
                    .color(c.text_primary)
                    .width(Length::Fill),
                text(format!("{pct_clamped:.1}%"))
                    .font(jetbrains_mono(iced::font::Weight::Semibold))
                    .size(cfg.scaled_font(12.5))
                    .color(tone_color),
            ]
            .align_y(Alignment::Center),
            styled_bar(cfg, pct_clamped / 100.0, config::PRIMARY_BAR_H, tone_color),
            stage_bar,
        ]
        .spacing(6.0)
        .into()
    } else {
        indeterminate_progress(cfg, &job.status_text, 0.4)
    };

    let stats_row = row![
        metric_cell(
            cfg,
            "Downloaded",
            match (job.bytes_downloaded, job.bytes_total) {
                (Some(dl), Some(tot)) if tot > 0 => format!(
                    "{} / {}",
                    format_opt_bytes(Some(dl)),
                    format_opt_bytes(Some(tot))
                ),
                (Some(dl), _) => format_opt_bytes(Some(dl)),
                _ => "—".to_string(),
            },
        ),
        metric_cell(cfg, "Current Speed", format_opt_speed(job.speed_bps)),
        metric_cell(cfg, "Average", format_opt_speed(job.avg_speed_bps)),
        metric_cell(cfg, "ETA", format_eta(job.eta_seconds)),
        metric_cell(cfg, "Elapsed", format_eta(Some(job.elapsed_seconds))),
    ]
    .spacing(spacing::MD)
    .width(Length::Fill);

    let mut content = column![header, timeline, progress_block, stats_row].spacing(spacing::MD);

    if let Some(ref err) = job.last_error {
        content = content.push(inline_alert(
            cfg,
            FeedbackTone::Danger,
            "Diagnostic Summary",
            job.diagnostics_summary.as_deref().unwrap_or(err.as_str()),
            None,
        ));
    }

    container(content)
        .width(Length::Fill)
        .padding(Padding::from(config::CARD_PADDING))
        .style(move |_| {
            let mut s = psm_theme::component_styles::surface::material_style(
                &cfg_copy,
                MaterialVariant::ContentSurface,
            );
            s.border = Border {
                color: with_alpha(c.border_default, 0.7),
                width: 1.0,
                radius: config::CARD_RADIUS.into(),
            };
            s
        })
        .into()
}

fn idle_server_card<'a>(state: &'a AppState, server: &'a Server) -> Element<'a, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let cfg_copy = *cfg;
    let readiness = state.installations.readiness_of(server.id);
    let update_badge = state.installations.update_status_of(server.id);
    let is_remote = server.is_remote || readiness == InstallationReadiness::RemoteRegistration;

    let (readiness_tone, readiness_note) = match readiness {
        InstallationReadiness::InstallationRequired => (
            c.accent,
            "Ready to install via SteamCMD (App ID 2394010, anonymous login). No files have been downloaded yet.",
        ),
        InstallationReadiness::ExistingDetected => (
            c.success,
            "Existing imported installation is protected. Fresh install is disabled; use Update or Validate & Repair explicitly.",
        ),
        InstallationReadiness::InstallationVerified => (
            c.success,
            "Installation structurally verified. Ordinary updates preserve configuration and worlds.",
        ),
        InstallationReadiness::InstallationIncomplete => (
            c.warning,
            "Previous installation appears incomplete. Partial files are preserved for safe retry.",
        ),
        InstallationReadiness::RemoteRegistration => (
            c.information,
            "Remote server registration — local SteamCMD installation, update, and repair are disabled.",
        ),
        InstallationReadiness::Unknown => (
            c.text_muted,
            "Run preflight checks to assess directory readiness before starting SteamCMD.",
        ),
    };

    let mut actions = row![].spacing(spacing::XS).align_y(Alignment::Center);
    if !is_remote {
        if matches!(
            readiness,
            InstallationReadiness::InstallationRequired
                | InstallationReadiness::InstallationIncomplete
                | InstallationReadiness::Unknown
        ) {
            let mut btn = ButtonProps::new(
                if readiness == InstallationReadiness::InstallationIncomplete {
                    "Retry Installation"
                } else {
                    "Install Server"
                },
            )
            .variant(ButtonVariant::Primary)
            .size(ButtonSize::Small)
            .leading(Icon::Download);
            if state.installations.steamcmd.status.is_usable() {
                btn = btn.on_press(Message::Installations(
                    InstallationsMessage::RequestInstall(server.id),
                ));
            } else {
                btn = btn.tooltip("Detect or install SteamCMD in the SteamCMD tab first");
            }
            actions = actions.push(ui_button(cfg, btn));
        }

        if matches!(
            readiness,
            InstallationReadiness::ExistingDetected | InstallationReadiness::InstallationVerified
        ) {
            actions = actions
                .push(ui_button(
                    cfg,
                    ButtonProps::new("Check for Updates")
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Small)
                        .leading(Icon::RefreshCw)
                        .on_press(Message::Installations(
                            InstallationsMessage::CheckForUpdates(server.id),
                        )),
                ))
                .push(ui_button(
                    cfg,
                    ButtonProps::new("Update")
                        .variant(ButtonVariant::Primary)
                        .size(ButtonSize::Small)
                        .leading(Icon::Download)
                        .on_press(Message::Installations(InstallationsMessage::RequestUpdate(
                            server.id,
                        ))),
                ))
                .push(ui_button(
                    cfg,
                    ButtonProps::new("Validate & Repair")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Small)
                        .leading(Icon::Shield)
                        .on_press(Message::Installations(
                            InstallationsMessage::RequestValidateRepair(server.id),
                        )),
                ));
        }

        actions = actions.push(ui_button(
            cfg,
            ButtonProps::new("Preflight")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Small)
                .on_press(Message::Installations(InstallationsMessage::RunPreflight(
                    psm_services::installation_engine::OperationKind::InstallServer,
                ))),
        ));
        actions = actions.push(ui_button(
            cfg,
            ButtonProps::new("Open Folder")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Small)
                .leading(Icon::FolderOpen)
                .on_press(Message::Installations(
                    InstallationsMessage::OpenServerFolder(server.id),
                )),
        ));
    }

    let mut col = column![
        row![
            artwork_badge(server.id, 64.0, 48.0, c.border_subtle),
            column![
                row![
                    text(&server.name)
                        .font(inter(iced::font::Weight::Semibold))
                        .size(cfg.scaled_font(TypographyRole::SectionTitle.spec().size))
                        .color(c.text_primary),
                    chip(cfg, readiness.label(), readiness_tone),
                    chip(cfg, &server.branch, c.text_secondary),
                ]
                .spacing(spacing::SM)
                .align_y(Alignment::Center),
                text(if is_remote {
                    format!("ID {} · Remote host: {}", server.id, server.host)
                } else {
                    format!("ID {} · {}", server.id, server.install_path.display())
                })
                .font(jetbrains_mono(iced::font::Weight::Normal))
                .size(cfg.scaled_font(11.0))
                .color(c.text_muted),
            ]
            .spacing(3.0)
            .width(Length::Fill),
        ]
        .spacing(spacing::MD)
        .align_y(Alignment::Center),
        text(readiness_note)
            .size(cfg.scaled_font(12.0))
            .color(c.text_secondary),
    ]
    .spacing(spacing::MD);

    if !is_remote {
        col = col.push(
            row![
                icon_sized(Icon::Info, 13.0, c.text_muted),
                text(update_badge.label())
                    .size(cfg.scaled_font(11.5))
                    .color(c.text_secondary),
            ]
            .spacing(6.0)
            .align_y(Alignment::Center),
        );
    }

    if is_remote {
        col = col.push(inline_alert(
            cfg,
            FeedbackTone::Info,
            "Remote Server",
            "Local SteamCMD download, update, and repair actions are unavailable for remote profiles.",
            None,
        ));
    }

    container(col.push(actions))
        .width(Length::Fill)
        .padding(Padding::from(config::CARD_PADDING))
        .style(move |_| {
            let mut s = psm_theme::component_styles::surface::material_style(
                &cfg_copy,
                MaterialVariant::ContentSurface,
            );
            s.border = Border {
                color: with_alpha(c.border_default, 0.7),
                width: 1.0,
                radius: config::CARD_RADIUS.into(),
            };
            s
        })
        .into()
}

fn stage_timeline<'a>(cfg: &ThemeConfig, current: TaskLifecycle) -> Element<'a, Message> {
    let c = cfg.colors();
    let cur_rank = stage_rank(current);
    let mut r = row![].spacing(4.0).align_y(Alignment::Center);
    for (idx, &(_, label)) in PIPELINE_STAGES.iter().enumerate() {
        let done = current == TaskLifecycle::Completed || idx < cur_rank;
        let active = current.is_active() && idx == cur_rank;
        let bg = if done {
            with_alpha(c.success, 0.2)
        } else if active {
            c.accent
        } else {
            with_alpha(c.background_secondary, 0.8)
        };
        let fg = if done {
            c.success
        } else if active {
            c.accent_foreground
        } else {
            c.text_muted
        };
        r = r.push(
            column![
                container(if done {
                    Element::from(icon_sized(Icon::Check, 13.0, fg))
                } else {
                    text((idx + 1).to_string())
                        .font(jetbrains_mono(iced::font::Weight::Semibold))
                        .size(cfg.scaled_font(11.0))
                        .color(fg)
                        .into()
                })
                .width(Length::Fixed(config::STAGE_ICON_SIZE))
                .height(Length::Fixed(config::STAGE_ICON_SIZE))
                .align_x(Alignment::Center)
                .align_y(Alignment::Center)
                .style(move |_| container::Style {
                    background: Some(Background::Color(bg)),
                    border: Border {
                        color: if active {
                            c.accent
                        } else if done {
                            with_alpha(c.success, 0.5)
                        } else {
                            with_alpha(c.border_subtle, 0.7)
                        },
                        width: 1.0,
                        radius: radius::PILL.into(),
                    },
                    ..container::Style::default()
                }),
                text(label).size(cfg.scaled_font(10.0)).color(if active {
                    c.text_primary
                } else {
                    c.text_muted
                }),
            ]
            .spacing(3.0)
            .align_x(Alignment::Center)
            .width(Length::FillPortion(1)),
        );
    }
    r.into()
}

fn stage_rank(lc: TaskLifecycle) -> usize {
    match lc {
        TaskLifecycle::Created
        | TaskLifecycle::Queued
        | TaskLifecycle::Preflight
        | TaskLifecycle::Preparing
        | TaskLifecycle::StartingSteamCmd => 0,
        TaskLifecycle::Connecting => 1,
        TaskLifecycle::RetrievingManifest => 2,
        TaskLifecycle::Allocating => 3,
        TaskLifecycle::Downloading => 4,
        TaskLifecycle::Verifying | TaskLifecycle::Finalizing | TaskLifecycle::Cancelling => 5,
        TaskLifecycle::Completed => 6,
        TaskLifecycle::Failed | TaskLifecycle::Cancelled | TaskLifecycle::Interrupted => 4,
    }
}

fn styled_bar<'a>(cfg: &ThemeConfig, frac: f32, h: f32, fill: Color) -> Element<'a, Message> {
    let c = cfg.colors();
    let clamped = frac.clamp(0.0, 1.0);
    let track =
        container(Space::new().width(Length::Fill).height(Length::Fixed(h))).style(move |_| {
            container::Style {
                background: Some(Background::Color(with_alpha(c.background_secondary, 0.95))),
                border: Border {
                    color: with_alpha(c.border_subtle, 0.5),
                    width: 0.5,
                    radius: radius::PILL.into(),
                },
                ..container::Style::default()
            }
        });
    let fill_pct = (clamped * 100.0).round() as u16;
    let bar = if fill_pct == 0 {
        Element::from(Space::new().width(Length::Fill).height(Length::Fixed(h)))
    } else if fill_pct >= 100 {
        container(Space::new().width(Length::Fill).height(Length::Fixed(h)))
            .width(Length::Fill)
            .style(move |_| container::Style {
                background: Some(Background::Color(fill)),
                border: Border {
                    radius: radius::PILL.into(),
                    ..Border::default()
                },
                ..container::Style::default()
            })
            .into()
    } else {
        row![
            container(Space::new().width(Length::Fill).height(Length::Fixed(h)))
                .width(Length::FillPortion(fill_pct))
                .style(move |_| container::Style {
                    background: Some(Background::Color(fill)),
                    border: Border {
                        radius: radius::PILL.into(),
                        ..Border::default()
                    },
                    ..container::Style::default()
                }),
            Space::new()
                .width(Length::FillPortion(100u16 - fill_pct))
                .height(Length::Fixed(h)),
        ]
        .width(Length::Fill)
        .into()
    };
    stack![track, bar].width(Length::Fill).into()
}

fn metric_cell<'a>(cfg: &ThemeConfig, label: &'static str, value: String) -> Element<'a, Message> {
    let c = cfg.colors();
    column![
        text(label).size(cfg.scaled_font(10.5)).color(c.text_muted),
        text(value)
            .font(jetbrains_mono(iced::font::Weight::Medium))
            .size(cfg.scaled_font(12.5))
            .color(c.text_primary),
    ]
    .spacing(2.0)
    .width(Length::FillPortion(1))
    .into()
}

fn artwork_badge<'a>(id: i64, w: f32, h: f32, border_col: Color) -> Element<'a, Message> {
    if let Some(handle) = cached_server_card_artwork(id) {
        container(
            image(handle)
                .width(Length::Fixed(w))
                .height(Length::Fixed(h))
                .content_fit(ContentFit::Cover),
        )
        .style(move |_| container::Style {
            border: Border {
                color: with_alpha(border_col, 0.7),
                width: 1.0,
                radius: radius::MEDIUM.into(),
            },
            ..container::Style::default()
        })
        .into()
    } else {
        container(icon_sized(Icon::Server, 20.0, border_col))
            .width(Length::Fixed(w))
            .height(Length::Fixed(h))
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .into()
    }
}

fn chip<'a>(cfg: &ThemeConfig, label: &str, color: Color) -> Element<'a, Message> {
    container(
        text(label.to_string())
            .font(inter(iced::font::Weight::Medium))
            .size(cfg.scaled_font(10.5))
            .color(color),
    )
    .padding(Padding::from([2.0, 8.0]))
    .style(move |_| container::Style {
        background: Some(Background::Color(with_alpha(color, 0.14))),
        border: Border {
            color: with_alpha(color, 0.42),
            width: 1.0,
            radius: radius::PILL.into(),
        },
        ..container::Style::default()
    })
    .into()
}
