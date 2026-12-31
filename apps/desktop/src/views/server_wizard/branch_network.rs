//! Branch selection (default verified `public` + optional Steam beta key) and
//! intelligent Network & Port allocation step with inline conflict resolution.

use iced::widget::{button, column, container, row, text, Space};
use iced::{Alignment, Background, Border, Element, Length, Padding};
use psm_services::server_registration::{PortCheckStatus, PortRoleAssessment};
use psm_theme::appearance::with_alpha;
use psm_theme::component_styles::button::ButtonVariant;
use psm_theme::component_styles::input::InputStateKind;
use psm_theme::component_styles::notification::FeedbackTone;
use psm_theme::typography::{inter, jetbrains_mono, TypographyRole};
use psm_theme::{radius, spacing, ThemeConfig};
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::components::buttons::{ui_button, ButtonProps, ButtonSize};
use psm_ui::components::inputs::{form_field, port_input, styled_text_input, FormFieldProps};
use psm_ui::components::overlays::inline_alert;

use crate::message::Message;
use crate::server_wizard::{config, WizardMessage, WizardMode};
use crate::state::AppState;

pub fn branch_view(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let d = &state.wizard.draft;
    let is_import = d.mode == WizardMode::ImportExisting;

    let mut col = column![
        text("Server Branch & Deployment")
            .font(inter(iced::font::Weight::Semibold))
            .size(cfg.scaled_font(TypographyRole::SectionTitle.spec().size))
            .color(c.text_primary),
        text(if is_import {
            "Preserves the detected branch record without running SteamCMD or switching installed files."
        } else {
            "Select the Steam deployment branch recorded for future installation."
        })
        .size(cfg.scaled_font(12.5))
        .color(c.text_secondary),
    ]
    .spacing(config::FIELD_GAP)
    .width(Length::Fill);

    if d.branch_detected_unknown {
        col = col.push(inline_alert(
            cfg,
            FeedbackTone::Warning,
            "Branch Not Detected",
            "appmanifest_2394010.acf did not specify a Steam BetaKey. Confirm the branch metadata below or keep 'public'.",
            None,
        ));
    }

    let is_public_sel = d.branch.trim().is_empty() || d.branch.eq_ignore_ascii_case("public");
    let public_card = button(
        container(
            row![
                container(icon_sized(Icon::Shield, 18.0, c.accent))
                    .width(Length::Fixed(36.0))
                    .height(Length::Fixed(36.0))
                    .align_x(Alignment::Center)
                    .align_y(Alignment::Center)
                    .style(move |_| container::Style {
                        background: Some(Background::Color(with_alpha(c.accent, 0.14))),
                        border: Border {
                            color: with_alpha(c.accent, 0.4),
                            width: 1.0,
                            radius: radius::MEDIUM.into(),
                        },
                        ..container::Style::default()
                    }),
                column![
                    text("Public Release (Default)")
                        .font(inter(iced::font::Weight::Semibold))
                        .size(cfg.scaled_font(13.5))
                        .color(c.text_primary),
                    text("Recommended official Palworld Dedicated Server Steam branch (public).")
                        .size(cfg.scaled_font(11.5))
                        .color(c.text_secondary),
                ]
                .spacing(2.0)
                .width(Length::Fill),
                if is_public_sel {
                    Element::from(icon_sized(Icon::CircleCheck, 16.0, c.accent))
                } else {
                    Element::from(Space::new().width(16.0))
                },
            ]
            .spacing(spacing::MD)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding(Padding::from(14.0)),
    )
    .width(Length::Fill)
    .padding(0)
    .style(move |_, status| button::Style {
        background: Some(Background::Color(if is_public_sel {
            with_alpha(c.accent, 0.08)
        } else {
            match status {
                button::Status::Hovered => with_alpha(c.surface_interactive, 0.65),
                _ => with_alpha(c.background_secondary, 0.65),
            }
        })),
        border: Border {
            color: if is_public_sel {
                c.accent
            } else {
                with_alpha(c.border_default, 0.45)
            },
            width: if is_public_sel { 1.5 } else { 1.0 },
            radius: radius::MEDIUM.into(),
        },
        text_color: c.text_primary,
        ..button::Style::default()
    })
    .on_press(Message::Wizard(WizardMessage::BranchChanged(
        "public".to_string(),
    )));

    col = col.push(public_card).push(form_field(
        cfg,
        FormFieldProps {
            label: "Optional Custom Steam Beta Branch Key",
            required: false,
            helper: Some("Leave as 'public' unless you have verified access to a specific Steam -beta branch key. No branch downloads occur during registration."),
            error: None,
            success: None,
        },
        styled_text_input(
            cfg,
            "public",
            &d.branch,
            InputStateKind::Normal,
            Some(|v| Message::Wizard(WizardMessage::BranchChanged(v))),
        ),
    ));

    col.into()
}

pub fn network_view(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let w = &state.wizard;
    let d = &w.draft;

    let toolbar = row![
        column![
            text("Network & Port Allocation")
                .font(inter(iced::font::Weight::Semibold))
                .size(cfg.scaled_font(TypographyRole::SectionTitle.spec().size))
                .color(c.text_primary),
            text("Distinct TCP/UDP ports prevent conflicts between local dedicated servers.")
                .size(cfg.scaled_font(12.5))
                .color(c.text_secondary),
        ]
        .spacing(2.0)
        .width(Length::Fill),
        ui_button(
            cfg,
            ButtonProps::new(if w.ports_checking {
                "Checking…"
            } else {
                "Find Available Ports"
            })
            .variant(ButtonVariant::Secondary)
            .size(ButtonSize::Small)
            .leading(Icon::RefreshCw)
            .loading(w.ports_checking)
            .on_press(Message::Wizard(WizardMessage::AutoAllocatePorts)),
        ),
        ui_button(
            cfg,
            ButtonProps::new("Re-check")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Small)
                .on_press(Message::Wizard(WizardMessage::ValidatePorts)),
        ),
    ]
    .spacing(spacing::SM)
    .align_y(Alignment::Center);

    let pa = w.port_assessment.as_ref();

    let grid = column![
        row![
            port_block(
                cfg,
                "Game Port (UDP)",
                &d.game_port_raw,
                |v| Message::Wizard(WizardMessage::GamePortChanged(v)),
                pa.map(|a| &a.game),
            ),
            port_block(
                cfg,
                "Query Port (UDP)",
                &d.query_port_raw,
                |v| Message::Wizard(WizardMessage::QueryPortChanged(v)),
                pa.map(|a| &a.query),
            ),
        ]
        .spacing(spacing::MD),
        row![
            port_block(
                cfg,
                if d.rcon_enabled {
                    "RCON Port (TCP · Enabled)"
                } else {
                    "RCON Port (TCP · Disabled)"
                },
                &d.rcon_port_raw,
                |v| Message::Wizard(WizardMessage::RconPortChanged(v)),
                pa.map(|a| &a.rcon),
            ),
            port_block(
                cfg,
                if d.rest_api_enabled {
                    "REST API Port (TCP · Enabled)"
                } else {
                    "REST API Port (TCP · Disabled)"
                },
                &d.rest_api_port_raw,
                |v| Message::Wizard(WizardMessage::RestApiPortChanged(v)),
                pa.map(|a| &a.rest_api),
            ),
        ]
        .spacing(spacing::MD),
    ]
    .spacing(spacing::MD);

    column![
        toolbar,
        grid,
        inline_alert(
            cfg,
            FeedbackTone::Info,
            "Firewall & NAT Note",
            "Local port availability does not guarantee external internet reachability. Firewall rules and router forwarding are not altered during registration.",
            None,
        ),
    ]
    .spacing(config::FIELD_GAP)
    .width(Length::Fill)
    .into()
}

