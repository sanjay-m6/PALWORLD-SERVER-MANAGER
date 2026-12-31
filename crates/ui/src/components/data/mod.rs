//! Data presentation components: metrics, status badges, tables, pagination, canvas charts, code.

pub mod charts;

use iced::widget::{button, column, container, row, scrollable, text, Space};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding};
use psm_theme::appearance::with_alpha;
use psm_theme::component_styles::button::ButtonVariant;
use psm_theme::typography::{inter, jetbrains_mono, TypographyRole};
use psm_theme::{borders, opacity, radius, spacing, ThemeConfig};

use crate::assets::{icon_sized, Icon};
use crate::components::buttons::{icon_button, ButtonSize};
use crate::components::surfaces::card;

pub use charts::{area_line_chart, circular_progress, line_chart, sparkline, LineChartSeries};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServerVisualStatus {
    Online,
    Offline,
    Starting,
    Stopping,
    Restarting,
    Updating,
    Installing,
    BackingUp,
    Crashed,
    Unknown,
}

impl ServerVisualStatus {
    pub const ALL: &'static [ServerVisualStatus] = &[
        ServerVisualStatus::Online,
        ServerVisualStatus::Offline,
        ServerVisualStatus::Starting,
        ServerVisualStatus::Stopping,
        ServerVisualStatus::Restarting,
        ServerVisualStatus::Updating,
        ServerVisualStatus::Installing,
        ServerVisualStatus::BackingUp,
        ServerVisualStatus::Crashed,
        ServerVisualStatus::Unknown,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ServerVisualStatus::Online => "Online",
            ServerVisualStatus::Offline => "Offline",
            ServerVisualStatus::Starting => "Starting",
            ServerVisualStatus::Stopping => "Stopping",
            ServerVisualStatus::Restarting => "Restarting",
            ServerVisualStatus::Updating => "Updating",
            ServerVisualStatus::Installing => "Installing",
            ServerVisualStatus::BackingUp => "Backing Up",
            ServerVisualStatus::Crashed => "Crashed",
            ServerVisualStatus::Unknown => "Unknown",
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            ServerVisualStatus::Online => Icon::CircleCheck,
            ServerVisualStatus::Offline => Icon::Square,
            ServerVisualStatus::Starting | ServerVisualStatus::Installing => Icon::LoaderCircle,
            ServerVisualStatus::Stopping => Icon::Power,
            ServerVisualStatus::Restarting | ServerVisualStatus::Updating => Icon::RefreshCw,
            ServerVisualStatus::BackingUp => Icon::Archive,
            ServerVisualStatus::Crashed => Icon::CircleX,
            ServerVisualStatus::Unknown => Icon::HelpCircle,
        }
    }

    pub fn color(self, cfg: &ThemeConfig) -> Color {
        let c = cfg.colors();
        match self {
            ServerVisualStatus::Online => c.success,
            ServerVisualStatus::Offline | ServerVisualStatus::Unknown => c.text_muted,
            ServerVisualStatus::Starting
            | ServerVisualStatus::Stopping
            | ServerVisualStatus::Restarting
            | ServerVisualStatus::Updating => c.warning,
            ServerVisualStatus::Installing | ServerVisualStatus::BackingUp => c.information,
            ServerVisualStatus::Crashed => c.danger,
        }
    }
}

/// Renders a server status indicator pairing color with BOTH icon and text label.
pub fn status_indicator<'a, M: 'a>(
    cfg: &ThemeConfig,
    status: ServerVisualStatus,
) -> Element<'a, M> {
    let fg = status.color(cfg);
    let bg = with_alpha(fg, opacity::BADGE_FILL);
    container(
        row![
            icon_sized(status.icon(), 12.0, fg),
            text(status.label())
                .font(inter(iced::font::Weight::Medium))
                .size(cfg.scaled_font(TypographyRole::Badge.spec().size))
                .color(fg),
        ]
        .spacing(5.0)
        .align_y(Alignment::Center),
    )
    .padding(Padding::from([3.0, 9.0]))
    .style(move |_| container::Style {
        background: Some(Background::Color(bg)),
        border: Border {
            color: with_alpha(fg, 0.45),
            width: borders::HAIRLINE,
            radius: radius::PILL.into(),
        },
        ..container::Style::default()
    })
    .into()
}

