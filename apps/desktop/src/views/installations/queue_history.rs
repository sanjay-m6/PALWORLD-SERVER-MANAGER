//! Centralized installation queue, filterable history, and interrupted recovery strip.

use iced::widget::{column, container, row, text, text_input, Space};
use iced::{Alignment, Background, Border, Element, Length, Padding};
use psm_theme::appearance::with_alpha;
use psm_theme::component_styles::button::ButtonVariant;
use psm_theme::typography::{inter, jetbrains_mono};
use psm_theme::{radius, spacing, MaterialVariant};
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::components::buttons::{icon_button, ui_button, ButtonProps, ButtonSize};
use psm_ui::components::feedback::empty_state_panel;

use crate::dashboard::metrics::format_bytes_iec;
use crate::installations::InstallationsMessage;
use crate::message::Message;
use crate::state::AppState;

pub fn recovery_strip(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let mut col = column![].spacing(spacing::XS);
    for rec in &state.installations.recovery {
        let name = state
            .servers
            .iter()
            .find(|s| s.id == rec.server_id)
            .map(|s| s.name.clone())
            .unwrap_or_else(|| format!("Server #{}", rec.server_id));
        let body = format!(
            "\"{name}\" stopped during {} ({:.1}%). Partial files and worlds were preserved. Use Retry to continue safely or dismiss this stale checkpoint.",
            rec.stage, rec.progress
        );
        col = col.push(
            container(
                row![
                    icon_sized(Icon::AlertTriangle, 16.0, c.warning),
                    column![
                        text("Interrupted Installation Recovered")
                            .font(inter(iced::font::Weight::Semibold))
                            .size(cfg.scaled_font(12.5))
                            .color(c.text_primary),
                        text(body)
                            .size(cfg.scaled_font(11.5))
                            .color(c.text_secondary),
                    ]
                    .spacing(2.0)
                    .width(Length::Fill),
                    ui_button(
                        cfg,
                        ButtonProps::new("Dismiss")
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Compact)
                            .on_press(Message::Installations(
                                InstallationsMessage::RequestDismissRecovery(rec.server_id),
                            )),
                    ),
                ]
                .spacing(spacing::SM)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding(Padding::from([10.0, 14.0]))
            .style(move |_| container::Style {
                background: Some(Background::Color(with_alpha(c.warning, 0.12))),
                border: Border {
                    color: with_alpha(c.warning, 0.45),
                    width: 1.0,
                    radius: radius::MEDIUM.into(),
                },
                ..container::Style::default()
            }),
        );
    }
    col.into()
}

pub fn queue_view(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let cfg_copy = *cfg;

    if state.installations.queued.is_empty() {
        return empty_state_panel(
            cfg,
            "Installation queue is empty",
            "Queued installs, updates, and repairs run sequentially per SteamCMD instance to prevent conflicting file locks.",
            None,
        );
    }

    let mut list = column![].spacing(spacing::SM);
    let len = state.installations.queued.len();
    for (idx, item) in state.installations.queued.iter().enumerate() {
        let up_msg =
            (idx > 0).then_some(Message::Installations(InstallationsMessage::MoveQueued {
                task_id: item.task_id.clone(),
                up: true,
            }));
        let down_msg =
            (idx + 1 < len).then_some(Message::Installations(InstallationsMessage::MoveQueued {
                task_id: item.task_id.clone(),
                up: false,
            }));
        list = list.push(
            container(
                row![
                    text(format!("#{}", idx + 1))
                        .font(jetbrains_mono(iced::font::Weight::Bold))
                        .size(cfg.scaled_font(12.5))
                        .color(c.accent)
                        .width(Length::Fixed(32.0)),
                    column![
                        row![
                            text(&item.server_name)
                                .font(inter(iced::font::Weight::Semibold))
                                .size(cfg.scaled_font(13.0))
                                .color(c.text_primary),
                            text(format!("{} · {}", item.operation.label(), item.branch))
                                .font(jetbrains_mono(iced::font::Weight::Normal))
                                .size(cfg.scaled_font(11.0))
                                .color(c.text_secondary),
                        ]
                        .spacing(spacing::SM)
                        .align_y(Alignment::Center),
                        text(format!(
                            "{} · {}",
                            item.waiting_reason,
                            item.install_path.display()
                        ))
                        .size(cfg.scaled_font(11.0))
                        .color(c.text_muted),
                    ]
                    .spacing(2.0)
                    .width(Length::Fill),
                    icon_button(cfg, Icon::ChevronUp, ButtonSize::Compact, "Move up", up_msg),
                    icon_button(
                        cfg,
                        Icon::ChevronDown,
                        ButtonSize::Compact,
                        "Move down",
                        down_msg
                    ),
                    ui_button(
                        cfg,
                        ButtonProps::new("Remove")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Compact)
                            .on_press(Message::Installations(InstallationsMessage::RemoveQueued(
                                item.task_id.clone()
                            ),)),
                    ),
                ]
                .spacing(spacing::SM)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding(Padding::from([12.0, 16.0]))
            .style(move |_| {
                psm_theme::component_styles::surface::material_style(
                    &cfg_copy,
                    MaterialVariant::ContentSurface,
                )
            }),
        );
    }
    list.into()
}

