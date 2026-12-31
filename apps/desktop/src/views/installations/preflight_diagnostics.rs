//! Preflight checks & read-only installation diagnostics side panel.

use iced::widget::{column, container, row, scrollable, text};
use iced::{Alignment, Background, Border, Element, Length, Padding};
use psm_services::installation_engine::PreflightStatus;
use psm_theme::appearance::with_alpha;
use psm_theme::component_styles::button::ButtonVariant;
use psm_theme::typography::{inter, jetbrains_mono};
use psm_theme::{radius, spacing, MaterialVariant};
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::components::buttons::{ui_button, ButtonProps, ButtonSize};

use crate::installations::InstallationsMessage;
use crate::message::Message;
use crate::state::AppState;

pub fn view(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let cfg_copy = *cfg;
    let inst = &state.installations;
    let selected_id = inst.selected_server(&state.servers).map(|s| s.id);

    let mut header = row![
        icon_sized(Icon::Shield, 15.0, c.accent),
        text("Preflight & Diagnostics")
            .font(inter(iced::font::Weight::Semibold))
            .size(cfg.scaled_font(13.0))
            .color(c.text_primary)
            .width(Length::Fill),
    ]
    .spacing(spacing::XS)
    .align_y(Alignment::Center);

    if let Some(sid) = selected_id {
        header = header.push(ui_button(
            cfg,
            ButtonProps::new(if inst.diagnostics_loading {
                "Running…"
            } else {
                "Run Diagnostics"
            })
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Compact)
            .loading(inst.diagnostics_loading)
            .on_press(Message::Installations(
                InstallationsMessage::RunDiagnostics(sid),
            )),
        ));
    }

    let mut body = column![].spacing(spacing::SM).width(Length::Fill);

    if let Some(ref pf) = inst.preflight {
        let tone = match pf.status {
            PreflightStatus::Ready => c.success,
            PreflightStatus::ReadyWithWarning => c.warning,
            PreflightStatus::Blocked => c.danger,
        };
        body = body.push(
            text(match pf.status {
                PreflightStatus::Ready => "All preflight checks passed.",
                PreflightStatus::ReadyWithWarning => "Ready with warnings — review items below.",
                PreflightStatus::Blocked => "Blocked — resolve requirements before starting.",
            })
            .size(cfg.scaled_font(11.5))
            .color(tone),
        );
        for item in &pf.checks {
            let ic = if item.passed && !item.warning {
                (Icon::CircleCheck, c.success)
            } else if item.warning {
                (Icon::AlertTriangle, c.warning)
            } else {
                (Icon::CircleX, c.danger)
            };
            body = body.push(
                row![
                    icon_sized(ic.0, 12.0, ic.1),
                    column![
                        text(item.label)
                            .font(inter(iced::font::Weight::Medium))
                            .size(cfg.scaled_font(11.0))
                            .color(c.text_primary),
                        text(&item.detail)
                            .size(cfg.scaled_font(10.5))
                            .color(c.text_secondary),
                    ]
                    .spacing(1.0),
                ]
                .spacing(6.0)
                .align_y(Alignment::Start),
            );
        }
    } else if let Some(ref diag) = inst.diagnostics {
        body = body.push(
            container(
                column![
                    diag_row(cfg, "SteamCMD", &diag.steamcmd_status),
                    diag_row(cfg, "Disk Space", &diag.disk_space),
                    diag_row(cfg, "Write Check", &diag.write_permissions),
                    diag_row(cfg, "Steam API", &diag.steam_status),
                    diag_row(cfg, "Firewall", &diag.firewall_status),
                ]
                .spacing(4.0),
            )
            .width(Length::Fill)
            .padding(Padding::from(10.0))
            .style(move |_| container::Style {
                background: Some(Background::Color(with_alpha(c.background_secondary, 0.7))),
                border: Border {
                    color: with_alpha(c.border_subtle, 0.65),
                    width: 1.0,
                    radius: radius::SMALL.into(),
                },
                ..container::Style::default()
            }),
        );
        for issue in &diag.issues {
            body = body.push(
                row![
                    icon_sized(Icon::AlertTriangle, 12.0, c.warning),
                    column![
                        text(&issue.cause)
                            .font(inter(iced::font::Weight::Medium))
                            .size(cfg.scaled_font(11.0))
                            .color(c.warning),
                        text(&issue.description)
                            .size(cfg.scaled_font(10.5))
                            .color(c.text_secondary),
                    ]
                    .spacing(1.0),
                ]
                .spacing(6.0),
            );
        }
    } else {
        body = body.push(
            text("Click Preflight or Run Diagnostics to perform read-only disk, branch, path, and SteamCMD checks without creating files.")
                .size(cfg.scaled_font(11.5))
                .color(c.text_muted),
        );
    }

    let col = column![header, scrollable(body).height(Length::Fill)].spacing(spacing::SM);

    container(col)
        .width(Length::Fill)
        .height(Length::Fixed(220.0))
        .padding(Padding::from(16.0))
        .style(move |_| {
            psm_theme::component_styles::surface::material_style(
                &cfg_copy,
                MaterialVariant::ContentSurface,
            )
        })
        .into()
}

fn diag_row<'a>(
    cfg: &psm_theme::ThemeConfig,
    label: &'static str,
    val: &'a str,
) -> Element<'a, Message> {
    let c = cfg.colors();
    row![
        text(label)
            .size(cfg.scaled_font(11.0))
            .color(c.text_muted)
            .width(Length::Fixed(95.0)),
        text(val)
            .font(jetbrains_mono(iced::font::Weight::Normal))
            .size(cfg.scaled_font(11.0))
            .color(c.text_primary),
    ]
    .spacing(spacing::XS)
    .into()
}
