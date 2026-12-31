//! Step 2 (Create Local) — Server display name, description, suggested folder name, and artwork picker.

use iced::widget::{button, column, container, image, row, text, Space};
use iced::{Alignment, Background, Border, ContentFit, Element, Length, Padding};
use psm_theme::appearance::with_alpha;
use psm_theme::component_styles::input::InputStateKind;
use psm_theme::typography::{inter, jetbrains_mono, TypographyRole};
use psm_theme::{radius, spacing};
use psm_ui::assets::cached_server_card_artwork;
use psm_ui::components::inputs::{form_field, styled_text_input, FormFieldProps};

use crate::message::Message;
use crate::server_wizard::validation::validate_display_name;
use crate::server_wizard::{config, WizardMessage};
use crate::state::AppState;

pub fn view(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let d = &state.wizard.draft;

    let name_err = if d.display_name.is_empty() {
        None
    } else {
        validate_display_name(&d.display_name).err()
    };
    let dup_warn = state.servers.iter().any(|s| {
        s.name.eq_ignore_ascii_case(d.display_name.trim()) && !d.display_name.trim().is_empty()
    });

    let suggested_folder =
        psm_services::directory_validation::sanitize_directory_name(&d.display_name);

    let mut artwork_row = row![].spacing(spacing::SM).align_y(Alignment::Center);
    for idx in 0u8..5 {
        let selected = d.artwork_index == Some(idx);
        let thumb: Element<'_, Message> = if let Some(h) = cached_server_card_artwork(idx as i64) {
            image(h)
                .width(Length::Fixed(108.0))
                .height(Length::Fixed(48.0))
                .content_fit(ContentFit::Cover)
                .into()
        } else {
            container(text(format!("#{}", idx + 1)).size(11.0).color(c.text_muted))
                .width(Length::Fixed(108.0))
                .height(Length::Fixed(48.0))
                .align_x(Alignment::Center)
                .align_y(Alignment::Center)
                .into()
        };
        artwork_row = artwork_row.push(
            button(thumb)
                .padding(2.0)
                .style(move |_, status| button::Style {
                    background: Some(Background::Color(if selected {
                        with_alpha(c.accent, 0.25)
                    } else {
                        c.background_secondary
                    })),
                    border: Border {
                        color: if selected {
                            c.accent
                        } else if matches!(status, button::Status::Hovered) {
                            with_alpha(c.accent, 0.55)
                        } else {
                            with_alpha(c.border_default, 0.5)
                        },
                        width: if selected { 2.0 } else { 1.0 },
                        radius: radius::MEDIUM.into(),
                    },
                    text_color: c.text_primary,
                    ..button::Style::default()
                })
                .on_press(Message::Wizard(WizardMessage::SelectArtwork(Some(idx)))),
        );
    }

    column![
        text("Server Identity")
            .font(inter(iced::font::Weight::Semibold))
            .size(cfg.scaled_font(TypographyRole::SectionTitle.spec().size))
            .color(c.text_primary),
        text("Display names support spaces, Unicode, and international characters separately from folder names.")
            .size(cfg.scaled_font(12.5))
            .color(c.text_secondary),
        Space::new().height(2.0),
        form_field(
            cfg,
            FormFieldProps {
                label: "Server Display Name",
                required: true,
                helper: if dup_warn {
                    Some("Note: another registered server shares this display name.")
                } else {
                    Some("Shown in the Dashboard, search, and in-game ServerName.")
                },
                error: name_err,
                success: None,
            },
            styled_text_input(
                cfg,
                "e.g. Atlas Survival Guild",
                &d.display_name,
                InputStateKind::Normal,
                Some(|v| Message::Wizard(WizardMessage::DisplayNameChanged(v))),
            ),
        ),
        form_field(
            cfg,
            FormFieldProps {
                label: "Server Description",
                required: false,
                helper: Some("Optional short note shown in manager metadata and server list."),
                error: None,
                success: None,
            },
            styled_text_input(
                cfg,
                "Friendly co-op world, nightly backups…",
                &d.description,
                InputStateKind::Normal,
                Some(|v| Message::Wizard(WizardMessage::DescriptionChanged(v))),
            ),
        ),
        container(
            row![
                text("Suggested folder name:")
                    .size(cfg.scaled_font(11.5))
                    .color(c.text_muted),
                text(suggested_folder)
                    .font(jetbrains_mono(iced::font::Weight::Medium))
                    .size(cfg.scaled_font(11.5))
                    .color(c.accent),
            ]
            .spacing(spacing::SM)
            .align_y(Alignment::Center),
        )
        .padding(Padding::from([8.0, 12.0]))
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(with_alpha(c.background_secondary, 0.72))),
            border: Border {
                color: with_alpha(c.border_subtle, 0.7),
                width: 1.0,
                radius: radius::SMALL.into(),
            },
            ..container::Style::default()
        }),
        column![
            text("Optional Card Artwork")
                .font(inter(iced::font::Weight::Medium))
                .size(cfg.scaled_font(12.5))
                .color(c.text_primary),
            text("Local bundled banners cropped cleanly; leave unselected for deterministic default artwork.")
                .size(cfg.scaled_font(11.0))
                .color(c.text_muted),
            artwork_row,
        ]
        .spacing(6.0),
    ]
    .spacing(config::FIELD_GAP)
    .width(Length::Fill)
    .into()
}
