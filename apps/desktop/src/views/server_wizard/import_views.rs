//! Steps for Import Existing Server: read-only detection and masked INI configuration review.

use iced::widget::{column, container, row, text, Space};
use iced::{Alignment, Background, Border, Element, Length, Padding};
use psm_services::server_import::{FieldOrigin, InstallationDetectionKind};
use psm_theme::appearance::with_alpha;
use psm_theme::component_styles::button::ButtonVariant;
use psm_theme::component_styles::input::InputStateKind;
use psm_theme::component_styles::notification::FeedbackTone;
use psm_theme::typography::{inter, jetbrains_mono, TypographyRole};
use psm_theme::{radius, spacing, ThemeConfig};
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::components::buttons::{ui_button, ButtonProps, ButtonSize};
use psm_ui::components::inputs::{form_field, path_input, styled_text_input, FormFieldProps};
use psm_ui::components::overlays::inline_alert;

use crate::message::Message;
use crate::server_wizard::{config, WizardMessage};
use crate::state::AppState;

pub fn detect_view(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let w = &state.wizard;

    let picker = row![
        container(path_input(
            cfg,
            &w.draft.install_path,
            r"D:\Games\PalworldDedicatedServer",
            |v| Message::Wizard(WizardMessage::InstallPathChanged(v)),
            Message::Wizard(WizardMessage::BrowseFolder),
        ))
        .width(Length::Fill),
        ui_button(
            cfg,
            ButtonProps::new(if w.import_scanning {
                "Scanning…"
            } else {
                "Detect"
            })
            .variant(ButtonVariant::Secondary)
            .size(ButtonSize::Medium)
            .leading(Icon::Search)
            .loading(w.import_scanning)
            .on_press(Message::Wizard(WizardMessage::DetectInstallation)),
        ),
    ]
    .spacing(spacing::SM)
    .align_y(Alignment::Center);

    let mut col = column![
        text("Detect Existing Installation")
            .font(inter(iced::font::Weight::Semibold))
            .size(cfg.scaled_font(TypographyRole::SectionTitle.spec().size))
            .color(c.text_primary),
        text("Select an existing server folder, PalServer executable, config directory, or PalWorldSettings.ini. Detection is strictly read-only.")
            .size(cfg.scaled_font(12.5))
            .color(c.text_secondary),
        Space::new().height(2.0),
        picker,
    ]
    .spacing(config::FIELD_GAP)
    .width(Length::Fill);

    if let Some(ref res) = w.import_result {
        let tone = if res.detection == InstallationDetectionKind::AlreadyRegistered {
            FeedbackTone::Warning
        } else if res.detection.can_import() {
            FeedbackTone::Success
        } else {
            FeedbackTone::Danger
        };
        let cta = res.existing_registration.as_ref().map(|(id, _)| {
            (
                "Open Existing Server",
                Message::Wizard(WizardMessage::OpenExistingServer(*id)),
            )
        });

        let accent = tone.color(cfg);
        let mut alert_row = row![
            icon_sized(
                if tone == FeedbackTone::Success {
                    Icon::CircleCheck
                } else {
                    Icon::AlertTriangle
                },
                16.0,
                accent,
            ),
            column![
                text(res.detection.label())
                    .font(inter(iced::font::Weight::Semibold))
                    .size(cfg.scaled_font(12.5))
                    .color(c.text_primary),
                text(format!("Root: {}", res.install_root.display()))
                    .font(jetbrains_mono(iced::font::Weight::Normal))
                    .size(cfg.scaled_font(11.0))
                    .color(c.text_secondary),
            ]
            .spacing(2.0)
            .width(Length::Fill),
        ]
        .spacing(spacing::SM)
        .align_y(Alignment::Center);
        if let Some((cta_lbl, cta_msg)) = cta {
            alert_row = alert_row.push(ui_button(
                cfg,
                ButtonProps::new(cta_lbl)
                    .variant(ButtonVariant::Secondary)
                    .size(ButtonSize::Compact)
                    .on_press(cta_msg),
            ));
        }
        col = col.push(
            container(alert_row)
                .width(Length::Fill)
                .padding(Padding::from(12.0))
                .style(move |_| container::Style {
                    background: Some(Background::Color(with_alpha(accent, 0.12))),
                    border: Border {
                        color: with_alpha(accent, 0.42),
                        width: 1.0,
                        radius: radius::MEDIUM.into(),
                    },
                    ..container::Style::default()
                }),
        );

        let mut ev_col = column![].spacing(5.0);
        for item in &res.evidence {
            ev_col = ev_col.push(
                row![
                    icon_sized(Icon::CircleCheck, 12.0, tone.color(cfg)),
                    text(item)
                        .size(cfg.scaled_font(12.0))
                        .color(c.text_secondary),
                ]
                .spacing(6.0)
                .align_y(Alignment::Center),
            );
        }
        if let Some(ref warn) = res.malformed_warning {
            ev_col = ev_col.push(
                row![
                    icon_sized(Icon::AlertTriangle, 12.0, c.warning),
                    text(warn).size(cfg.scaled_font(12.0)).color(c.warning),
                ]
                .spacing(6.0)
                .align_y(Alignment::Center),
            );
        }

        col = col.push(
            container(ev_col)
                .width(Length::Fill)
                .padding(Padding::from(12.0))
                .style(move |_| container::Style {
                    background: Some(Background::Color(with_alpha(c.background_secondary, 0.72))),
                    border: Border {
                        color: with_alpha(c.border_subtle, 0.7),
                        width: 1.0,
                        radius: radius::MEDIUM.into(),
                    },
                    ..container::Style::default()
                }),
        );
    }

    col.into()
}

