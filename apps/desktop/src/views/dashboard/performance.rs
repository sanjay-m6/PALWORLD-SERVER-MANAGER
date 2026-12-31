//! Real-time host CPU and memory monitoring charts backed by bounded in-memory history.

use std::time::Instant;

use iced::widget::{button, column, container, row, text, Space};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding};
use psm_theme::appearance::with_alpha;
use psm_theme::typography::{inter, jetbrains_mono, TypographyRole};
use psm_theme::{radius, spacing, ThemeConfig};
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::components::data::area_line_chart;
use psm_ui::components::surfaces::card;
use psm_ui::responsive::Breakpoint;

use crate::dashboard::config;
use crate::dashboard::metrics::{
    format_bytes_iec, format_mib, format_uptime, ChartTimeRange, MetricFreshness,
};
use crate::dashboard::DashboardMessage;
use crate::message::Message;
use crate::state::AppState;

pub fn view(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let dash = &state.dashboard;
    let range = dash.prefs.chart_range;
    let freshness = dash.host_freshness(Instant::now());
    let bp = state.shell.breakpoint;

    // Header row: title + freshness pill + time-range selector pills (1m / 5m / 15m).
    let (fresh_color, fresh_ic) = match freshness {
        MetricFreshness::Fresh => (c.success, Icon::CircleCheck),
        MetricFreshness::Stale | MetricFreshness::Loading => (c.warning, Icon::Clock),
        MetricFreshness::Failed => (c.danger, Icon::CircleX),
        _ => (c.text_muted, Icon::Info),
    };

    let mut range_pills = row![].spacing(4.0).align_y(Alignment::Center);
    for &r in ChartTimeRange::ALL {
        let selected = r == range;
        range_pills = range_pills.push(
            button(
                text(r.label())
                    .font(jetbrains_mono(if selected {
                        iced::font::Weight::Semibold
                    } else {
                        iced::font::Weight::Normal
                    }))
                    .size(cfg.scaled_font(11.0))
                    .color(if selected {
                        c.accent_foreground
                    } else {
                        c.text_secondary
                    }),
            )
            .padding(Padding::from([3.0, 9.0]))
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
                    color: if selected {
                        c.accent
                    } else {
                        with_alpha(c.border_default, 0.4)
                    },
                    width: 1.0,
                    radius: radius::PILL.into(),
                },
                text_color: if selected {
                    c.accent_foreground
                } else {
                    c.text_secondary
                },
                ..button::Style::default()
            })
            .on_press(Message::Dashboard(DashboardMessage::SetChartRange(r))),
        );
    }

    let header = row![
        icon_sized(Icon::ChartLine, 16.0, c.accent),
        text("Host Performance")
            .font(inter(iced::font::Weight::Semibold))
            .size(cfg.scaled_font(TypographyRole::SectionTitle.spec().size))
            .color(c.text_primary),
        container(
            row![
                icon_sized(fresh_ic, 11.0, fresh_color),
                text(freshness.label())
                    .font(inter(iced::font::Weight::Medium))
                    .size(cfg.scaled_font(10.5))
                    .color(fresh_color),
            ]
            .spacing(4.0)
            .align_y(Alignment::Center),
        )
        .padding(Padding::from([2.0, 8.0]))
        .style(move |_| container::Style {
            background: Some(Background::Color(with_alpha(fresh_color, 0.14))),
            border: Border {
                color: with_alpha(fresh_color, 0.4),
                width: 1.0,
                radius: radius::PILL.into(),
            },
            ..container::Style::default()
        }),
        Space::new().width(Length::Fill),
        range_pills,
    ]
    .spacing(spacing::SM)
    .align_y(Alignment::Center);

    // CPU chart card.
    let cpu_summary = dash.history.cpu_summary(range);
    let cpu_samples = dash.history.cpu_slice(range);
    let cpu_current = dash
        .host_snapshot
        .as_ref()
        .map(|s| format!("{:.1}%", s.cpu_usage_pct))
        .unwrap_or_else(|| "—".to_string());
    let cpu_meta = match (
        dash.host_snapshot.as_ref(),
        cpu_summary.peak,
        cpu_summary.average,
    ) {
        (Some(s), Some(pk), Some(avg)) => format!(
            "{} · {} cores · Avg {avg:.1}% · Peak {pk:.1}%",
            crate::shell::routing::truncate_label(&s.cpu_name, 26),
            s.cpu_cores
        ),
        (Some(s), Some(pk), None) => format!("{} cores · Peak {pk:.1}%", s.cpu_cores),
        (Some(s), None, _) => format!("{} cores · Collecting data…", s.cpu_cores),
        _ => "Waiting for first sample…".to_string(),
    };
    let cpu_chart = chart_card(
        cfg,
        "CPU Utilization",
        Icon::Cpu,
        cpu_current,
        cpu_meta,
        cpu_samples,
        c.accent,
        freshness,
        dash.host_failed.as_deref(),
        range,
    );

    // Memory chart card.
    let mem_summary = dash.history.memory_summary(range);
    let mem_samples = dash.history.memory_slice(range);
    let mem_current = dash
        .host_snapshot
        .as_ref()
        .and_then(|s| s.memory_used_pct().map(|p| format!("{p:.1}%")))
        .unwrap_or_else(|| "—".to_string());
    let mem_meta = match (
        dash.host_snapshot.as_ref(),
        mem_summary.peak,
        mem_summary.average,
    ) {
        (Some(s), Some(pk), Some(avg)) => format!(
            "{} / {} · Avg {avg:.1}% · Peak {pk:.1}%",
            format_mib(s.used_memory_mib),
            format_mib(s.total_memory_mib)
        ),
        (Some(s), Some(pk), None) => format!(
            "{} / {} · Peak {pk:.1}%",
            format_mib(s.used_memory_mib),
            format_mib(s.total_memory_mib)
        ),
        (Some(s), None, _) => format!(
            "{} / {} · Collecting data…",
            format_mib(s.used_memory_mib),
            format_mib(s.total_memory_mib)
        ),
        _ => "Waiting for first sample…".to_string(),
    };
    let ram_chart = chart_card(
        cfg,
        "Memory Utilization",
        Icon::MemoryStick,
        mem_current,
        mem_meta,
        mem_samples,
        c.accent_secondary,
        freshness,
        dash.host_failed.as_deref(),
        range,
    );

    let charts: Element<'_, Message> = if bp == Breakpoint::Compact {
        column![cpu_chart, ram_chart]
            .spacing(config::CARD_GAP)
            .width(Length::Fill)
            .into()
    } else {
        row![
            container(cpu_chart).width(Length::FillPortion(1)),
            container(ram_chart).width(Length::FillPortion(1)),
        ]
        .spacing(config::CARD_GAP)
        .width(Length::Fill)
        .into()
    };

    // Compact host summary strip (uptime + lowest tracked server volume free space).
    let mut foot_items: Vec<Element<'_, Message>> = Vec::new();
    if let Some(ref s) = dash.host_snapshot {
        foot_items.push(meta_chip(
            cfg,
            Icon::Clock,
            format!("Host uptime: {}", format_uptime(s.host_uptime_seconds)),
        ));
        foot_items.push(meta_chip(
            cfg,
            Icon::MemoryStick,
            format!("Available RAM: {}", format_mib(s.available_memory_mib)),
        ));
    }
    if let Some((_, free_bytes)) = dash.min_disk_free() {
        foot_items.push(meta_chip(
            cfg,
            Icon::HardDrive,
            format!("Lowest install disk free: {}", format_bytes_iec(free_bytes)),
        ));
    }

    let mut sec = column![header, charts]
        .spacing(spacing::MD)
        .width(Length::Fill);
    if !foot_items.is_empty() {
        sec = sec.push(psm_ui::responsive::wrap_layout(foot_items, spacing::SM));
    }
    sec.into()
}