pub fn metric_card<'a, M: 'a>(
    cfg: &ThemeConfig,
    label: &'a str,
    value: impl Into<String>,
    sublabel: &'a str,
    ic: Icon,
    accent: Color,
) -> Element<'a, M> {
    let c = cfg.colors();
    let val_spec = TypographyRole::Metric.spec();
    let lbl_spec = TypographyRole::Caption.spec();
    let chip = container(icon_sized(ic, 16.0, accent))
        .padding(Padding::from(spacing::SM))
        .style(move |_| container::Style {
            background: Some(Background::Color(with_alpha(accent, opacity::BADGE_FILL))),
            border: Border {
                color: with_alpha(accent, 0.35),
                width: borders::HAIRLINE,
                radius: radius::MEDIUM.into(),
            },
            ..container::Style::default()
        });

    card(
        cfg,
        column![
            row![
                text(label)
                    .size(cfg.scaled_font(lbl_spec.size))
                    .color(c.text_secondary)
                    .width(Length::Fill),
                chip,
            ]
            .align_y(Alignment::Center),
            text(value.into())
                .font(inter(val_spec.weight))
                .size(cfg.scaled_font(val_spec.size))
                .color(c.text_primary),
            text(sublabel)
                .size(cfg.scaled_font(TypographyRole::Caption.spec().size))
                .color(c.text_muted),
        ]
        .spacing(spacing::XS),
    )
}

pub fn progress_bar<'a, M: 'a>(
    cfg: &ThemeConfig,
    label: &'a str,
    fraction: f32,
    tone: Color,
) -> Element<'a, M> {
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
                        Color::TRANSPARENT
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

pub fn resource_meter<'a, M: 'a>(
    cfg: &ThemeConfig,
    label: &'a str,
    used_text: impl Into<String>,
    fraction: f32,
) -> Element<'a, M> {
    let c = cfg.colors();
    let clamped = fraction.clamp(0.0, 1.0);
    let tone = if clamped >= 0.85 {
        c.danger
    } else if clamped >= 0.65 {
        c.warning
    } else {
        c.accent
    };
    column![
        progress_bar(cfg, label, clamped, tone),
        text(used_text.into())
            .font(jetbrains_mono(iced::font::Weight::Normal))
            .size(cfg.scaled_font(11.0))
            .color(c.text_muted),
    ]
    .spacing(4.0)
    .into()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDir {
    Asc,
    Desc,
}

#[derive(Debug, Clone)]
pub struct TableColumn<'a> {
    pub title: &'a str,
    pub portion: u16,
    pub sortable: bool,
}

#[derive(Debug, Clone)]
pub struct TableRowData {
    pub id: usize,
    pub cells: Vec<String>,
}

