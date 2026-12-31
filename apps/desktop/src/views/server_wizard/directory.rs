//! Step 3 (Create Local) — Installation directory management & read-only assessment.

use iced::widget::{column, container, row, text, Space};
use iced::{Alignment, Background, Border, Element, Length, Padding};
use psm_services::directory_validation::DirectoryStatus;
use psm_theme::appearance::with_alpha;
use psm_theme::component_styles::button::ButtonVariant;
use psm_theme::component_styles::notification::FeedbackTone;
use psm_theme::typography::{inter, jetbrains_mono, TypographyRole};
use psm_theme::{radius, spacing};
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::components::buttons::{icon_button, ui_button, ButtonProps, ButtonSize};
use psm_ui::components::inputs::path_input;
use psm_ui::components::overlays::inline_alert;

use crate::dashboard::metrics::format_bytes_iec;
use crate::message::Message;
use crate::server_wizard::{config, WizardMessage, WizardMode};
use crate::state::AppState;

pub fn view(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let w = &state.wizard;

    let browse_row = row![
        container(path_input(
            cfg,
            &w.draft.install_path,
            r"D:\PalworldServers\MyServer",
            |v| Message::Wizard(WizardMessage::InstallPathChanged(v)),
            Message::Wizard(WizardMessage::BrowseFolder),
        ))
        .width(Length::Fill),
        icon_button(
            cfg,
            Icon::X,
            ButtonSize::Medium,
            "Clear path",
            (!w.draft.install_path.is_empty())
                .then_some(Message::Wizard(WizardMessage::ClearInstallPath)),
        ),
        ui_button(
            cfg,
            ButtonProps::new(if w.dir_checking {
                "Checking…"
            } else {
                "Validate"
            })
            .variant(ButtonVariant::Secondary)
            .size(ButtonSize::Medium)
            .loading(w.dir_checking)
            .on_press(Message::Wizard(WizardMessage::ValidateDirectory)),
        ),
    ]
    .spacing(spacing::XS)
    .align_y(Alignment::Center);

    let mut col = column![
        text("Installation Directory")
            .font(inter(iced::font::Weight::Semibold))
            .size(cfg.scaled_font(TypographyRole::SectionTitle.spec().size))
            .color(c.text_primary),
        text("Validation is strictly read-only — no folders or files are created during registration.")
            .size(cfg.scaled_font(12.5))
            .color(c.text_secondary),
        Space::new().height(2.0),
        browse_row,
    ]
    .spacing(config::FIELD_GAP)
    .width(Length::Fill);

    if let Some(ref assess) = w.dir_assessment {
        let (tone, title) = match assess.status {
            DirectoryStatus::AbsentReady => (FeedbackTone::Success, "Directory Ready (New)"),
            DirectoryStatus::EmptyReady => (FeedbackTone::Success, "Empty Directory Ready"),
            DirectoryStatus::ExistingInstallation => (
                FeedbackTone::Warning,
                "Existing Palworld Installation Found",
            ),
            DirectoryStatus::OverlapsRegistered => {
                (FeedbackTone::Danger, "Overlaps Registered Server")
            }
            _ => (FeedbackTone::Danger, "Directory Unavailable"),
        };

        col = col.push(inline_alert(
            cfg,
            tone,
            title,
            assess.message.as_str(),
            if assess.status == DirectoryStatus::ExistingInstallation {
                Some((
                    "Switch to Import",
                    Message::Wizard(WizardMessage::SelectMode(WizardMode::ImportExisting)),
                ))
            } else {
                None
            },
        ));

        let mut meta = column![
            kv(
                cfg,
                "Normalized path",
                assess.normalized.display().to_string()
            ),
            kv(
                cfg,
                "Exists",
                if assess.exists {
                    "Yes"
                } else {
                    "No (created during installation)"
                }
                .to_string(),
            ),
        ]
        .spacing(6.0);
        if let Some(free) = assess.disk_available_bytes {
            meta = meta.push(kv(cfg, "Free volume space", format_bytes_iec(free)));
        }
        col = col.push(
            container(meta)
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
    } else {
        col = col.push(
            container(
                row![
                    icon_sized(Icon::Info, 14.0, c.text_muted),
                    text("Browse or enter a path, then click Validate to inspect it safely.")
                        .size(cfg.scaled_font(12.0))
                        .color(c.text_muted),
                ]
                .spacing(8.0)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding(Padding::from(12.0))
            .style(move |_| container::Style {
                background: Some(Background::Color(with_alpha(c.background_secondary, 0.55))),
                border: Border {
                    color: with_alpha(c.border_subtle, 0.55),
                    width: 1.0,
                    radius: radius::MEDIUM.into(),
                },
                ..container::Style::default()
            }),
        );
    }

    col.into()
}

fn kv<'a>(
    cfg: &psm_theme::ThemeConfig,
    label: &'static str,
    value: String,
) -> Element<'a, Message> {
    let c = cfg.colors();
    row![
        text(label)
            .size(cfg.scaled_font(11.5))
            .color(c.text_muted)
            .width(Length::Fixed(160.0)),
        text(value)
            .font(jetbrains_mono(iced::font::Weight::Normal))
            .size(cfg.scaled_font(11.5))
            .color(c.text_primary),
    ]
    .spacing(spacing::SM)
    .align_y(Alignment::Center)
    .into()
}