fn port_block<'a>(
    cfg: &ThemeConfig,
    label: &'static str,
    raw: &'a str,
    on_input: impl Fn(String) -> Message + 'a,
    assess: Option<&'a PortRoleAssessment>,
) -> Element<'a, Message> {
    let c = cfg.colors();
    let mut col = column![form_field(
        cfg,
        FormFieldProps {
            label,
            required: true,
            helper: None,
            error: None,
            success: None,
        },
        port_input(cfg, raw, on_input),
    )]
    .spacing(4.0)
    .width(Length::FillPortion(1));

    if let Some(a) = assess {
        let color = match a.status {
            PortCheckStatus::Available => c.success,
            PortCheckStatus::NotChecked => c.text_muted,
            PortCheckStatus::Unknown | PortCheckStatus::PermissionUnavailable => c.warning,
            _ => c.danger,
        };
        let mut status_line = row![
            icon_sized(
                match a.status {
                    PortCheckStatus::Available => Icon::CircleCheck,
                    PortCheckStatus::NotChecked => Icon::Info,
                    _ => Icon::AlertTriangle,
                },
                12.0,
                color,
            ),
            text(a.status.summary())
                .size(cfg.scaled_font(11.0))
                .color(color)
                .width(Length::Fill),
        ]
        .spacing(5.0)
        .align_y(Alignment::Center);

        if let Some(suggested) = a.suggested {
            status_line = status_line.push(
                button(
                    text(format!("Apply {suggested}"))
                        .font(jetbrains_mono(iced::font::Weight::Medium))
                        .size(cfg.scaled_font(10.5))
                        .color(c.accent),
                )
                .padding(Padding::from([2.0, 7.0]))
                .style(move |_, status| button::Style {
                    background: Some(Background::Color(match status {
                        button::Status::Hovered => with_alpha(c.accent, 0.2),
                        _ => with_alpha(c.accent, 0.1),
                    })),
                    border: Border {
                        color: with_alpha(c.accent, 0.45),
                        width: 1.0,
                        radius: radius::SMALL.into(),
                    },
                    text_color: c.accent,
                    ..button::Style::default()
                })
                .on_press(Message::Wizard(WizardMessage::ApplyPortSuggestion {
                    role: a.role,
                    port: suggested,
                })),
            );
        }
        col = col.push(status_line);
    }

    container(col)
        .width(Length::FillPortion(1))
        .padding(Padding::from(12.0))
        .style(move |_| container::Style {
            background: Some(Background::Color(with_alpha(c.background_secondary, 0.62))),
            border: Border {
                color: with_alpha(c.border_subtle, 0.65),
                width: 1.0,
                radius: radius::MEDIUM.into(),
            },
            ..container::Style::default()
        })
        .into()
}
