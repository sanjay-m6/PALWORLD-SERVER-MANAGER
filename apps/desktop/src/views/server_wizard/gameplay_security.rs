//! Gameplay presets (`Casual`, `Balanced`, `Performance`, `PvP`, `Hardcore`, `Custom`)
//! and Security / Administrator / Startup preferences steps.

use iced::widget::{button, checkbox, column, container, row, text, Space};
use iced::{Alignment, Background, Border, Element, Length, Padding};
use psm_services::config_generator::ConfigGenerator;
use psm_theme::appearance::with_alpha;
use psm_theme::component_styles::input::InputStateKind;
use psm_theme::component_styles::notification::FeedbackTone;
use psm_theme::typography::{inter, jetbrains_mono, TypographyRole};
use psm_theme::{radius, spacing, ThemeConfig};
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::components::inputs::{form_field, password_input, styled_text_input, FormFieldProps};
use psm_ui::components::overlays::inline_alert;

use crate::message::Message;
use crate::server_wizard::state::GameplayPreset;
use crate::server_wizard::{config, WizardMessage, WizardMode};
use crate::state::AppState;

pub fn gameplay_view(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let d = &state.wizard.draft;

    let mut rows = column![].spacing(spacing::SM);
    for chunk in GameplayPreset::ALL.chunks(3) {
        let mut r = row![].spacing(spacing::SM).width(Length::Fill);
        for &preset in chunk {
            let selected = d.preset == preset;
            let p_cfg = ConfigGenerator::from_preset(preset.label());
            let spec_line = if preset == GameplayPreset::Custom {
                "Edit basic rates below".to_string()
            } else {
                format!(
                    "XP {:.1}× · Cap {:.1}× · Max {} · {}",
                    p_cfg.exp_rate,
                    p_cfg.pal_capture_rate,
                    p_cfg.server_player_max_num,
                    if p_cfg.is_pvp { "PvP" } else { "PvE" }
                )
            };
            r = r.push(
                button(
                    container(
                        column![
                            row![
                                text(preset.label())
                                    .font(inter(iced::font::Weight::Semibold))
                                    .size(cfg.scaled_font(13.5))
                                    .color(c.text_primary)
                                    .width(Length::Fill),
                                if selected {
                                    Element::from(icon_sized(Icon::CircleCheck, 14.0, c.accent))
                                } else {
                                    Element::from(Space::new().width(14.0))
                                },
                            ]
                            .align_y(Alignment::Center),
                            text(preset.description())
                                .size(cfg.scaled_font(11.0))
                                .color(c.text_secondary),
                            text(spec_line)
                                .font(jetbrains_mono(iced::font::Weight::Normal))
                                .size(cfg.scaled_font(10.0))
                                .color(if selected { c.accent } else { c.text_muted }),
                        ]
                        .spacing(5.0),
                    )
                    .width(Length::Fill)
                    .padding(Padding::from(12.0)),
                )
                .width(Length::FillPortion(1))
                .padding(0)
                .style(move |_, status| button::Style {
                    background: Some(Background::Color(if selected {
                        with_alpha(c.accent, 0.1)
                    } else {
                        match status {
                            button::Status::Hovered => with_alpha(c.surface_interactive, 0.65),
                            _ => with_alpha(c.background_secondary, 0.62),
                        }
                    })),
                    border: Border {
                        color: if selected {
                            c.accent
                        } else {
                            with_alpha(c.border_default, 0.45)
                        },
                        width: if selected { 1.5 } else { 1.0 },
                        radius: radius::MEDIUM.into(),
                    },
                    text_color: c.text_primary,
                    ..button::Style::default()
                })
                .on_press(Message::Wizard(WizardMessage::SelectPreset(preset))),
            );
        }
        rows = rows.push(r);
    }

    let custom_panel = container(
        column![
            text("Key Setup Parameters (no INI file written during registration)")
                .font(inter(iced::font::Weight::Medium))
                .size(cfg.scaled_font(12.0))
                .color(c.text_primary),
            row![
                form_field(
                    cfg,
                    FormFieldProps {
                        label: "Max Players",
                        required: true,
                        helper: Some("1–128"),
                        error: None,
                        success: None,
                    },
                    styled_text_input(
                        cfg,
                        "32",
                        &d.max_players_raw,
                        InputStateKind::Normal,
                        Some(|v| Message::Wizard(WizardMessage::MaxPlayersChanged(v))),
                    ),
                ),
                form_field(
                    cfg,
                    FormFieldProps {
                        label: "EXP Rate",
                        required: false,
                        helper: None,
                        error: None,
                        success: None,
                    },
                    styled_text_input(
                        cfg,
                        "1.0",
                        &d.custom_exp_rate,
                        InputStateKind::Normal,
                        Some(|v| Message::Wizard(WizardMessage::CustomExpRateChanged(v))),
                    ),
                ),
                form_field(
                    cfg,
                    FormFieldProps {
                        label: "Capture Rate",
                        required: false,
                        helper: None,
                        error: None,
                        success: None,
                    },
                    styled_text_input(
                        cfg,
                        "1.0",
                        &d.custom_capture_rate,
                        InputStateKind::Normal,
                        Some(|v| Message::Wizard(WizardMessage::CustomCaptureRateChanged(v))),
                    ),
                ),
                form_field(
                    cfg,
                    FormFieldProps {
                        label: "Gather Rate",
                        required: false,
                        helper: None,
                        error: None,
                        success: None,
                    },
                    styled_text_input(
                        cfg,
                        "1.0",
                        &d.custom_gather_rate,
                        InputStateKind::Normal,
                        Some(|v| Message::Wizard(WizardMessage::CustomGatherRateChanged(v))),
                    ),
                ),
            ]
            .spacing(spacing::SM),
        ]
        .spacing(10.0),
    )
    .width(Length::Fill)
    .padding(Padding::from(12.0))
    .style(move |_| container::Style {
        background: Some(Background::Color(with_alpha(c.background_secondary, 0.6))),
        border: Border {
            color: with_alpha(c.border_subtle, 0.65),
            width: 1.0,
            radius: radius::MEDIUM.into(),
        },
        ..container::Style::default()
    });

    let mut col = column![
        text("Gameplay Preset & Capacity")
            .font(inter(iced::font::Weight::Semibold))
            .size(cfg.scaled_font(TypographyRole::SectionTitle.spec().size))
            .color(c.text_primary),
        text("Switching presets preserves your credentials, directory, and ports. The Performance preset adjusts game-side entity caps only (no RAM trimming).")
            .size(cfg.scaled_font(12.0))
            .color(c.text_secondary),
        rows,
        custom_panel,
    ]
    .spacing(config::FIELD_GAP)
    .width(Length::Fill);

    if d.preset == GameplayPreset::Custom && d.custom_modified {
        col = col.push(form_field(
            cfg,
            FormFieldProps {
                label: "Difficulty Label",
                required: false,
                helper: Some(
                    "Stored in manager config metadata; the full INI editor is being prepared for a future release.",
                ),
                error: None,
                success: None,
            },
            styled_text_input(
                cfg,
                "None",
                &d.custom_difficulty,
                InputStateKind::Normal,
                Some(|v| Message::Wizard(WizardMessage::CustomDifficultyChanged(v))),
            ),
        ));
    }

    col.into()
}