pub fn history_view(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let cfg_copy = *cfg;
    let inst = &state.installations;
    let rows = inst.filtered_history();

    let filters = row![
        text_input("Search build, branch, or notes…", &inst.history_search)
            .on_input(|q| Message::Installations(InstallationsMessage::HistorySearchChanged(q)))
            .size(cfg.scaled_font(12.0))
            .width(Length::Fixed(260.0)),
        Space::new().width(Length::Fill),
        status_filter_btn(cfg, "All", None, inst.history_status_filter.as_deref()),
        status_filter_btn(
            cfg,
            "Completed",
            Some("completed"),
            inst.history_status_filter.as_deref()
        ),
        status_filter_btn(
            cfg,
            "Failed",
            Some("failed"),
            inst.history_status_filter.as_deref()
        ),
        status_filter_btn(
            cfg,
            "Cancelled",
            Some("cancelled"),
            inst.history_status_filter.as_deref()
        ),
    ]
    .spacing(spacing::XS)
    .align_y(Alignment::Center);

    if rows.is_empty() {
        return column![
            filters,
            empty_state_panel(
                cfg,
                "No installation history yet",
                "Completed, failed, and cancelled operations appear here with real transfer sizes and verification outcomes.",
                None,
            ),
        ]
        .spacing(spacing::MD)
        .into();
    }

    let mut list = column![filters].spacing(spacing::SM);
    for h in rows {
        let name = state
            .servers
            .iter()
            .find(|s| s.id == h.server_id)
            .map(|s| s.name.clone())
            .unwrap_or_else(|| format!("Server #{}", h.server_id));
        let (icon, tone) = match h.status.as_str() {
            "completed" => (Icon::CircleCheck, c.success),
            "failed" => (Icon::CircleX, c.danger),
            "cancelled" => (Icon::AlertTriangle, c.warning),
            _ => (Icon::Info, c.text_muted),
        };
        list = list.push(
            container(
                row![
                    icon_sized(icon, 16.0, tone),
                    column![
                        row![
                            text(name)
                                .font(inter(iced::font::Weight::Semibold))
                                .size(cfg.scaled_font(12.5))
                                .color(c.text_primary),
                            text(format!(
                                "{} · {} · {}",
                                h.status,
                                h.branch,
                                if h.version.is_empty() {
                                    "build —"
                                } else {
                                    &h.version
                                }
                            ))
                            .font(jetbrains_mono(iced::font::Weight::Normal))
                            .size(cfg.scaled_font(11.0))
                            .color(tone),
                        ]
                        .spacing(spacing::SM)
                        .align_y(Alignment::Center),
                        text(&h.notes)
                            .size(cfg.scaled_font(11.0))
                            .color(c.text_secondary),
                    ]
                    .spacing(2.0)
                    .width(Length::Fill),
                    column![
                        text(format_bytes_iec(h.downloaded_size))
                            .font(jetbrains_mono(iced::font::Weight::Medium))
                            .size(cfg.scaled_font(11.5))
                            .color(c.text_primary),
                        text(format!("{}s · {}", h.duration_seconds, h.created_at))
                            .font(jetbrains_mono(iced::font::Weight::Normal))
                            .size(cfg.scaled_font(10.0))
                            .color(c.text_muted),
                    ]
                    .spacing(1.0)
                    .align_x(Alignment::End),
                ]
                .spacing(spacing::SM)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding(Padding::from([10.0, 14.0]))
            .style(move |_| {
                psm_theme::component_styles::surface::material_style(
                    &cfg_copy,
                    MaterialVariant::ContentSurface,
                )
            }),
        );
    }

    list.into()
}

fn status_filter_btn<'a>(
    cfg: &psm_theme::ThemeConfig,
    label: &'static str,
    target: Option<&'static str>,
    current: Option<&str>,
) -> Element<'a, Message> {
    let selected = target == current;
    ui_button(
        cfg,
        ButtonProps::new(label)
            .variant(if selected {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Ghost
            })
            .size(ButtonSize::Compact)
            .on_press(Message::Installations(
                InstallationsMessage::HistoryStatusFilter(target.map(str::to_string)),
            )),
    )
}
