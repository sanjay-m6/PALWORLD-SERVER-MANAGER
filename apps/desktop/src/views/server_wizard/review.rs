//! Final Review step with editable section jump links, masked credentials,
//! and structured Error / Warning / Info validation summary.

use iced::widget::{column, container, row, text};
use iced::{Alignment, Background, Border, Element, Length, Padding};
use psm_theme::appearance::with_alpha;
use psm_theme::component_styles::button::ButtonVariant;
use psm_theme::typography::{inter, jetbrains_mono, TypographyRole};
use psm_theme::{radius, spacing, ThemeConfig};
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::components::buttons::{ui_button, ButtonProps, ButtonSize};

use crate::message::Message;
use crate::server_wizard::validation::{collect_review_issues, ValidationSeverity};
use crate::server_wizard::{config, WizardMessage, WizardMode, WizardStep};
use crate::state::AppState;

pub fn view(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let w = &state.wizard;
    let d = &w.draft;
    let issues = collect_review_issues(w, &state.servers);

    let mut summary = column![].spacing(6.0);
    for issue in &issues {
        let (ic, col) = match issue.severity {
            ValidationSeverity::Error => (Icon::CircleX, c.danger),
            ValidationSeverity::Warning => (Icon::AlertTriangle, c.warning),
            ValidationSeverity::Info => (Icon::Info, c.information),
        };
        summary = summary.push(
            container(
                row![
                    icon_sized(ic, 13.0, col),
                    text(issue.message.clone())
                        .size(cfg.scaled_font(11.5))
                        .color(c.text_primary)
                        .width(Length::Fill),
                    ui_button(
                        cfg,
                        ButtonProps::new("Edit")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Compact)
                            .on_press(Message::Wizard(WizardMessage::JumpToStep(issue.step))),
                    ),
                ]
                .spacing(spacing::SM)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding(Padding::from([6.0, 10.0]))
            .style(move |_| container::Style {
                background: Some(Background::Color(with_alpha(col, 0.1))),
                border: Border {
                    color: with_alpha(col, 0.35),
                    width: 1.0,
                    radius: radius::SMALL.into(),
                },
                ..container::Style::default()
            }),
        );
    }

    let admin_state = if d.admin_password.is_empty() {
        "Not configured"
    } else {
        "Configured (masked)"
    };
    let join_state = if d.server_password.is_empty() {
        "Not configured"
    } else {
        "Configured (masked)"
    };

    let mut sections = column![review_section(
        cfg,
        "Setup Method & Identity",
        if d.mode == WizardMode::ImportExisting {
            WizardStep::ImportReview
        } else if d.mode == WizardMode::RegisterRemote {
            WizardStep::RemoteConnection
        } else {
            WizardStep::Identity
        },
        vec![
            ("Method", d.mode.label().to_string()),
            ("Display Name", d.display_name.clone()),
            (
                "Description",
                if d.description.trim().is_empty() {
                    "—".to_string()
                } else {
                    d.description.clone()
                },
            ),
        ],
    ),]
    .spacing(spacing::SM);

    if d.mode != WizardMode::RegisterRemote {
        sections = sections.push(review_section(
            cfg,
            "Installation & Branch",
            if d.mode == WizardMode::ImportExisting {
                WizardStep::DetectExisting
            } else {
                WizardStep::Directory
            },
            vec![
                ("Directory", d.install_path.clone()),
                ("Readiness", w.resolved_readiness().label().to_string()),
                (
                    "Branch",
                    if d.branch_detected_unknown {
                        format!("{} (branch not detected)", d.branch)
                    } else {
                        d.branch.clone()
                    },
                ),
            ],
        ));
    } else {
        sections = sections.push(review_section(
            cfg,
            "Remote Endpoint",
            WizardStep::RemoteConnection,
            vec![
                ("Host", d.host.clone()),
                ("Connection Status", w.remote_test_status.summary()),
            ],
        ));
    }

    sections = sections
        .push(review_section(
            cfg,
            "Network & Capacity",
            if d.mode == WizardMode::RegisterRemote {
                WizardStep::RemoteConnection
            } else {
                WizardStep::Network
            },
            vec![
                (
                    "Game / Query",
                    format!("{} / {} (UDP)", d.game_port_raw, d.query_port_raw),
                ),
                (
                    "RCON / REST",
                    format!(
                        "{} ({}) / {} ({})",
                        d.rcon_port_raw,
                        if d.rcon_enabled { "on" } else { "off" },
                        d.rest_api_port_raw,
                        if d.rest_api_enabled { "on" } else { "off" }
                    ),
                ),
                (
                    "Preset / Max Players",
                    format!("{} · {}", d.preset.label(), d.max_players_raw),
                ),
            ],
        ))
        .push(review_section(
            cfg,
            "Security & Startup (masked)",
            WizardStep::Security,
            vec![
                ("Admin Password", admin_state.to_string()),
                ("Join Password", join_state.to_string()),
                (
                    "Public Listing",
                    if d.is_public { "Yes" } else { "No" }.to_string(),
                ),
                (
                    "Auto-start / Auto-restart",
                    format!(
                        "{} / {}",
                        if d.auto_start { "On" } else { "Off" },
                        if d.auto_restart { "On" } else { "Off" }
                    ),
                ),
            ],
        ));

    column![
        text("Final Review & Registration")
            .font(inter(iced::font::Weight::Semibold))
            .size(cfg.scaled_font(TypographyRole::SectionTitle.spec().size))
            .color(c.text_primary),
        text(match d.mode {
            WizardMode::CreateLocal => "Registers server metadata in SQLite only. No files are created and SteamCMD is not run.",
            WizardMode::ImportExisting => "Imports existing server metadata read-only. World data and INI files stay completely untouched.",
            WizardMode::RegisterRemote => "Registers this remote server profile in SQLite without contacting external hosts automatically.",
        })
        .size(cfg.scaled_font(12.0))
        .color(c.text_secondary),
        if !issues.is_empty() { summary } else { column![] },
        sections,
    ]
    .spacing(config::FIELD_GAP)
    .width(Length::Fill)
    .into()
}

fn review_section<'a>(
    cfg: &ThemeConfig,
    title: &'static str,
    edit_step: WizardStep,
    rows: Vec<(&'static str, String)>,
) -> Element<'a, Message> {
    let c = cfg.colors();
    let mut body = column![row![
        text(title)
            .font(inter(iced::font::Weight::Semibold))
            .size(cfg.scaled_font(12.5))
            .color(c.text_primary)
            .width(Length::Fill),
        ui_button(
            cfg,
            ButtonProps::new("Edit")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Compact)
                .on_press(Message::Wizard(WizardMessage::JumpToStep(edit_step))),
        ),
    ]
    .align_y(Alignment::Center)]
    .spacing(4.0);

    for (k, v) in rows {
        body = body.push(
            row![
                text(k)
                    .size(cfg.scaled_font(11.5))
                    .color(c.text_muted)
                    .width(Length::Fixed(165.0)),
                text(v)
                    .font(jetbrains_mono(iced::font::Weight::Normal))
                    .size(cfg.scaled_font(11.5))
                    .color(c.text_primary),
            ]
            .spacing(spacing::SM),
        );
    }

    container(body)
        .width(Length::Fill)
        .padding(Padding::from([10.0, 14.0]))
        .style(move |_| container::Style {
            background: Some(Background::Color(with_alpha(c.background_secondary, 0.65))),
            border: Border {
                color: with_alpha(c.border_subtle, 0.68),
                width: 1.0,
                radius: radius::MEDIUM.into(),
            },
            ..container::Style::default()
        })
        .into()
}
