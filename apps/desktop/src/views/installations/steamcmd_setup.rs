//! SteamCMD detection, setup, and explicit bootstrap management tab.

use iced::widget::{column, container, row, text};
use iced::{Alignment, Background, Border, Element, Length, Padding};
use psm_services::steamcmd_engine::SteamCmdStatus;
use psm_theme::appearance::with_alpha;
use psm_theme::component_styles::button::ButtonVariant;
use psm_theme::component_styles::notification::FeedbackTone;
use psm_theme::typography::{inter, jetbrains_mono, TypographyRole};
use psm_theme::{radius, spacing, MaterialVariant};
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::components::buttons::{ui_button, ButtonProps, ButtonSize};
use psm_ui::components::data::key_value_row;
use psm_ui::components::feedback::indeterminate_progress;
use psm_ui::components::overlays::inline_alert;

use crate::installations::InstallationsMessage;
use crate::message::Message;
use crate::state::AppState;

pub fn view(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let cfg_copy = *cfg;
    let inst = &state.installations;
    let sc = &inst.steamcmd;

    let (status_color, status_icon) = match sc.status {
        SteamCmdStatus::Ready | SteamCmdStatus::Detected => (c.success, Icon::CircleCheck),
        SteamCmdStatus::Preparing | SteamCmdStatus::Updating | SteamCmdStatus::Busy => {
            (c.accent, Icon::RefreshCw)
        }
        SteamCmdStatus::Failed | SteamCmdStatus::Unsupported => (c.danger, Icon::CircleX),
        _ => (c.warning, Icon::AlertTriangle),
    };

    let mut col = column![row![
        icon_sized(status_icon, 22.0, status_color),
        column![
            text(format!("SteamCMD — {}", sc.status.label()))
                .font(inter(iced::font::Weight::Semibold))
                .size(cfg.scaled_font(TypographyRole::SectionTitle.spec().size))
                .color(c.text_primary),
            text(&sc.message)
                .size(cfg.scaled_font(12.0))
                .color(c.text_secondary),
        ]
        .spacing(2.0)
        .width(Length::Fill),
    ]
    .spacing(spacing::MD)
    .align_y(Alignment::Center),]
    .spacing(spacing::MD);

    if inst.steamcmd_preparing {
        col = col.push(indeterminate_progress(
            cfg,
            inst.steamcmd_status_text
                .as_deref()
                .unwrap_or("Preparing official SteamCMD archive…"),
            0.5,
        ));
    }

    let meta = container(
        column![
            key_value_row(cfg, "Platform", sc.platform),
            key_value_row(cfg, "Source", sc.source.label()),
            key_value_row(
                cfg,
                "Executable",
                sc.executable_path
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "Not located".to_string()),
            ),
            key_value_row(
                cfg,
                "Working Directory",
                sc.working_dir
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "—".to_string()),
            ),
            key_value_row(
                cfg,
                "Official Distribution",
                "steamcdn-a.akamaihd.net (HTTPS, App ID 2394010)",
            ),
        ]
        .spacing(6.0),
    )
    .width(Length::Fill)
    .padding(Padding::from(12.0))
    .style(move |_| container::Style {
        background: Some(Background::Color(with_alpha(c.background_secondary, 0.7))),
        border: Border {
            color: with_alpha(c.border_subtle, 0.7),
            width: 1.0,
            radius: radius::MEDIUM.into(),
        },
        ..container::Style::default()
    });

    col = col.push(meta);

    if !sc.supports_auto_bootstrap {
        col = col.push(inline_alert(
            cfg,
            FeedbackTone::Info,
            "Linux Prerequisite",
            "On Linux, install SteamCMD via your distribution package manager (no automatic sudo commands are run). Once installed, pick the binary with Browse Existing.",
            None,
        ));
    } else if !sc.status.is_usable() {
        col = col.push(inline_alert(
            cfg,
            FeedbackTone::Warning,
            "SteamCMD Required",
            "SteamCMD is downloaded only when you explicitly click Install SteamCMD. Archive extraction enforces strict path-traversal and size limits; note that Valve does not publish a detached checksum for the installer ZIP.",
            None,
        ));
    }

    let mut actions = row![
        ui_button(
            cfg,
            ButtonProps::new("Detect Automatically")
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Small)
                .leading(Icon::RefreshCw)
                .on_press(Message::Installations(InstallationsMessage::DetectSteamCmd)),
        ),
        ui_button(
            cfg,
            ButtonProps::new("Browse Existing")
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Small)
                .leading(Icon::FolderOpen)
                .on_press(Message::Installations(InstallationsMessage::BrowseSteamCmd)),
        ),
    ]
    .spacing(spacing::SM)
    .align_y(Alignment::Center);

    if sc.supports_auto_bootstrap && !inst.steamcmd_preparing && !sc.status.is_usable() {
        actions = actions.push(ui_button(
            cfg,
            ButtonProps::new("Install SteamCMD")
                .variant(ButtonVariant::Primary)
                .size(ButtonSize::Small)
                .leading(Icon::Download)
                .on_press(Message::Installations(
                    InstallationsMessage::InstallSteamCmd,
                )),
        ));
    }
    if sc.status.is_usable() {
        actions = actions
            .push(ui_button(
                cfg,
                ButtonProps::new("Verify Setup")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Small)
                    .on_press(Message::Installations(InstallationsMessage::VerifySteamCmd)),
            ))
            .push(ui_button(
                cfg,
                ButtonProps::new("Open Folder")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Small)
                    .on_press(Message::Installations(
                        InstallationsMessage::OpenSteamCmdFolder,
                    )),
            ));
    }

    col = col.push(actions).push(
        text("Palworld Dedicated Server (App ID 2394010) uses anonymous Steam login. Personal Steam credentials are never requested.")
            .font(jetbrains_mono(iced::font::Weight::Normal))
            .size(cfg.scaled_font(11.0))
            .color(c.text_muted),
    );

    container(col)
        .width(Length::Fill)
        .padding(Padding::from(20.0))
        .style(move |_| {
            psm_theme::component_styles::surface::material_style(
                &cfg_copy,
                MaterialVariant::ContentSurface,
            )
        })
        .into()
}