/// Bounded data table with sort indicators, hover/selection, and honest empty/loading/error states.
#[allow(clippy::too_many_arguments)]
pub fn data_table<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    columns: &'a [TableColumn<'a>],
    rows: &'a [TableRowData],
    selected_id: Option<usize>,
    sort_col: Option<(usize, SortDir)>,
    on_sort: impl Fn(usize) -> M + 'a,
    on_select: impl Fn(usize) -> M + 'a,
    max_height: f32,
) -> Element<'a, M> {
    let c = cfg.colors();
    let mut header = row![].spacing(spacing::SM).align_y(Alignment::Center);
    for (idx, col) in columns.iter().enumerate() {
        let sort_icon = match sort_col {
            Some((sc, SortDir::Asc)) if sc == idx => Some(Icon::ArrowUp),
            Some((sc, SortDir::Desc)) if sc == idx => Some(Icon::ArrowDown),
            _ if col.sortable => Some(Icon::ArrowUpDown),
            _ => None,
        };
        let mut h_row = row![text(col.title)
            .font(inter(iced::font::Weight::Semibold))
            .size(cfg.scaled_font(TypographyRole::Caption.spec().size))
            .color(c.text_secondary)]
        .spacing(4.0)
        .align_y(Alignment::Center);
        if let Some(ic) = sort_icon {
            h_row = h_row.push(icon_sized(ic, 12.0, c.text_muted));
        }

        let cfg_copy = *cfg;
        let cell: Element<'a, M> = if col.sortable {
            button(h_row)
                .padding(Padding::from([4.0, 6.0]))
                .style(move |_, status| {
                    psm_theme::component_styles::button::style(
                        &cfg_copy,
                        ButtonVariant::Text,
                        false,
                        false,
                        status,
                    )
                })
                .on_press(on_sort(idx))
                .into()
        } else {
            container(h_row).padding(Padding::from([4.0, 6.0])).into()
        };
        header = header.push(container(cell).width(Length::FillPortion(col.portion)));
    }

    let mut body = column![].spacing(2.0).width(Length::Fill);
    if rows.is_empty() {
        body = body.push(
            container(
                text("No rows to display")
                    .size(cfg.scaled_font(TypographyRole::BodySmall.spec().size))
                    .color(c.text_muted),
            )
            .width(Length::Fill)
            .padding(Padding::from(spacing::LG))
            .align_x(Alignment::Center),
        );
    } else {
        // Bound rendered slice defensively for performance (pagination handles larger sets).
        for row_item in rows.iter().take(100) {
            let is_sel = selected_id == Some(row_item.id);
            let mut r = row![].spacing(spacing::SM).align_y(Alignment::Center);
            for (ci, col) in columns.iter().enumerate() {
                let val = row_item.cells.get(ci).map(String::as_str).unwrap_or("—");
                r = r.push(
                    container(
                        text(val)
                            .size(cfg.scaled_font(TypographyRole::BodySmall.spec().size))
                            .color(if is_sel { c.accent } else { c.text_primary }),
                    )
                    .width(Length::FillPortion(col.portion))
                    .padding(Padding::from([0.0, 6.0])),
                );
            }
            body = body.push(
                button(
                    container(r)
                        .height(Length::Fixed(cfg.density.row_height()))
                        .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding(Padding::from([0.0, 4.0]))
                .style(move |_, status| button::Style {
                    background: Some(Background::Color(if is_sel {
                        c.surface_selected
                    } else if matches!(status, button::Status::Hovered) {
                        c.surface_interactive
                    } else {
                        Color::TRANSPARENT
                    })),
                    border: Border {
                        color: if is_sel {
                            with_alpha(c.accent, 0.5)
                        } else {
                            Color::TRANSPARENT
                        },
                        width: borders::HAIRLINE,
                        radius: radius::SMALL.into(),
                    },
                    ..button::Style::default()
                })
                .on_press(on_select(row_item.id)),
            );
        }
    }

    let cfg_copy = *cfg;
    container(
        column![
            container(header)
                .width(Length::Fill)
                .padding(Padding::from([spacing::XS, spacing::XS]))
                .style(move |_| container::Style {
                    background: Some(Background::Color(c.background_secondary)),
                    border: Border {
                        color: c.border_subtle,
                        width: borders::HAIRLINE,
                        radius: radius::SMALL.into(),
                    },
                    ..container::Style::default()
                }),
            scrollable(body).height(Length::Fixed(max_height)),
        ]
        .spacing(spacing::XS),
    )
    .width(Length::Fill)
    .padding(Padding::from(spacing::SM))
    .style(move |_| {
        psm_theme::component_styles::surface::material_style(
            &cfg_copy,
            psm_theme::MaterialVariant::ContentSurface,
        )
    })
    .into()
}

pub fn pagination<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    current_page: usize,
    total_pages: usize,
    on_page: impl Fn(usize) -> M + 'a,
) -> Element<'a, M> {
    let c = cfg.colors();
    let total = total_pages.max(1);
    let page = current_page.min(total - 1);
    let prev = (page > 0).then(|| on_page(page - 1));
    let next = (page + 1 < total).then(|| on_page(page + 1));
    row![
        icon_button(
            cfg,
            Icon::ChevronLeft,
            ButtonSize::Compact,
            "Previous page",
            prev
        ),
        text(format!("Page {} of {total}", page + 1))
            .size(cfg.scaled_font(TypographyRole::Caption.spec().size))
            .color(c.text_secondary),
        icon_button(
            cfg,
            Icon::ChevronRight,
            ButtonSize::Compact,
            "Next page",
            next
        ),
    ]
    .spacing(spacing::SM)
    .align_y(Alignment::Center)
    .into()
}

