//! Read-only bounded live SteamCMD console (`JetBrains Mono 13px`, min `220px`, expandable).

use iced::widget::{button, column, container, row, scrollable, text, text_input, Space};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding};
use psm_services::installation_engine::LogSeverity;
use psm_theme::appearance::with_alpha;
use psm_theme::component_styles::button::ButtonVariant;
use psm_theme::typography::{inter, jetbrains_mono};
use psm_theme::{radius, spacing, MaterialVariant};
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::components::buttons::{icon_button, ui_button, ButtonProps, ButtonSize};

use crate::installations::config;
use crate::installations::{ConsoleSeverityFilter, InstallationsMessage};
use crate::message::Message;
use crate::state::AppState;

pub fn view(state: &AppState, server_id: i64) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let cfg_copy = *cfg;
    let inst = &state.installations;

    let buf_opt = inst.consoles.get(&server_id);
    let total_lines = buf_opt.map(|b| b.len()).unwrap_or(0);
    let dropped = buf_opt.map(|b| b.dropped_count()).unwrap_or(0);

    let header = row![
        icon_sized(Icon::Terminal, 15.0, c.accent),
        text(format!(
            "Live SteamCMD Console (read-only · {total_lines} lines{})",
            if dropped > 0 {
                format!(", {dropped} evicted")
            } else {
                String::new()
            }
        ))
        .font(inter(iced::font::Weight::Semibold))
        .size(cfg.scaled_font(12.5))
        .color(c.text_primary)
        .width(Length::Fill),
        ui_button(
            cfg,
            ButtonProps::new(if inst.console_auto_scroll {
                "Auto-scroll: On"
            } else {
                "Auto-scroll: Paused"
            })
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Compact)
            .on_press(Message::Installations(
                InstallationsMessage::ToggleConsoleAutoScroll,
            )),
        ),
        icon_button(
            cfg,
            Icon::Copy,
            ButtonSize::Compact,
            "Copy visible sanitized logs",
            Some(Message::Installations(InstallationsMessage::CopyConsole)),
        ),
        ui_button(
            cfg,
            ButtonProps::new("Export")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Compact)
                .tooltip("Copy sanitized diagnostics report to clipboard")
                .on_press(Message::Installations(
                    InstallationsMessage::ExportDiagnostics,
                )),
        ),
        ui_button(
            cfg,
            ButtonProps::new("Clear View")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Compact)
                .tooltip("Clears only the visible UI buffer — history stays untouched")
                .on_press(Message::Installations(InstallationsMessage::ClearConsoleUi)),
        ),
        ui_button(
            cfg,
            ButtonProps::new(if inst.console_tall {
                "Compact Height"
            } else {
                "Expand Height"
            })
            .variant(ButtonVariant::Secondary)
            .size(ButtonSize::Compact)
            .on_press(Message::Installations(
                InstallationsMessage::ToggleConsoleTall,
            )),
        ),
        icon_button(
            cfg,
            if inst.console_expanded {
                Icon::ChevronDown
            } else {
                Icon::ChevronRight
            },
            ButtonSize::Compact,
            "Toggle console",
            Some(Message::Installations(
                InstallationsMessage::ToggleConsoleExpanded,
            )),
        ),
    ]
    .spacing(spacing::XS)
    .align_y(Alignment::Center);

    if !inst.console_expanded {
        return container(header)
            .width(Length::Fill)
            .padding(Padding::from([10.0, 16.0]))
            .style(move |_| {
                psm_theme::component_styles::surface::material_style(
                    &cfg_copy,
                    MaterialVariant::ContentSurface,
                )
            })
            .into();
    }

    let mut filters = row![text_input("Filter output…", &inst.console_search)
        .on_input(|v| Message::Installations(InstallationsMessage::ConsoleSearchChanged(v)))
        .size(cfg.scaled_font(11.5))
        .width(Length::Fixed(220.0))]
    .spacing(spacing::XS)
    .align_y(Alignment::Center);

    for &f in ConsoleSeverityFilter::ALL {
        let sel = inst.console_filter == f;
        filters = filters.push(
            button(text(f.label()).size(cfg.scaled_font(10.5)).color(if sel {
                c.accent
            } else {
                c.text_muted
            }))
            .padding(Padding::from([3.0, 8.0]))
            .style(move |_, _| button::Style {
                background: Some(Background::Color(if sel {
                    with_alpha(c.accent, 0.14)
                } else {
                    Color::TRANSPARENT
                })),
                border: Border {
                    color: if sel {
                        with_alpha(c.accent, 0.45)
                    } else {
                        with_alpha(c.border_subtle, 0.5)
                    },
                    width: 1.0,
                    radius: radius::PILL.into(),
                },
                text_color: c.text_primary,
                ..button::Style::default()
            })
            .on_press(Message::Installations(
                InstallationsMessage::ConsoleFilterChanged(f),
            )),
        );
    }

    if inst.console_unread_count > 0 && !inst.console_auto_scroll {
        filters = filters
            .push(Space::new().width(Length::Fill))
            .push(
                text(format!("{} new", inst.console_unread_count))
                    .font(jetbrains_mono(iced::font::Weight::Medium))
                    .size(cfg.scaled_font(10.5))
                    .color(c.accent),
            )
            .push(ui_button(
                cfg,
                ButtonProps::new("Return to latest")
                    .variant(ButtonVariant::Primary)
                    .size(ButtonSize::Compact)
                    .on_press(Message::Installations(
                        InstallationsMessage::ReturnToLatestConsole,
                    )),
            ));
    }

    let query = inst.console_search.trim().to_ascii_lowercase();
    let sev_req = inst.console_filter.to_log_severity();
    let mut log_col = column![].spacing(2.0).width(Length::Fill);

    if let Some(buf) = buf_opt {
        let mut shown = 0usize;
        for line in buf.lines() {
            if let Some(req) = sev_req {
                if line.severity != req {
                    continue;
                }
            }
            if !query.is_empty() && !line.text.to_ascii_lowercase().contains(&query) {
                continue;
            }
            shown += 1;
            let color = match line.severity {
                LogSeverity::Error => c.danger,
                LogSeverity::Warning => c.warning,
                LogSeverity::Stderr => c.information,
                LogSeverity::Info => c.text_secondary,
            };
            log_col = log_col.push(
                row![
                    text(&line.timestamp)
                        .font(jetbrains_mono(iced::font::Weight::Normal))
                        .size(cfg.scaled_font(11.0))
                        .color(c.text_muted),
                    text(format!("[{}]", line.severity.label()))
                        .font(jetbrains_mono(iced::font::Weight::Medium))
                        .size(cfg.scaled_font(11.0))
                        .color(color),
                    text(&line.text)
                        .font(jetbrains_mono(iced::font::Weight::Normal))
                        .size(cfg.scaled_font(config::CONSOLE_FONT_SIZE))
                        .color(if line.severity == LogSeverity::Info {
                            c.text_primary
                        } else {
                            color
                        })
                        .width(Length::Fill),
                ]
                .spacing(8.0)
                .width(Length::Fill),
            );
        }
        if shown == 0 {
            log_col = log_col.push(
                text("No output lines match the current filter.")
                    .font(jetbrains_mono(iced::font::Weight::Normal))
                    .size(cfg.scaled_font(12.0))
                    .color(c.text_muted),
            );
        }
    } else {
        log_col = log_col.push(
            text("No SteamCMD output captured for this server yet.")
                .font(jetbrains_mono(iced::font::Weight::Normal))
                .size(cfg.scaled_font(12.0))
                .color(c.text_muted),
        );
    }

    let console_h = if inst.console_tall {
        config::CONSOLE_TALL_H
    } else {
        config::CONSOLE_MIN_H
    };

    let viewport = container(
        scrollable(log_col)
            .width(Length::Fill)
            .height(Length::Fixed(console_h)),
    )
    .width(Length::Fill)
    .padding(Padding::from(10.0))
    .style(move |_| container::Style {
        background: Some(Background::Color(Color {
            a: 0.92,
            ..c.background
        })),
        border: Border {
            color: with_alpha(c.border_subtle, 0.75),
            width: 1.0,
            radius: radius::MEDIUM.into(),
        },
        ..container::Style::default()
    });

    container(column![header, filters, viewport].spacing(spacing::SM))
        .width(Length::Fill)
        .padding(Padding::from(16.0))
        .style(move |_| {
            psm_theme::component_styles::surface::material_style(
                &cfg_copy,
                MaterialVariant::ContentSurface,
            )
        })
        .into()
}
