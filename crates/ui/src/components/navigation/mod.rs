//! Reusable navigation primitives (visual components only; full shell lands in Phase 4).

use iced::widget::{button, column, container, row, text, Space};
use iced::{Alignment, Background, Border, Element, Length, Padding};
use psm_theme::appearance::with_alpha;
use psm_theme::component_styles::button::ButtonVariant;
use psm_theme::component_styles::navigation::nav_item_style;
use psm_theme::typography::{inter, TypographyRole};
use psm_theme::{opacity, radius, spacing, MaterialVariant, ThemeConfig};

use crate::assets::{icon_sized, Icon};
use crate::components::buttons::{icon_button, ButtonSize};

pub fn sidebar_item<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    ic: Icon,
    label: &'a str,
    badge: Option<&'a str>,
    selected: bool,
    compact: bool,
    on_press: Option<M>,
) -> Element<'a, M> {
    let c = cfg.colors();
    let cfg_copy = *cfg;
    let icon_color = if on_press.is_none() {
        c.text_disabled
    } else if selected {
        c.accent
    } else {
        c.text_secondary
    };

    let mut content = row![icon_sized(ic, 18.0, icon_color)]
        .spacing(spacing::SM)
        .align_y(Alignment::Center);

    if !compact {
        content = content.push(
            text(label)
                .font(inter(if selected {
                    iced::font::Weight::Medium
                } else {
                    iced::font::Weight::Normal
                }))
                .size(cfg.scaled_font(TypographyRole::BodySmall.spec().size))
                .width(Length::Fill),
        );
        if let Some(b) = badge {
            content = content.push(
                container(text(b).size(cfg.scaled_font(10.0)).color(if selected {
                    c.accent
                } else {
                    c.text_secondary
                }))
                .padding(Padding::from([2.0, 6.0]))
                .style(move |_| container::Style {
                    background: Some(Background::Color(with_alpha(
                        if selected { c.accent } else { c.border_default },
                        opacity::BADGE_FILL,
                    ))),
                    border: Border {
                        radius: radius::PILL.into(),
                        ..Border::default()
                    },
                    ..container::Style::default()
                }),
            );
        }
    }

    let mut btn = button(content)
        .width(Length::Fill)
        .padding(Padding::from([spacing::SM, spacing::MD]))
        .style(move |_, status| nav_item_style(&cfg_copy, selected, false, status));
    if let Some(msg) = on_press {
        btn = btn.on_press(msg);
    }
    btn.into()
}

pub fn sidebar_group<'a, M: 'a>(
    cfg: &ThemeConfig,
    heading: &'a str,
    items: Vec<Element<'a, M>>,
) -> Element<'a, M> {
    let c = cfg.colors();
    let mut col = column![text(heading)
        .font(inter(iced::font::Weight::Semibold))
        .size(cfg.scaled_font(11.0))
        .color(c.text_muted)]
    .spacing(spacing::XS);
    for it in items {
        col = col.push(it);
    }
    col.into()
}

pub fn tab_bar<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    tabs: &'a [&'a str],
    active_idx: usize,
    on_select: impl Fn(usize) -> M + 'a,
) -> Element<'a, M> {
    let c = cfg.colors();
    let mut r = row![].spacing(spacing::XS).align_y(Alignment::End);
    for (idx, &label) in tabs.iter().enumerate() {
        let active = idx == active_idx;
        let cfg_copy = *cfg;
        let tab_btn = button(
            column![
                text(label)
                    .font(inter(if active {
                        iced::font::Weight::Semibold
                    } else {
                        iced::font::Weight::Normal
                    }))
                    .size(cfg.scaled_font(TypographyRole::Button.spec().size))
                    .color(if active { c.accent } else { c.text_secondary }),
                container(Space::new().width(Length::Fill).height(Length::Fixed(2.0))).style(
                    move |_| container::Style {
                        background: Some(Background::Color(if active {
                            c.accent
                        } else {
                            iced::Color::TRANSPARENT
                        })),
                        border: Border {
                            radius: radius::PILL.into(),
                            ..Border::default()
                        },
                        ..container::Style::default()
                    },
                ),
            ]
            .spacing(6.0),
        )
        .padding(Padding::from([spacing::SM, spacing::MD]))
        .style(move |_, status| {
            psm_theme::component_styles::button::style(
                &cfg_copy,
                ButtonVariant::Text,
                active,
                false,
                status,
            )
        })
        .on_press(on_select(idx));
        r = r.push(tab_btn);
    }
    container(r)
        .width(Length::Fill)
        .style(move |_| container::Style {
            border: Border {
                color: c.border_subtle,
                width: 0.0,
                ..Border::default()
            },
            ..container::Style::default()
        })
        .into()
}