pub fn review_view(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let d = &state.wizard.draft;
    let Some(ref res) = state.wizard.import_result else {
        return inline_alert(
            cfg,
            FeedbackTone::Warning,
            "No Installation Scanned",
            "Return to Detect Server to inspect an existing folder first.",
            None,
        );
    };

    let origin = |k: &str| {
        res.field_origins
            .get(k)
            .copied()
            .unwrap_or(FieldOrigin::Missing)
    };

    let summary_rows = column![
        import_row(
            cfg,
            "Platform",
            res.detected_platform.to_string(),
            FieldOrigin::Imported,
        ),
        import_row(
            cfg,
            "Saved world data",
            if res.saved_world_present {
                "Present (preserved untouched)".to_string()
            } else {
                "None detected".to_string()
            },
            if res.saved_world_present {
                FieldOrigin::Imported
            } else {
                FieldOrigin::Missing
            },
        ),
        import_row(
            cfg,
            "Steam branch",
            res.branch.clone().unwrap_or_else(|| "Unknown".to_string()),
            if res.branch.is_some() {
                FieldOrigin::Imported
            } else {
                FieldOrigin::Missing
            },
        ),
        import_row(
            cfg,
            "Game / Query / RCON / REST",
            format!(
                "{} / {} / {} / {}",
                res.game_port
                    .map(|p| p.to_string())
                    .unwrap_or_else(|| "—".into()),
                res.query_port
                    .map(|p| p.to_string())
                    .unwrap_or_else(|| "—".into()),
                res.rcon_port
                    .map(|p| p.to_string())
                    .unwrap_or_else(|| "—".into()),
                res.rest_api_port
                    .map(|p| p.to_string())
                    .unwrap_or_else(|| "—".into()),
            ),
            origin("game_port"),
        ),
        import_row(
            cfg,
            "Max Players",
            res.max_players
                .map(|n| n.to_string())
                .unwrap_or_else(|| "—".into()),
            origin("max_players"),
        ),
        import_row(
            cfg,
            "Admin Password",
            if res.admin_password_configured {
                "Configured (masked)".to_string()
            } else {
                "Not configured".to_string()
            },
            origin("admin_password"),
        ),
        import_row(
            cfg,
            "Server Password",
            if res.server_password_configured {
                "Configured (masked)".to_string()
            } else {
                "Not configured".to_string()
            },
            origin("server_password"),
        ),
        import_row(
            cfg,
            "Preserved unknown INI keys",
            format!("{} key(s) untouched on disk", res.unknown_keys_count),
            FieldOrigin::Imported,
        ),
    ]
    .spacing(6.0);

    column![
        text("Import Configuration Review")
            .font(inter(iced::font::Weight::Semibold))
            .size(cfg.scaled_font(TypographyRole::SectionTitle.spec().size))
            .color(c.text_primary),
        inline_alert(
            cfg,
            FeedbackTone::Info,
            "Read-Only Import Guarantee",
            "Registering this server never rewrites PalWorldSettings.ini, Engine.ini, Steam manifests, or saved worlds. Any edits below apply only to manager metadata.",
            None,
        ),
        form_field(
            cfg,
            FormFieldProps {
                label: "Manager Display Name",
                required: true,
                helper: Some("Changes here do not alter PalWorldSettings.ini on disk."),
                error: None,
                success: None,
            },
            styled_text_input(
                cfg,
                "Server name",
                &d.display_name,
                InputStateKind::Normal,
                Some(|v| Message::Wizard(WizardMessage::DisplayNameChanged(v))),
            ),
        ),
        container(summary_rows)
            .width(Length::Fill)
            .padding(Padding::from(12.0))
            .style(move |_| container::Style {
                background: Some(Background::Color(with_alpha(c.background_secondary, 0.72))),
                border: Border {
                    color: with_alpha(c.border_subtle, 0.7),
                    width: 1.0,
                    radius: radius::MEDIUM.into(),
                },
                ..container::Style::default()
            }),
    ]
    .spacing(config::FIELD_GAP)
    .width(Length::Fill)
    .into()
}

fn import_row<'a>(
    cfg: &ThemeConfig,
    label: &'static str,
    value: String,
    origin: FieldOrigin,
) -> Element<'a, Message> {
    let c = cfg.colors();
    let badge_color = match origin {
        FieldOrigin::Imported => c.success,
        FieldOrigin::Missing => c.warning,
        FieldOrigin::DefaultSuggestion => c.information,
        FieldOrigin::Attention => c.danger,
    };
    row![
        text(label)
            .size(cfg.scaled_font(11.5))
            .color(c.text_secondary)
            .width(Length::Fixed(185.0)),
        text(value)
            .font(jetbrains_mono(iced::font::Weight::Normal))
            .size(cfg.scaled_font(11.5))
            .color(c.text_primary)
            .width(Length::Fill),
        container(
            text(origin.label())
                .size(cfg.scaled_font(10.0))
                .color(badge_color),
        )
        .padding(Padding::from([2.0, 7.0]))
        .style(move |_| container::Style {
            background: Some(Background::Color(with_alpha(badge_color, 0.14))),
            border: Border {
                color: with_alpha(badge_color, 0.4),
                width: 1.0,
                radius: radius::PILL.into(),
            },
            ..container::Style::default()
        }),
    ]
    .spacing(spacing::SM)
    .align_y(Alignment::Center)
    .into()
}
