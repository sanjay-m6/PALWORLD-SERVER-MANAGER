//! Loading skeletons, spinners, indeterminate/determinate progress, and empty/error/retry states.

use iced::widget::{column, container, row, text, Space};
use iced::{Alignment, Background, Border, Element, Length, Padding};
use psm_theme::appearance::with_alpha;
use psm_theme::component_styles::button::ButtonVariant;
use psm_theme::component_styles::notification::{alert_container, FeedbackTone};
use psm_theme::typography::{inter, TypographyRole};
use psm_theme::{opacity, radius, spacing, ThemeConfig};

use crate::assets::{icon_sized, Icon};
use crate::components::buttons::{ui_button, ButtonProps, ButtonSize};

/// Skeleton bar interpolating shimmer position only when `shimmer_t` animates.
pub fn skeleton_bar<'a, M: 'a>(
    cfg: &ThemeConfig,
    width: Length,
    height: f32,
    shimmer_t: f32,
) -> Element<'a, M> {
    let c = cfg.colors();
    let alpha = if matches!(
        cfg.motion_preference(),
        psm_theme::MotionPreference::Reduced
    ) {
        0.22
    } else {
        0.16 + 0.14 * (0.5 - (shimmer_t - 0.5).abs()) * 2.0
    };
    let bg = with_alpha(c.text_muted, alpha);
    container(Space::new().width(width).height(Length::Fixed(height)))
        .style(move |_| container::Style {
            background: Some(Background::Color(bg)),
            border: Border {
                radius: radius::SMALL.into(),
                ..Border::default()
            },
            ..container::Style::default()
        })
        .into()
}

pub fn skeleton_card<'a, M: 'a>(cfg: &ThemeConfig, shimmer_t: f32) -> Element<'a, M> {
    let cfg_copy = *cfg;
    container(
        column![
            skeleton_bar(cfg, Length::Fixed(160.0), 16.0, shimmer_t),
            skeleton_bar(cfg, Length::Fill, 12.0, shimmer_t),
            skeleton_bar(cfg, Length::FillPortion(2), 12.0, shimmer_t),
        ]
        .spacing(spacing::SM),
    )
    .width(Length::Fill)
    .padding(Padding::from(cfg.density.card_padding()))
    .style(move |_| {
        psm_theme::component_styles::surface::material_style(
            &cfg_copy,
            psm_theme::MaterialVariant::ContentSurface,
        )
    })
    .into()
}

pub fn indeterminate_progress<'a, M: 'a>(
    cfg: &ThemeConfig,
    label: &'a str,
    phase: f32,
) -> Element<'a, M> {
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

pub fn state_panel<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    ic: Icon,
    tone: FeedbackTone,
    title: &'a str,
    description: &'a str,
    action: Option<(&'a str, M)>,
) -> Element<'a, M> {
    let c = cfg.colors();
    let fg = tone.color(cfg);
    let title_spec = TypographyRole::CardTitle.spec();
    let mut col = column![
        container(icon_sized(ic, 28.0, fg))
            .padding(Padding::from(spacing::MD))
            .style(move |_| container::Style {
                background: Some(Background::Color(with_alpha(fg, opacity::BADGE_FILL))),
                border: Border {
                    color: with_alpha(fg, 0.4),
                    width: 1.0,
                    radius: radius::PILL.into(),
                },
                ..container::Style::default()
            }),
        text(title)
            .font(inter(title_spec.weight))
            .size(cfg.scaled_font(title_spec.size))
            .color(c.text_primary),
        text(description)
            .size(cfg.scaled_font(TypographyRole::BodySmall.spec().size))
            .color(c.text_secondary),
    ]
    .spacing(spacing::SM)
    .align_x(Alignment::Center);

    if let Some((lbl, msg)) = action {
        col = col.push(ui_button(
            cfg,
            ButtonProps::new(lbl)
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Small)
                .on_press(msg),
        ));
    }

    let cfg_copy = *cfg;
    container(col)
        .width(Length::Fill)
        .padding(Padding::from(spacing::XXL))
        .align_x(Alignment::Center)
        .style(move |_| alert_container(&cfg_copy, tone))
        .into()
}

