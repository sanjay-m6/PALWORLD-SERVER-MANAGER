//! Dashboard-local server search, status/locality/favorite filters, sort picker, and Grid/List toggle.

use iced::widget::{button, column, container, row, text, tooltip, Space};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding};
use psm_theme::appearance::with_alpha;
use psm_theme::component_styles::button::ButtonVariant;
use psm_theme::typography::inter;
use psm_theme::{radius, spacing, MaterialVariant, ThemeConfig};
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::components::buttons::{ui_button, ButtonProps, ButtonSize};
use psm_ui::components::inputs::search_input;
use psm_ui::responsive::wrap_layout;

use crate::dashboard::filters::{DashboardLayout, ServerFilter, ServerSort};
use crate::dashboard::DashboardMessage;
use crate::message::Message;
use crate::state::AppState;

pub fn view(state: &AppState, visible_count: usize, total_count: usize) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let dash = &state.dashboard;

    let search = container(search_input(
        cfg,
        "Filter servers by name, ID, host, or branch…",
        &dash.search_query,
        |q| Message::Dashboard(DashboardMessage::SearchChanged(q)),
        Some(Message::Dashboard(DashboardMessage::ClearSearch)),
    ))
    .width(Length::FillPortion(3))
    .max_width(420.0);

    let layout_toggle = container(
        row![
            seg_icon(
                cfg,
                Icon::Dashboard,
                "Grid view",
                dash.layout() == DashboardLayout::Grid,
                Message::Dashboard(DashboardMessage::SetLayout(DashboardLayout::Grid)),
            ),
            seg_icon(
                cfg,
                Icon::Menu,
                "List view",
                dash.layout() == DashboardLayout::List,
                Message::Dashboard(DashboardMessage::SetLayout(DashboardLayout::List)),
            ),
        ]
        .spacing(2.0),
    )
    .padding(2.0)
    .style(move |_| container::Style {
        background: Some(Background::Color(with_alpha(c.background_secondary, 0.85))),
        border: Border {
            color: with_alpha(c.border_default, 0.45),
            width: 1.0,
            radius: radius::MEDIUM.into(),
        },
        ..container::Style::default()
    });

    let count_label = text(if visible_count == total_count {
        format!("{total_count} shown")
    } else {
        format!("{visible_count} of {total_count}")
    })
    .size(cfg.scaled_font(11.5))
    .color(c.text_muted);

    let top_row = row![
        search,
        Space::new().width(Length::Fill),
        count_label,
        if dash.filter != ServerFilter::All || !dash.search_query.is_empty() {
            ui_button(
                cfg,
                ButtonProps::new("Reset")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Compact)
                    .on_press(Message::Dashboard(DashboardMessage::ResetFilters)),
            )
        } else {
            Space::new().width(0.0).into()
        },
        layout_toggle,
    ]
    .spacing(spacing::SM)
    .align_y(Alignment::Center)
    .width(Length::Fill);

    let filter_chips: Vec<Element<'_, Message>> = ServerFilter::ALL
        .iter()
        .map(|&f| {
            let selected = dash.filter == f;
            button(
                text(f.label())
                    .font(inter(if selected {
                        iced::font::Weight::Medium
                    } else {
                        iced::font::Weight::Normal
                    }))
                    .size(cfg.scaled_font(11.5))
                    .color(if selected { c.accent } else { c.text_secondary }),
            )
            .padding(Padding::from([4.0, 10.0]))
            .style(move |_, status| button::Style {
                background: Some(Background::Color(if selected {
                    with_alpha(c.accent, 0.16)
                } else {
                    match status {
                        button::Status::Hovered => with_alpha(c.surface_interactive, 0.8),
                        _ => Color::TRANSPARENT,
                    }
                })),
                border: Border {
                    color: if selected {
                        with_alpha(c.accent, 0.45)
                    } else {
                        with_alpha(c.border_default, 0.35)
                    },
                    width: 1.0,
                    radius: radius::PILL.into(),
                },
                text_color: if selected { c.accent } else { c.text_secondary },
                ..button::Style::default()
            })
            .on_press(Message::Dashboard(DashboardMessage::SetFilter(f)))
            .into()
        })
        .collect();

    let mut sort_row = row![text("Sort:")
        .size(cfg.scaled_font(11.0))
        .color(c.text_muted)]
    .spacing(4.0)
    .align_y(Alignment::Center);

    for &s in &[
        ServerSort::Name,
        ServerSort::Status,
        ServerSort::Players,
        ServerSort::Cpu,
        ServerSort::Memory,
    ] {
        let active = dash.sort == s;
        let label = if active && dash.sort_desc {
            format!("{} ↓", s.label())
        } else {
            s.label().to_string()
        };
        sort_row = sort_row.push(
            button(text(label).size(cfg.scaled_font(11.0)).color(if active {
                c.accent
            } else {
                c.text_muted
            }))
            .padding(Padding::from([2.0, 6.0]))
            .style(move |_, status| button::Style {
                background: Some(Background::Color(match status {
                    button::Status::Hovered => with_alpha(c.surface_interactive, 0.65),
                    _ => Color::TRANSPARENT,
                })),
                border: Border {
                    radius: radius::SMALL.into(),
                    ..Border::default()
                },
                text_color: if active { c.accent } else { c.text_muted },
                ..button::Style::default()
            })
            .on_press(Message::Dashboard(DashboardMessage::SetSort(s))),
        );
    }

    column![
        top_row,
        row![
            wrap_layout(filter_chips, 6.0),
            Space::new().width(Length::Fill),
            sort_row,
        ]
        .spacing(spacing::MD)
        .align_y(Alignment::Center)
        .width(Length::Fill),
    ]
    .spacing(spacing::SM)
    .width(Length::Fill)
    .into()
}

fn seg_icon<'a>(
    cfg: &ThemeConfig,
    ic: Icon,
    tip: &'static str,
    selected: bool,
    msg: Message,
) -> Element<'a, Message> {
    let c = cfg.colors();
    let cfg_tip = *cfg;
    let btn = button(
        container(icon_sized(
            ic,
            14.0,
            if selected {
                c.accent_foreground
            } else {
                c.text_secondary
            },
        ))
        .width(Length::Fixed(28.0))
        .height(Length::Fixed(26.0))
        .align_x(Alignment::Center)
        .align_y(Alignment::Center),
    )
    .padding(0)
    .style(move |_, status| button::Style {
        background: Some(Background::Color(if selected {
            c.accent
        } else {
            match status {
                button::Status::Hovered => c.surface_interactive,
                _ => Color::TRANSPARENT,
            }
        })),
        border: Border {
            radius: radius::SMALL.into(),
            ..Border::default()
        },
        text_color: if selected {
            c.accent_foreground
        } else {
            c.text_secondary
        },
        ..button::Style::default()
    })
    .on_press(msg);

    tooltip(
        btn,
        container(text(tip).size(cfg.scaled_font(11.0)).color(c.text_primary))
            .padding(Padding::from([4.0, 8.0]))
            .style(move |_| {
                psm_theme::component_styles::surface::material_style(
                    &cfg_tip,
                    MaterialVariant::TooltipSurface,
                )
            }),
        tooltip::Position::Top,
    )
    .into()
}
