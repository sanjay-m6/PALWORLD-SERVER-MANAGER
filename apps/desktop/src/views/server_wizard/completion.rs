//! Registration progress and completion views preparing the typed Phase 7 installation handoff.

use iced::widget::{column, container, row, text, Space};
use iced::{Alignment, Background, Border, Element, Length, Padding};
use psm_theme::appearance::with_alpha;
use psm_theme::component_styles::button::ButtonVariant;
use psm_theme::component_styles::notification::FeedbackTone;
use psm_theme::typography::{inter, jetbrains_mono, TypographyRole};
use psm_theme::{radius, spacing};
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::components::buttons::{ui_button, ButtonProps, ButtonSize};
use psm_ui::components::feedback::indeterminate_progress;
use psm_ui::components::overlays::inline_alert;

use crate::message::Message;
use crate::server_wizard::{WizardMessage, WizardMode};
use crate::state::AppState;

pub fn registering_view(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    column![
        text("Registering Server…")
            .font(inter(iced::font::Weight::Semibold))
            .size(cfg.scaled_font(TypographyRole::SectionTitle.spec().size))
            .color(c.text_primary),
        text("Committing server record inside a SQLite transaction. Do not close the application until finished.")
            .size(cfg.scaled_font(12.5))
            .color(c.text_secondary),
        Space::new().height(8.0),
        indeterminate_progress(cfg, "Writing transactional server record…", 0.45),
    ]
    .spacing(spacing::MD)
    .width(Length::Fill)
    .into()
}

pub fn completed_view(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let Some(ref outcome) = state.wizard.outcome else {
        return text("No registration result available.").into();
    };
    let (title, body) = match outcome.mode {
        WizardMode::CreateLocal => (
            "Server registered successfully.",
            "Your server metadata is saved and ready for installation. No server files were downloaded or launched.",
        ),
        WizardMode::ImportExisting => (
            "Server imported successfully.",
            "Existing server files, INI configuration, and world data have been preserved untouched.",
        ),
        WizardMode::RegisterRemote => (
            "Remote server registered.",
            if outcome.remote_verified {
                "Remote endpoint connectivity was verified via REST API."
            } else {
                "Saved as an unverified remote profile. You can test connectivity later once REST API access is ready."
            },
        ),
    };

    let mut col = column![
        row![
            container(icon_sized(Icon::CircleCheck, 24.0, c.success))
                .width(Length::Fixed(44.0))
                .height(Length::Fixed(44.0))
                .align_x(Alignment::Center)
                .align_y(Alignment::Center)
                .style(move |_| container::Style {
                    background: Some(Background::Color(with_alpha(c.success, 0.16))),
                    border: Border {
                        color: with_alpha(c.success, 0.45),
                        width: 1.0,
                        radius: radius::PILL.into(),
                    },
                    ..container::Style::default()
                }),
            column![
                text(title)
                    .font(inter(iced::font::Weight::Semibold))
                    .size(cfg.scaled_font(TypographyRole::SectionTitle.spec().size))
                    .color(c.text_primary),
                text(body)
                    .size(cfg.scaled_font(12.5))
                    .color(c.text_secondary),
            ]
            .spacing(2.0),
        ]
        .spacing(spacing::MD)
        .align_y(Alignment::Center),
        container(
            column![
                meta_row(cfg, "Assigned Server ID", outcome.server.id.to_string()),
                meta_row(cfg, "Display Name", outcome.server.name.clone()),
                meta_row(cfg, "Branch", outcome.server.branch.clone()),
                meta_row(
                    cfg,
                    "Readiness State",
                    outcome.readiness.label().to_string()
                ),
                if !outcome.server.is_remote {
                    meta_row(
                        cfg,
                        "Installation Directory",
                        outcome.server.install_path.display().to_string(),
                    )
                } else {
                    meta_row(cfg, "Host", outcome.server.host.clone())
                },
            ]
            .spacing(6.0),
        )
        .width(Length::Fill)
        .padding(Padding::from(14.0))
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
    .spacing(spacing::LG)
    .width(Length::Fill);

    if let Some(ref sync_err) = outcome.sync_warning {
        col = col.push(inline_alert(
            cfg,
            FeedbackTone::Warning,
            "Inventory Sync Warning",
            sync_err.as_str(),
            Some((
                "Retry Sync",
                Message::Wizard(WizardMessage::RetryInventorySync),
            )),
        ));
    }

    let mut actions = row![
        ui_button(
            cfg,
            ButtonProps::new("Return to Dashboard")
                .variant(ButtonVariant::Primary)
                .size(ButtonSize::Medium)
                .leading(Icon::Dashboard)
                .on_press(Message::Wizard(WizardMessage::FinishToDashboard)),
        ),
        ui_button(
            cfg,
            ButtonProps::new("View Server")
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Medium)
                .leading(Icon::Server)
                .on_press(Message::Wizard(WizardMessage::FinishToServer(
                    outcome.server.id,
                ))),
        ),
    ]
    .spacing(spacing::SM)
    .align_y(Alignment::Center);

    if outcome.mode == WizardMode::CreateLocal {
        actions = actions.push(ui_button(
            cfg,
            ButtonProps::new("Continue to Installation")
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Medium)
                .leading(Icon::Download)
                .tooltip("Open Installations with this server preselected (no automatic download)")
                .on_press(Message::Installations(
                    crate::installations::InstallationsMessage::OpenForServer(outcome.server.id),
                )),
        ));
    }

    col.push(actions).into()
}

fn meta_row<'a>(
    cfg: &psm_theme::ThemeConfig,
    label: &'static str,
    value: String,
) -> Element<'a, Message> {
    let c = cfg.colors();
    row![
        text(label)
            .size(cfg.scaled_font(11.5))
            .color(c.text_muted)
            .width(Length::Fixed(165.0)),
        text(value)
            .font(jetbrains_mono(iced::font::Weight::Normal))
            .size(cfg.scaled_font(11.5))
            .color(c.text_primary),
    ]
    .spacing(spacing::SM)
    .into()
}
