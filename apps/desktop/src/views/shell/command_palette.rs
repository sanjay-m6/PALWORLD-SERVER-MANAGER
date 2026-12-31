//! Centered elevated glass Command Palette (`600px` max width, keyboard navigable).

use iced::widget::{
    button, column, container, mouse_area, opaque, row, scrollable, text, text_input, Space,
};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding};
use psm_theme::appearance::with_alpha;
use psm_theme::component_styles::input::{text_input_style, InputStateKind};
use psm_theme::typography::{inter, jetbrains_mono, TypographyRole};
use psm_theme::{radius, spacing, MaterialVariant};
use psm_ui::assets::{icon_sized, Icon};

use crate::message::Message;
use crate::shell::{metrics, ShellMessage};
use crate::state::AppState;

pub fn view(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let cfg_copy = *cfg;
    let palette = &state.shell.palette;
    let prog = state.shell.animations.palette_progress();

    let search_bar = container(
        row![
            icon_sized(Icon::Search, 16.0, c.accent),
            text_input("Type a route, server name, or action...", &palette.query,)
                .id(palette.input_id.clone())
                .on_input(|q| Message::Shell(ShellMessage::PaletteQueryChanged(q)))
                .on_submit(Message::Shell(ShellMessage::PaletteActivateSelected))
                .padding(Padding::from([8.0, 8.0]))
                .size(cfg.scaled_font(14.0))
                .style(move |_, status| {
                    let mut s = text_input_style(&cfg_copy, InputStateKind::Normal, status);
                    s.background = Background::Color(Color::TRANSPARENT);
                    s.border = Border::default();
                    s
                })
                .width(Length::Fill),
            container(
                text("Esc")
                    .font(jetbrains_mono(iced::font::Weight::Normal))
                    .size(cfg.scaled_font(10.0))
                    .color(c.text_muted),
            )
            .padding(Padding::from([2.0, 6.0]))
            .style(move |_| container::Style {
                background: Some(Background::Color(with_alpha(c.background_secondary, 0.9))),
                border: Border {
                    color: with_alpha(c.border_default, 0.45),
                    width: 1.0,
                    radius: radius::EXTRA_SMALL.into(),
                },
                ..container::Style::default()
            }),
        ]
        .spacing(spacing::SM)
        .align_y(Alignment::Center),
    )
    .padding(Padding::from([6.0, spacing::MD]));

    let divider =
        container(Space::new().width(Length::Fill).height(Length::Fixed(1.0))).style(move |_| {
            container::Style {
                background: Some(Background::Color(with_alpha(c.border_subtle, 0.8))),
                ..container::Style::default()
            }
        });

    let results_body: Element<'_, Message> = if palette.results.is_empty() {
        container(
            column![
                icon_sized(Icon::Search, 24.0, c.text_muted),
                text("No matching results")
                    .font(inter(iced::font::Weight::Semibold))
                    .size(cfg.scaled_font(TypographyRole::CardTitle.spec().size))
                    .color(c.text_primary),
                text("Try searching for \"Dashboard\", \"Servers\", \"Settings\", or \"Help\".")
                    .size(cfg.scaled_font(TypographyRole::Caption.spec().size))
                    .color(c.text_muted),
            ]
            .spacing(spacing::XS)
            .align_x(Alignment::Center),
        )
        .width(Length::Fill)
        .padding(Padding::from([spacing::XXL, spacing::LG]))
        .align_x(Alignment::Center)
        .into()
    } else {
        let mut list = column![].spacing(2.0).padding(Padding::from(spacing::XS));
        for (idx, item) in palette.results.iter().enumerate() {
            let selected = idx == palette.selected_index;
            let mut row_content = row![
                icon_sized(
                    item.icon,
                    16.0,
                    if selected { c.accent } else { c.text_secondary },
                ),
                column![text(&item.label)
                    .font(inter(if selected {
                        iced::font::Weight::Medium
                    } else {
                        iced::font::Weight::Normal
                    }))
                    .size(cfg.scaled_font(13.0))
                    .color(if selected {
                        c.text_primary
                    } else {
                        c.text_secondary
                    }),]
                .spacing(1.0)
                .width(Length::Fill),
                container(
                    text(item.category.label())
                        .size(cfg.scaled_font(10.0))
                        .color(c.text_muted),
                )
                .padding(Padding::from([2.0, 6.0]))
                .style(move |_| container::Style {
                    background: Some(Background::Color(with_alpha(c.background_secondary, 0.7))),
                    border: Border {
                        radius: radius::PILL.into(),
                        ..Border::default()
                    },
                    ..container::Style::default()
                }),
            ]
            .spacing(spacing::SM)
            .align_y(Alignment::Center);

            if let Some(desc) = &item.description {
                row_content = row![
                    icon_sized(
                        item.icon,
                        16.0,
                        if selected { c.accent } else { c.text_secondary },
                    ),
                    column![
                        text(&item.label)
                            .font(inter(if selected {
                                iced::font::Weight::Medium
                            } else {
                                iced::font::Weight::Normal
                            }))
                            .size(cfg.scaled_font(13.0))
                            .color(if selected {
                                c.text_primary
                            } else {
                                c.text_secondary
                            }),
                        text(desc).size(cfg.scaled_font(11.0)).color(c.text_muted),
                    ]
                    .spacing(1.0)
                    .width(Length::Fill),
                    container(
                        text(item.category.label())
                            .size(cfg.scaled_font(10.0))
                            .color(c.text_muted),
                    )
                    .padding(Padding::from([2.0, 6.0]))
                    .style(move |_| container::Style {
                        background: Some(Background::Color(with_alpha(
                            c.background_secondary,
                            0.7
                        ))),
                        border: Border {
                            radius: radius::PILL.into(),
                            ..Border::default()
                        },
                        ..container::Style::default()
                    }),
                ]
                .spacing(spacing::SM)
                .align_y(Alignment::Center);
            }

            if let Some(sc) = item.shortcut {
                row_content = row_content.push(
                    text(sc)
                        .font(jetbrains_mono(iced::font::Weight::Normal))
                        .size(cfg.scaled_font(10.0))
                        .color(c.text_muted),
                );
            }

            list = list.push(
                button(row_content)
                    .width(Length::Fill)
                    .padding(Padding::from([8.0, 10.0]))
                    .style(move |_, status| button::Style {
                        background: Some(Background::Color(if selected {
                            with_alpha(c.accent, if c.is_dark() { 0.18 } else { 0.20 })
                        } else {
                            match status {
                                button::Status::Hovered => with_alpha(c.surface_interactive, 0.85),
                                _ => Color::TRANSPARENT,
                            }
                        })),
                        border: Border {
                            color: if selected {
                                with_alpha(c.accent, 0.42)
                            } else {
                                Color::TRANSPARENT
                            },
                            width: 1.0,
                            radius: radius::MEDIUM.into(),
                        },
                        text_color: c.text_primary,
                        ..button::Style::default()
                    })
                    .on_press(Message::Shell(ShellMessage::PaletteActivateIndex(idx))),
            );
        }
        scrollable(list).height(Length::Shrink).into()
    };

    let footer = container(
        row![
            text("↑↓ Navigate   Enter Open   Home/End Jump   Esc Dismiss")
                .font(jetbrains_mono(iced::font::Weight::Normal))
                .size(cfg.scaled_font(10.0))
                .color(c.text_muted),
        ]
        .align_y(Alignment::Center),
    )
    .padding(Padding::from([6.0, spacing::MD]))
    .width(Length::Fill);

    let panel_max_w =
        (state.shell.window_size.width - 32.0).clamp(320.0, metrics::COMMAND_PALETTE_MAX_WIDTH);

    let panel = container(column![
        search_bar,
        divider,
        results_body,
        divider_line(c.border_subtle),
        footer,
    ])
    .max_height(460.0)
    .width(Length::Fixed(panel_max_w))
    .style(move |_| {
        let mut s = psm_theme::component_styles::surface::material_style(
            &cfg_copy,
            MaterialVariant::ModalGlass,
        );
        // Solid fill eliminates linear-sRGB text ghosting behind keyboard-driven results.
        s.background = Some(Background::Color(Color {
            a: 1.0,
            ..c.surface_elevated
        }));
        s.border = Border {
            color: with_alpha(c.border_default, if c.is_dark() { 0.65 } else { 0.9 }),
            width: 1.0,
            radius: radius::DIALOG.into(),
        };
        s
    });

    let top_offset = (state.shell.window_size.height * 0.14 - (1.0 - prog) * 14.0).max(52.0);
    let scrim = Color {
        a: c.overlay_scrim.a * prog.max(0.25),
        ..c.overlay_scrim
    };

    let backdrop = mouse_area(
        container(
            column![
                Space::new().height(Length::Fixed(top_offset)),
                opaque(panel),
                Space::new().height(Length::Fill),
            ]
            .align_x(Alignment::Center)
            .width(Length::Fill)
            .height(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(scrim)),
            ..container::Style::default()
        }),
    )
    .on_press(Message::Shell(ShellMessage::CloseOverlays));

    backdrop.into()
}

fn divider_line<'a>(border_subtle: Color) -> Element<'a, Message> {
    container(Space::new().width(Length::Fill).height(Length::Fixed(1.0)))
        .style(move |_| container::Style {
            background: Some(Background::Color(with_alpha(border_subtle, 0.7))),
            ..container::Style::default()
        })
        .into()
}