pub fn security_view(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let d = &state.wizard.draft;
    let is_remote = d.mode == WizardMode::RegisterRemote;

    let mut col = column![
        text("Security, Remote Interfaces & Startup")
            .font(inter(iced::font::Weight::Semibold))
            .size(cfg.scaled_font(TypographyRole::SectionTitle.spec().size))
            .color(c.text_primary),
        inline_alert(
            cfg,
            FeedbackTone::Info,
            "Credential Storage Disclosure",
            "Passwords are stored inside local SQLite palworld_manager.db (not encrypted at rest in v2.0.0-alpha.1). Passwords are never written to plain drafts, events, logs, or review summaries.",
            None,
        ),
        row![
            form_field(
                cfg,
                FormFieldProps {
                    label: "Administrator Password",
                    required: d.rcon_enabled || d.rest_api_enabled,
                    helper: Some("Required when RCON or REST API is enabled. Never defaults to 'admin'."),
                    error: None,
                    success: None,
                },
                password_input(
                    cfg,
                    "Enter admin password",
                    &d.admin_password,
                    d.admin_password_revealed,
                    |v| Message::Wizard(WizardMessage::AdminPasswordChanged(v)),
                    Message::Wizard(WizardMessage::ToggleAdminPasswordReveal),
                ),
            ),
            form_field(
                cfg,
                FormFieldProps {
                    label: "Join Password (Optional)",
                    required: false,
                    helper: Some("Leave empty for an open server without a join password."),
                    error: None,
                    success: None,
                },
                password_input(
                    cfg,
                    "Optional join password",
                    &d.server_password,
                    d.server_password_revealed,
                    |v| Message::Wizard(WizardMessage::ServerPasswordChanged(v)),
                    Message::Wizard(WizardMessage::ToggleServerPasswordReveal),
                ),
            ),
        ]
        .spacing(spacing::MD),
        section_box(
            cfg,
            "Administration Interfaces (disabled by default for safety)",
            column![
                checkbox(d.rcon_enabled)
                    .label("Enable RCON interface")
                    .on_toggle(|v| Message::Wizard(WizardMessage::RconEnabledToggled(v))),
                checkbox(d.rest_api_enabled)
                    .label("Enable Palworld REST API")
                    .on_toggle(|v| Message::Wizard(WizardMessage::RestApiEnabledToggled(v))),
                checkbox(d.is_public)
                    .label("List server publicly (community server browser)")
                    .on_toggle(|v| Message::Wizard(WizardMessage::PublicToggled(v))),
            ]
            .spacing(8.0),
        ),
    ]
    .spacing(config::FIELD_GAP)
    .width(Length::Fill);

    if !is_remote {
        col = col.push(section_box(
            cfg,
            "Server Lifecycle Preferences (does not auto-start now or edit OS startup)",
            column![
                checkbox(d.auto_start)
                    .label("Automatically start this server when the manager launches")
                    .on_toggle(|v| Message::Wizard(WizardMessage::AutoStartToggled(v))),
                checkbox(d.auto_restart)
                    .label("Automatically restart this server after unexpected crash")
                    .on_toggle(|v| Message::Wizard(WizardMessage::AutoRestartToggled(v))),
                checkbox(d.run_as_admin)
                    .label("Request elevated launch flag for PalServer")
                    .on_toggle(|v| Message::Wizard(WizardMessage::RunAsAdminToggled(v))),
                checkbox(d.optimize_ram)
                    .label("Write Engine.ini GC tuning on future config saves (no forced RAM trimming)")
                    .on_toggle(|v| Message::Wizard(WizardMessage::OptimizeRamToggled(v))),
            ]
            .spacing(8.0),
        ));
    } else {
        col = col.push(
            text("Local process startup, elevation, and Engine.ini preferences do not apply to remote servers.")
                .size(cfg.scaled_font(11.5))
                .color(c.text_muted),
        );
    }

    col.into()
}

fn section_box<'a>(
    cfg: &ThemeConfig,
    title: &'static str,
    body: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    let c = cfg.colors();
    container(
        column![
            text(title)
                .font(inter(iced::font::Weight::Medium))
                .size(cfg.scaled_font(12.0))
                .color(c.text_primary),
            body.into(),
        ]
        .spacing(10.0),
    )
    .width(Length::Fill)
    .padding(Padding::from(12.0))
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