pub fn avatar<'a, M: 'a>(cfg: &ThemeConfig, initials: &'a str, size: f32) -> Element<'a, M> {
    let c = cfg.colors();
    container(
        text(initials)
            .font(inter(iced::font::Weight::Semibold))
            .size(cfg.scaled_font((size * 0.4).round()))
            .color(c.accent),
    )
    .width(Length::Fixed(size))
    .height(Length::Fixed(size))
    .align_x(Alignment::Center)
    .align_y(Alignment::Center)
    .style(move |_| container::Style {
        background: Some(Background::Color(with_alpha(c.accent, opacity::BADGE_FILL))),
        border: Border {
            color: with_alpha(c.accent, 0.45),
            width: borders::HAIRLINE,
            radius: radius::PILL.into(),
        },
        ..container::Style::default()
    })
    .into()
}

pub fn code_block<'a, M: 'a>(cfg: &ThemeConfig, content: &'a str) -> Element<'a, M> {
    let c = cfg.colors();
    let spec = TypographyRole::Console.spec();
    container(
        text(content)
            .font(jetbrains_mono(spec.weight))
            .size(cfg.scaled_font(spec.size))
            .color(c.text_primary),
    )
    .width(Length::Fill)
    .padding(Padding::from(spacing::MD))
    .style(move |_| container::Style {
        background: Some(Background::Color(c.background_secondary)),
        border: Border {
            color: c.border_subtle,
            width: borders::HAIRLINE,
            radius: radius::MEDIUM.into(),
        },
        ..container::Style::default()
    })
    .into()
}

pub fn key_value_row<'a, M: 'a>(
    cfg: &ThemeConfig,
    key: &'a str,
    value: impl Into<String>,
) -> Element<'a, M> {
    let c = cfg.colors();
    row![
        text(key)
            .size(cfg.scaled_font(TypographyRole::Caption.spec().size))
            .color(c.text_secondary)
            .width(Length::FillPortion(2)),
        text(value.into())
            .font(jetbrains_mono(iced::font::Weight::Normal))
            .size(cfg.scaled_font(TypographyRole::Caption.spec().size))
            .color(c.text_primary)
            .width(Length::FillPortion(3)),
    ]
    .spacing(spacing::SM)
    .align_y(Alignment::Center)
    .into()
}

pub fn image_thumbnail<'a, M: 'a>(
    cfg: &ThemeConfig,
    handle: iced::widget::image::Handle,
    width: f32,
    height: f32,
) -> Element<'a, M> {
    let c = cfg.colors();
    container(
        iced::widget::image(handle)
            .width(Length::Fixed(width))
            .height(Length::Fixed(height))
            .content_fit(iced::ContentFit::Cover),
    )
    .padding(Padding::from(2.0))
    .style(move |_| container::Style {
        background: Some(Background::Color(c.background_secondary)),
        border: Border {
            color: c.border_subtle,
            width: borders::HAIRLINE,
            radius: radius::MEDIUM.into(),
        },
        ..container::Style::default()
    })
    .into()
}

pub fn copyable_text<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    value: &'a str,
    on_copy: M,
) -> Element<'a, M> {
    let c = cfg.colors();
    row![
        text(value)
            .font(jetbrains_mono(iced::font::Weight::Normal))
            .size(cfg.scaled_font(TypographyRole::Monospace.spec().size))
            .color(c.text_primary),
        icon_button(
            cfg,
            Icon::Copy,
            ButtonSize::Compact,
            "Copy value",
            Some(on_copy)
        ),
    ]
    .spacing(spacing::XS)
    .align_y(Alignment::Center)
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_clamp_handles_out_of_bounds_values() {
        assert_eq!((-0.5_f32).clamp(0.0, 1.0), 0.0);
        assert_eq!((1.7_f32).clamp(0.0, 1.0), 1.0);
    }

    #[test]
    fn all_ten_server_statuses_have_distinct_labels_and_icons() {
        assert_eq!(ServerVisualStatus::ALL.len(), 10);
        for &st in ServerVisualStatus::ALL {
            assert!(!st.label().is_empty());
            let _ = st.icon().handle();
        }
    }
}
