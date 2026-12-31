//! Left vertical step navigator (`220px`) and compact responsive step header.

use iced::widget::{button, column, container, row, text, Space};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding};
use psm_theme::appearance::with_alpha;
use psm_theme::typography::{inter, jetbrains_mono};
use psm_theme::{radius, spacing, MaterialVariant};
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::components::data::progress_bar;

use crate::message::Message;
use crate::server_wizard::{config, WizardMessage};
use crate::state::AppState;

pub fn sidebar_view(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let cfg_copy = *cfg;
    let steps = state.wizard.draft.mode.steps();
    let (active_idx, total) = state.wizard.step_index_in_mode();

    let mut col = column![
        text(state.wizard.draft.mode.label())
            .font(inter(iced::font::Weight::Semibold))
            .size(cfg.scaled_font(12.5))
            .color(c.text_primary),
        progress_bar(
            cfg,
            "Progress",
            if total > 1 {
                active_idx as f32 / (total - 1) as f32
            } else {
                0.0
            },
            c.accent,
        ),
        Space::new().height(4.0),
    ]
    .spacing(6.0);

    for (i, &step) in steps.iter().enumerate() {
        let is_active = i == active_idx;
        let is_done = i < active_idx;
        let badge_bg = if is_active {
            c.accent
        } else if is_done {
            with_alpha(c.success, 0.2)
        } else {
            with_alpha(c.background_secondary, 0.8)
        };
        let badge_border = if is_active {
            c.accent
        } else if is_done {
            with_alpha(c.success, 0.55)
        } else {
            with_alpha(c.border_default, 0.45)
        };

        let badge: Element<'_, Message> = container(if is_done {
            Element::from(icon_sized(Icon::Check, 14.0, c.success))
        } else {
            text((i + 1).to_string())
                .font(jetbrains_mono(iced::font::Weight::Semibold))
                .size(cfg.scaled_font(12.0))
                .color(if is_active {
                    c.accent_foreground
                } else {
                    c.text_secondary
                })
                .into()
        })
        .width(Length::Fixed(config::STEP_INDICATOR_SIZE))
        .height(Length::Fixed(config::STEP_INDICATOR_SIZE))
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .style(move |_| container::Style {
            background: Some(Background::Color(badge_bg)),
            border: Border {
                color: badge_border,
                width: 1.0,
                radius: radius::PILL.into(),
            },
            ..container::Style::default()
        })
        .into();

        let item = button(
            row![
                badge,
                column![
                    text(step.label())
                        .font(inter(if is_active {
                            iced::font::Weight::Semibold
                        } else {
                            iced::font::Weight::Medium
                        }))
                        .size(cfg.scaled_font(12.0))
                        .color(if is_active {
                            c.text_primary
                        } else if is_done {
                            c.text_secondary
                        } else {
                            c.text_muted
                        }),
                    text(step.subtitle())
                        .size(cfg.scaled_font(10.0))
                        .color(c.text_muted),
                ]
                .spacing(1.0),
            ]
            .spacing(10.0)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding(Padding::from([7.0, 8.0]))
        .style(move |_, status| button::Style {
            background: Some(Background::Color(if is_active {
                with_alpha(c.accent, 0.14)
            } else {
                match status {
                    button::Status::Hovered if is_done => with_alpha(c.surface_interactive, 0.65),
                    _ => Color::TRANSPARENT,
                }
            })),
            border: Border {
                color: if is_active {
                    with_alpha(c.accent, 0.35)
                } else {
                    Color::TRANSPARENT
                },
                width: 1.0,
                radius: radius::MEDIUM.into(),
            },
            text_color: c.text_primary,
            ..button::Style::default()
        });

        // Completed steps remain editable; future unvalidated steps cannot be skipped ahead.
        let el = if is_done {
            item.on_press(Message::Wizard(WizardMessage::JumpToStep(step)))
        } else {
            item
        };
        col = col.push(el);
    }

    container(col)
        .width(Length::Fill)
        .padding(Padding::from(spacing::MD))
        .style(move |_| {
            psm_theme::component_styles::surface::material_style(
                &cfg_copy,
                MaterialVariant::SidebarGlass,
            )
        })
        .into()
}

pub fn compact_header(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let cfg_copy = *cfg;
    let (idx, total) = state.wizard.step_index_in_mode();
    let frac = if total > 1 {
        idx as f32 / (total - 1) as f32
    } else {
        0.0
    };

    container(
        column![
            row![
                text(format!("Step {} of {total}", (idx + 1).min(total)))
                    .font(jetbrains_mono(iced::font::Weight::Semibold))
                    .size(cfg.scaled_font(11.5))
                    .color(c.accent),
                text(state.wizard.step.label())
                    .font(inter(iced::font::Weight::Semibold))
                    .size(cfg.scaled_font(13.0))
                    .color(c.text_primary)
                    .width(Length::Fill),
            ]
            .spacing(spacing::SM)
            .align_y(Alignment::Center),
            progress_bar(cfg, "Setup progress", frac, c.accent),
        ]
        .spacing(6.0),
    )
    .width(Length::Fill)
    .padding(Padding::from(spacing::MD))
    .style(move |_| {
        psm_theme::component_styles::surface::material_style(
            &cfg_copy,
            MaterialVariant::ContentSurface,
        )
    })
    .into()
}