pub fn skeleton_table<'a, M: 'a>(cfg: &ThemeConfig, rows: usize, shimmer_t: f32) -> Element<'a, M> {
    let mut col = column![skeleton_bar(cfg, Length::Fill, 26.0, shimmer_t)].spacing(spacing::XS);
    for _ in 0..rows.min(12) {
        col = col.push(
            row![
                skeleton_bar(cfg, Length::FillPortion(2), 16.0, shimmer_t),
                skeleton_bar(cfg, Length::FillPortion(1), 16.0, shimmer_t),
                skeleton_bar(cfg, Length::FillPortion(1), 16.0, shimmer_t),
            ]
            .spacing(spacing::SM),
        );
    }
    col.into()
}

pub fn loading_spinner<'a, M: 'a>(cfg: &ThemeConfig, label: &'a str) -> Element<'a, M> {
    let c = cfg.colors();
    row![
        icon_sized(Icon::LoaderCircle, 16.0, c.accent),
        text(label)
            .size(cfg.scaled_font(TypographyRole::BodySmall.spec().size))
            .color(c.text_secondary),
    ]
    .spacing(spacing::SM)
    .align_y(Alignment::Center)
    .into()
}

pub fn empty_state_panel<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    title: &'a str,
    description: &'a str,
    action: Option<(&'a str, M)>,
) -> Element<'a, M> {
    state_panel(
        cfg,
        Icon::Server,
        FeedbackTone::Neutral,
        title,
        description,
        action,
    )
}

pub fn no_search_results<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    query: &'a str,
    on_clear: M,
) -> Element<'a, M> {
    let c = cfg.colors();
    let cfg_copy = *cfg;
    let body = column![
        icon_sized(Icon::Search, 24.0, c.text_muted),
        text(format!("No results for \"{query}\""))
            .font(inter(iced::font::Weight::Semibold))
            .size(cfg.scaled_font(TypographyRole::CardTitle.spec().size))
            .color(c.text_primary),
        ui_button(
            cfg,
            ButtonProps::new("Clear search")
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Small)
                .on_press(on_clear),
        ),
    ]
    .spacing(spacing::SM)
    .align_x(Alignment::Center);
    container(body)
        .width(Length::Fill)
        .padding(Padding::from(spacing::XL))
        .align_x(Alignment::Center)
        .style(move |_| alert_container(&cfg_copy, FeedbackTone::Neutral))
        .into()
}

pub fn error_state_panel<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    title: &'a str,
    summary: &'a str,
    on_retry: Option<M>,
) -> Element<'a, M> {
    state_panel(
        cfg,
        Icon::CircleX,
        FeedbackTone::Danger,
        title,
        summary,
        on_retry.map(|m| ("Retry", m)),
    )
}

pub fn offline_state_panel<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    description: &'a str,
    on_retry: Option<M>,
) -> Element<'a, M> {
    state_panel(
        cfg,
        Icon::Wifi,
        FeedbackTone::Warning,
        "Offline",
        description,
        on_retry.map(|m| ("Reconnect", m)),
    )
}

pub fn permission_denied_panel<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    description: &'a str,
) -> Element<'a, M> {
    state_panel(
        cfg,
        Icon::ShieldX,
        FeedbackTone::Danger,
        "Permission Denied",
        description,
        None,
    )
}

pub fn retry_panel<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    summary: &'a str,
    on_retry: M,
) -> Element<'a, M> {
    state_panel(
        cfg,
        Icon::RefreshCw,
        FeedbackTone::Warning,
        "Action Needed",
        summary,
        Some(("Try Again", on_retry)),
    )
}
