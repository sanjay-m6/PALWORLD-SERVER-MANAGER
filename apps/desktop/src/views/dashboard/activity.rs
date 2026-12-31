//! Compact recent operational activity timeline fed strictly by real `EventBus` events.

use iced::widget::{button, column, container, row, text, Space};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding};
use psm_theme::appearance::with_alpha;
use psm_theme::component_styles::notification::FeedbackTone;
use psm_theme::typography::{inter, jetbrains_mono, TypographyRole};
use psm_theme::{radius, spacing};
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::components::surfaces::card;

use crate::dashboard::activity::ActivityEntry;
use crate::dashboard::DashboardMessage;
use crate::message::Message;
use crate::navigation::Route;
use crate::state::AppState;

pub fn view(state: &AppState, compact: bool) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let entries: Vec<&ActivityEntry> = state.dashboard.activity.entries().collect();

    let header = row![
        icon_sized(Icon::Activity, 16.0, c.accent),
        text("Recent Activity")
            .font(inter(iced::font::Weight::Semibold))
            .size(cfg.scaled_font(TypographyRole::SectionTitle.spec().size))
            .color(c.text_primary),
        Space::new().width(Length::Fill),
        text(format!("{} event(s)", entries.len()))
            .font(jetbrains_mono(iced::font::Weight::Normal))
            .size(cfg.scaled_font(11.0))
            .color(c.text_muted),
    ]
    .spacing(spacing::SM)
    .align_y(Alignment::Center);

    if entries.is_empty() {
        return card(
            cfg,
            column![
                header,
                container(
                    row![
                        icon_sized(Icon::Clock, 16.0, c.text_muted),
                        text("No operational events recorded yet in this session.")
                            .size(cfg.scaled_font(12.0))
                            .color(c.text_secondary),
                    ]
                    .spacing(spacing::SM)
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding(Padding::from([10.0, 4.0])),
            ]
            .spacing(spacing::SM),
        );
    }

    let mut list = column![].spacing(4.0).width(Length::Fill);
    for entry in entries {
        let tone_color = match entry.tone {
            FeedbackTone::Success => c.success,
            FeedbackTone::Warning => c.warning,
            FeedbackTone::Danger => c.danger,
            FeedbackTone::Info => c.information,
            FeedbackTone::Neutral => c.text_secondary,
        };
        let ic = entry.icon;
        let mut r = row![
            container(icon_sized(ic, 13.0, tone_color))
                .width(Length::Fixed(24.0))
                .height(Length::Fixed(24.0))
                .align_x(Alignment::Center)
                .align_y(Alignment::Center)
                .style(move |_| container::Style {
                    background: Some(Background::Color(with_alpha(tone_color, 0.14))),
                    border: Border {
                        color: with_alpha(tone_color, 0.35),
                        width: 1.0,
                        radius: radius::PILL.into(),
                    },
                    ..container::Style::default()
                }),
            column![
                text(&entry.summary)
                    .font(inter(iced::font::Weight::Medium))
                    .size(cfg.scaled_font(12.0))
                    .color(c.text_primary),
                if let Some(ref srv_name) = entry.server_name {
                    text(srv_name)
                        .size(cfg.scaled_font(10.5))
                        .color(c.text_muted)
                } else {
                    text("Application")
                        .size(cfg.scaled_font(10.5))
                        .color(c.text_muted)
                },
            ]
            .spacing(1.0)
            .width(Length::Fill),
        ]
        .spacing(spacing::SM)
        .align_y(Alignment::Center);

        if !compact {
            r = r.push(
                text(entry.timestamp.format("%H:%M:%S").to_string())
                    .font(jetbrains_mono(iced::font::Weight::Normal))
                    .size(cfg.scaled_font(11.0))
                    .color(c.text_muted),
            );
        }

        if let Some(route) = entry.route {
            if !matches!(route, Route::ActivityLogs) {
                r = r.push(
                    button(text("Open").size(cfg.scaled_font(11.0)).color(c.accent))
                        .padding(Padding::from([3.0, 8.0]))
                        .style(move |_, status| button::Style {
                            background: Some(Background::Color(match status {
                                button::Status::Hovered => with_alpha(c.accent, 0.14),
                                _ => Color::TRANSPARENT,
                            })),
                            border: Border {
                                color: with_alpha(c.accent, 0.35),
                                width: 1.0,
                                radius: radius::SMALL.into(),
                            },
                            text_color: c.accent,
                            ..button::Style::default()
                        })
                        .on_press(Message::Dashboard(DashboardMessage::OpenNoticeRoute(route))),
                );
            }
        }

        list = list.push(
            container(r)
                .width(Length::Fill)
                .padding(Padding::from([6.0, 8.0]))
                .style(move |_| container::Style {
                    background: Some(Background::Color(with_alpha(c.background_secondary, 0.55))),
                    border: Border {
                        color: with_alpha(c.border_subtle, 0.45),
                        width: 1.0,
                        radius: radius::SMALL.into(),
                    },
                    ..container::Style::default()
                }),
        );
    }

    card(cfg, column![header, list].spacing(spacing::SM))
}