pub fn breadcrumb<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    segments: &'a [&'a str],
    on_click: impl Fn(usize) -> M + 'a,
) -> Element<'a, M> {
    let c = cfg.colors();
    let mut r = row![].spacing(6.0).align_y(Alignment::Center);
    for (i, &seg) in segments.iter().enumerate() {
        let is_last = i + 1 == segments.len();
        if is_last {
            r = r.push(
                text(seg)
                    .font(inter(iced::font::Weight::Medium))
                    .size(cfg.scaled_font(TypographyRole::Caption.spec().size))
                    .color(c.text_primary),
            );
        } else {
            let cfg_copy = *cfg;
            r = r.push(
                button(
                    text(seg)
                        .size(cfg.scaled_font(TypographyRole::Caption.spec().size))
                        .color(c.text_secondary),
                )
                .padding(0)
                .style(move |_, status| {
                    psm_theme::component_styles::button::style(
                        &cfg_copy,
                        ButtonVariant::Text,
                        false,
                        false,
                        status,
                    )
                })
                .on_press(on_click(i)),
            );
            r = r.push(icon_sized(Icon::ChevronRight, 12.0, c.text_muted));
        }
    }
    r.into()
}

pub fn page_header<'a, M: 'a>(
    cfg: &ThemeConfig,
    title: &'a str,
    subtitle: impl Into<String>,
    trailing: Option<Element<'a, M>>,
) -> Element<'a, M> {
    let c = cfg.colors();
    let title_spec = TypographyRole::PageTitle.spec();
    let sub_spec = TypographyRole::BodySmall.spec();
    let mut r = row![column![
        text(title)
            .font(inter(title_spec.weight))
            .size(cfg.scaled_font(title_spec.size))
            .color(c.text_primary),
        text(subtitle.into())
            .size(cfg.scaled_font(sub_spec.size))
            .color(c.text_secondary),
    ]
    .spacing(2.0)
    .width(Length::Fill),]
    .spacing(spacing::MD)
    .align_y(Alignment::Center);
    if let Some(el) = trailing {
        r = r.push(el);
    }
    r.into()
}

pub fn toolbar<'a, M: 'a>(cfg: &ThemeConfig, items: Vec<Element<'a, M>>) -> Element<'a, M> {
    let cfg_copy = *cfg;
    container(row(items).spacing(spacing::SM).align_y(Alignment::Center))
        .width(Length::Fill)
        .padding(Padding::from([spacing::SM, spacing::MD]))
        .style(move |_| {
            psm_theme::component_styles::surface::material_style(
                &cfg_copy,
                MaterialVariant::ToolbarGlass,
            )
        })
        .into()
}

pub fn status_bar_item<'a, M: 'a>(
    cfg: &ThemeConfig,
    ic: Icon,
    label: impl Into<String>,
) -> Element<'a, M> {
    let c = cfg.colors();
    row![
        icon_sized(ic, 12.0, c.text_muted),
        text(label.into())
            .size(cfg.scaled_font(11.0))
            .color(c.text_secondary),
    ]
    .spacing(4.0)
    .align_y(Alignment::Center)
    .into()
}

/// Visual-only window control button (production window wiring lands in Phase 4).
pub fn window_control_button<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    ic: Icon,
    tooltip: &'a str,
    on_press: Option<M>,
) -> Element<'a, M> {
    icon_button(cfg, ic, ButtonSize::Compact, tooltip, on_press)
}

pub fn navigation_rail<'a, M: 'a>(cfg: &ThemeConfig, items: Vec<Element<'a, M>>) -> Element<'a, M> {
    let cfg_copy = *cfg;
    container(
        column(items)
            .spacing(spacing::XS)
            .align_x(Alignment::Center),
    )
    .width(Length::Fixed(64.0))
    .height(Length::Fill)
    .padding(Padding::from(spacing::SM))
    .style(move |_| {
        psm_theme::component_styles::surface::material_style(
            &cfg_copy,
            MaterialVariant::SidebarGlass,
        )
    })
    .into()
}

pub fn toolbar_group<'a, M: 'a>(items: Vec<Element<'a, M>>) -> Element<'a, M> {
    row(items)
        .spacing(spacing::XS)
        .align_y(Alignment::Center)
        .into()
}

pub fn back_button<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    label: &'a str,
    on_press: M,
) -> Element<'a, M> {
    crate::components::buttons::ui_button(
        cfg,
        crate::components::buttons::ButtonProps::new(label)
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Small)
            .leading(Icon::ArrowLeft)
            .on_press(on_press),
    )
}

pub fn section_header<'a, M: 'a>(
    cfg: &ThemeConfig,
    title: &'a str,
    subtitle: Option<&'a str>,
) -> Element<'a, M> {
    section_header_owned(cfg, title, subtitle.map(str::to_string))
}

pub fn section_header_owned<'a, M: 'a>(
    cfg: &ThemeConfig,
    title: &'a str,
    subtitle: Option<String>,
) -> Element<'a, M> {
    let c = cfg.colors();
    let spec = TypographyRole::SectionTitle.spec();
    let mut col = column![text(title)
        .font(inter(spec.weight))
        .size(cfg.scaled_font(spec.size))
        .color(c.text_primary)]
    .spacing(2.0);
    if let Some(sub) = subtitle {
        col = col.push(
            text(sub)
                .size(cfg.scaled_font(TypographyRole::BodySmall.spec().size))
                .color(c.text_secondary),
        );
    }
    col.into()
}
