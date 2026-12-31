//! Active background operations summary (determinate only when verified progress exists).

use iced::widget::{column, container, row, text, Space};
use iced::{Alignment, Background, Border, Element, Length, Padding};
use psm_theme::appearance::with_alpha;
use psm_theme::typography::{inter, jetbrains_mono, TypographyRole};
use psm_theme::{radius, spacing, ThemeConfig};
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::components::surfaces::card;

use crate::dashboard::metrics::format_uptime;
use crate::dashboard::state::ActiveOperationSummary;
use crate::message::Message;

pub fn view<'a>(cfg: &ThemeConfig, ops: Vec<ActiveOperationSummary>) -> Element<'a, Message> {
    let c = cfg.colors();

    let header = row![
        icon_sized(Icon::LoaderCircle, 16.0, c.information),
        text("Active Operations")
            .font(inter(iced::font::Weight::Semibold))
            .size(cfg.scaled_font(TypographyRole::SectionTitle.spec().size))
            .color(c.text_primary),
        Space::new().width(Length::Fill),
        text(format!("{} running", ops.len()))
            .font(jetbrains_mono(iced::font::Weight::Normal))
            .size(cfg.scaled_font(11.0))
            .color(c.information),
    ]
    .spacing(spacing::SM)
    .align_y(Alignment::Center);

    let mut list = column![].spacing(spacing::SM).width(Length::Fill);
    for op in ops {
        let elapsed = if op.elapsed_seconds > 0 {
            format!(" · {}", format_uptime(op.elapsed_seconds))
        } else {
            String::new()
        };
        let meta = format!("{} · {}{elapsed}", op.op_type, op.stage);
        let prog_el: Element<'a, Message> = if let Some(frac) = op.progress_fraction {
            progress_bar_owned(cfg, op.stage, frac, c.information)
        } else {
            indeterminate_progress_owned(cfg, op.stage, 0.35)
        };

        let mut head = row![
            icon_sized(Icon::Layers, 14.0, c.information),
            column![
                text(op.server_name)
                    .font(inter(iced::font::Weight::Semibold))
                    .size(cfg.scaled_font(12.5))
                    .color(c.text_primary),
                text(meta)
                    .font(jetbrains_mono(iced::font::Weight::Normal))
                    .size(cfg.scaled_font(10.5))
                    .color(c.text_muted),
            ]
            .spacing(1.0)
            .width(Length::Fill),
        ]
        .spacing(spacing::SM)
        .align_y(Alignment::Center);

        if op.cancellable {
            head = head.push(
                container(
                    text("Cancel via Installations")
                        .size(cfg.scaled_font(10.5))
                        .color(c.text_muted),
                )
                .padding(Padding::from([2.0, 6.0])),
            );
        }

        list = list.push(
            container(column![head, prog_el].spacing(8.0))
                .width(Length::Fill)
                .padding(Padding::from([10.0, 12.0]))
                .style(move |_| container::Style {
                    background: Some(Background::Color(with_alpha(c.background_secondary, 0.72))),
                    border: Border {
                        color: with_alpha(c.information, 0.32),
                        width: 1.0,
                        radius: radius::MEDIUM.into(),
                    },
                    ..container::Style::default()
                }),
        );
    }

    card(cfg, column![header, list].spacing(spacing::MD))
}

fn progress_bar_owned<'a>(
    cfg: &ThemeConfig,
    label: String,
    fraction: f32,
    tone: iced::Color,
) -> Element<'a, Message> {
    let c = cfg.colors();
    let clamped = fraction.clamp(0.0, 1.0);
    let pct = (clamped * 100.0).round() as u32;
    let fill_portion = (clamped * 1000.0).round() as u16;
    let rest_portion = 1000u16.saturating_sub(fill_portion);

    let bar = container(
        row![
            container(Space::new())
                .width(Length::FillPortion(fill_portion.max(1)))
                .height(Length::Fixed(8.0))
                .style(move |_| container::Style {
                    background: Some(Background::Color(if fill_portion == 0 {
                        iced::Color::TRANSPARENT
                    } else {
                        tone
                    })),
                    border: Border {
                        radius: radius::PILL.into(),
                        ..Border::default()
                    },
                    ..container::Style::default()
                }),
            Space::new().width(Length::FillPortion(rest_portion.max(1))),
        ]
        .width(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fixed(8.0))
    .style(move |_| container::Style {
        background: Some(Background::Color(with_alpha(c.border_default, 0.35))),
        border: Border {
            radius: radius::PILL.into(),
            ..Border::default()
        },
        ..container::Style::default()
    });

    column![
        row![
            text(label)
                .size(cfg.scaled_font(TypographyRole::Caption.spec().size))
                .color(c.text_secondary)
                .width(Length::Fill),
            text(format!("{pct}%"))
                .font(jetbrains_mono(iced::font::Weight::Medium))
                .size(cfg.scaled_font(12.0))
                .color(c.text_primary),
        ],
        bar,
    ]
    .spacing(6.0)
    .into()
}

fn indeterminate_progress_owned<'a>(
    cfg: &ThemeConfig,
    label: String,
    phase: f32,
) -> Element<'a, Message> {
    let c = cfg.colors();
    let pos = phase.rem_euclid(1.0);
    let left = ((pos * 700.0).round() as u16).max(1);
    let bar = 250u16;
    let right = 1000u16.saturating_sub(left + bar).max(1);

    column![
        row![
            icon_sized(Icon::LoaderCircle, 14.0, c.accent),
            text(label)
                .size(cfg.scaled_font(TypographyRole::Caption.spec().size))
                .color(c.text_secondary),
        ]
        .spacing(6.0)
        .align_y(Alignment::Center),
        container(
            row![
                Space::new().width(Length::FillPortion(left)),
                container(Space::new())
                    .width(Length::FillPortion(bar))
                    .height(Length::Fixed(6.0))
                    .style(move |_| container::Style {
                        background: Some(Background::Color(c.accent)),
                        border: Border {
                            radius: radius::PILL.into(),
                            ..Border::default()
                        },
                        ..container::Style::default()
                    }),
                Space::new().width(Length::FillPortion(right)),
            ]
            .width(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fixed(6.0))
        .style(move |_| container::Style {
            background: Some(Background::Color(with_alpha(c.border_default, 0.35))),
            border: Border {
                radius: radius::PILL.into(),
                ..Border::default()
            },
            ..container::Style::default()
        }),
    ]
    .spacing(6.0)
    .into()
}