#[allow(clippy::too_many_arguments)]
fn chart_card<'a>(
    cfg: &ThemeConfig,
    title: &'static str,
    ic: Icon,
    current_value: String,
    meta: String,
    samples: Vec<Option<f32>>,
    color: Color,
    freshness: MetricFreshness,
    error_msg: Option<&'a str>,
    range: ChartTimeRange,
) -> Element<'a, Message> {
    let c = cfg.colors();
    let valid_count = samples.iter().filter(|v| v.is_some()).count();

    let body: Element<'a, Message> = if let Some(err) = error_msg {
        if valid_count == 0 {
            return card(
                cfg,
                column![
                    row![
                        icon_sized(ic, 15.0, color),
                        text(title)
                            .font(inter(iced::font::Weight::Semibold))
                            .size(cfg.scaled_font(13.0))
                            .color(c.text_primary)
                            .width(Length::Fill),
                        text("—")
                            .font(jetbrains_mono(iced::font::Weight::Semibold))
                            .size(cfg.scaled_font(16.0))
                            .color(c.danger),
                    ]
                    .spacing(spacing::SM)
                    .align_y(Alignment::Center),
                    container(
                        text(format!("Metrics unavailable: {err}"))
                            .size(cfg.scaled_font(12.0))
                            .color(c.text_secondary),
                    )
                    .height(Length::Fixed(config::CHART_HEIGHT))
                    .align_y(Alignment::Center),
                ]
                .spacing(spacing::SM),
            );
        }
        area_line_chart(cfg, samples, color, 0.0, 100.0, "%", config::CHART_HEIGHT)
    } else if valid_count == 0 {
        container(
            column![
                icon_sized(Icon::Clock, 20.0, c.text_muted),
                text("Collecting real-time samples…")
                    .size(cfg.scaled_font(12.0))
                    .color(c.text_secondary),
                text("No history is fabricated before the first measurement.")
                    .size(cfg.scaled_font(11.0))
                    .color(c.text_muted),
            ]
            .spacing(4.0)
            .align_x(Alignment::Center),
        )
        .width(Length::Fill)
        .height(Length::Fixed(config::CHART_HEIGHT))
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .into()
    } else {
        area_line_chart(cfg, samples, color, 0.0, 100.0, "%", config::CHART_HEIGHT)
    };

    let footer_text = if freshness == MetricFreshness::Stale {
        format!(
            "Window: {} · Showing last valid reading (stale)",
            range.label()
        )
    } else {
        format!(
            "Window: {} · {} real sample(s) · Hover chart to inspect",
            range.label(),
            valid_count
        )
    };

    card(
        cfg,
        column![
            row![
                icon_sized(ic, 15.0, color),
                column![
                    text(title)
                        .font(inter(iced::font::Weight::Semibold))
                        .size(cfg.scaled_font(13.0))
                        .color(c.text_primary),
                    text(meta)
                        .font(jetbrains_mono(iced::font::Weight::Normal))
                        .size(cfg.scaled_font(10.5))
                        .color(c.text_muted),
                ]
                .spacing(1.0)
                .width(Length::Fill),
                text(current_value)
                    .font(jetbrains_mono(iced::font::Weight::Semibold))
                    .size(cfg.scaled_font(20.0))
                    .color(color),
            ]
            .spacing(spacing::SM)
            .align_y(Alignment::Center),
            body,
            text(footer_text)
                .size(cfg.scaled_font(10.5))
                .color(c.text_muted),
        ]
        .spacing(spacing::SM),
    )
}

fn meta_chip<'a>(cfg: &ThemeConfig, ic: Icon, label: String) -> Element<'a, Message> {
    let c = cfg.colors();
    container(
        row![
            icon_sized(ic, 12.0, c.text_muted),
            text(label)
                .font(jetbrains_mono(iced::font::Weight::Normal))
                .size(cfg.scaled_font(10.5))
                .color(c.text_secondary),
        ]
        .spacing(5.0)
        .align_y(Alignment::Center),
    )
    .padding(Padding::from([4.0, 9.0]))
    .style(move |_| container::Style {
        background: Some(Background::Color(with_alpha(c.background_secondary, 0.72))),
        border: Border {
            color: with_alpha(c.border_subtle, 0.7),
            width: 1.0,
            radius: radius::PILL.into(),
        },
        ..container::Style::default()
    })
    .into()
}
