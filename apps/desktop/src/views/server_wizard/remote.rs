//! Remote server connection step (no local directory, bounded optional REST API probe).

use iced::widget::{checkbox, column, container, row, text, Space};
use iced::{Alignment, Background, Border, Element, Length, Padding};
use psm_services::server_registration::RemoteTestStatus;
use psm_theme::appearance::with_alpha;
use psm_theme::component_styles::button::ButtonVariant;
use psm_theme::component_styles::input::InputStateKind;
use psm_theme::component_styles::notification::FeedbackTone;
use psm_theme::typography::{inter, TypographyRole};
use psm_theme::{radius, spacing};
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::components::buttons::{ui_button, ButtonProps, ButtonSize};
use psm_ui::components::inputs::{
    form_field, password_input, port_input, styled_text_input, FormFieldProps,
};
use psm_ui::components::overlays::inline_alert;

use crate::message::Message;
use crate::server_wizard::validation::validate_remote_host;
use crate::server_wizard::{config, WizardMessage};
use crate::state::AppState;

pub fn view(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let w = &state.wizard;
    let d = &w.draft;

    let host_err = if d.host.is_empty() {
        None
    } else {
        validate_remote_host(&d.host).err()
    };

    let test_tone = match w.remote_test_status {
        RemoteTestStatus::Connected(_) => FeedbackTone::Success,
        RemoteTestStatus::NotTested => FeedbackTone::Neutral,
        _ => FeedbackTone::Warning,
    };

    column![
        text("Connect Remote Server")
            .font(inter(iced::font::Weight::Semibold))
            .size(cfg.scaled_font(TypographyRole::SectionTitle.spec().size))
            .color(c.text_primary),
        inline_alert(
            cfg,
            FeedbackTone::Info,
            "Remote Profile Capabilities",
            "Remote profiles require no local folder or SteamCMD. Local process start/stop, filesystem browsing, and host sysinfo metrics remain unavailable.",
            None,
        ),
        row![
            form_field(
                cfg,
                FormFieldProps {
                    label: "Display Name",
                    required: true,
                    helper: None,
                    error: None,
                    success: None,
                },
                styled_text_input(
                    cfg,
                    "EU-Central Guild Node",
                    &d.display_name,
                    InputStateKind::Normal,
                    Some(|v| Message::Wizard(WizardMessage::DisplayNameChanged(v))),
                ),
            ),
            form_field(
                cfg,
                FormFieldProps {
                    label: "Hostname or IPv4 / IPv6",
                    required: true,
                    helper: Some("No wildcard bind addresses (0.0.0.0 / ::)."),
                    error: host_err,
                    success: None,
                },
                styled_text_input(
                    cfg,
                    "pal-eu.example.net",
                    &d.host,
                    InputStateKind::Normal,
                    Some(|v| Message::Wizard(WizardMessage::HostChanged(v))),
                ),
            ),
        ]
        .spacing(spacing::MD),
        row![
            form_field(
                cfg,
                FormFieldProps {
                    label: "Game Port (UDP)",
                    required: true,
                    helper: None,
                    error: None,
                    success: None,
                },
                port_input(cfg, &d.game_port_raw, |v| {
                    Message::Wizard(WizardMessage::GamePortChanged(v))
                }),
            ),
            form_field(
                cfg,
                FormFieldProps {
                    label: "REST API Port (TCP)",
                    required: d.rest_api_enabled,
                    helper: None,
                    error: None,
                    success: None,
                },
                port_input(cfg, &d.rest_api_port_raw, |v| {
                    Message::Wizard(WizardMessage::RestApiPortChanged(v))
                }),
            ),
        ]
        .spacing(spacing::MD),
        checkbox(d.rest_api_enabled)
            .label("Enable REST API connection testing")
            .on_toggle(|v| Message::Wizard(WizardMessage::RestApiEnabledToggled(v))),
        if d.rest_api_enabled {
            Element::from(form_field(
                cfg,
                FormFieldProps {
                    label: "Admin Password (for REST test)",
                    required: true,
                    helper: Some("Only sent to this explicit host on clicking Test Connection."),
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
            ))
        } else {
            Space::new().height(0.0).into()
        },
        container(
            row![
                icon_sized(
                    match w.remote_test_status {
                        RemoteTestStatus::Connected(_) => Icon::CircleCheck,
                        RemoteTestStatus::NotTested => Icon::Info,
                        _ => Icon::AlertTriangle,
                    },
                    14.0,
                    test_tone.color(cfg),
                ),
                text(w.remote_test_status.summary())
                    .size(cfg.scaled_font(12.0))
                    .color(c.text_primary)
                    .width(Length::Fill),
                if w.remote_testing {
                    ui_button(
                        cfg,
                        ButtonProps::new("Cancel")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Compact)
                            .on_press(Message::Wizard(WizardMessage::CancelRemoteTest)),
                    )
                } else {
                    ui_button(
                        cfg,
                        ButtonProps::new("Test Connection")
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Small)
                            .on_press(Message::Wizard(WizardMessage::TestRemoteConnection)),
                    )
                },
            ]
            .spacing(spacing::SM)
            .align_y(Alignment::Center),
        )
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
