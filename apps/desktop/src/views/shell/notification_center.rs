//! Right-side `380px` glass Notification Center drawer with pinned critical errors.

use iced::widget::{column, container, mouse_area, opaque, row, scrollable, text, Space};
use iced::{Alignment, Background, Border, Element, Length, Padding};
use psm_theme::appearance::with_alpha;
use psm_theme::component_styles::button::ButtonVariant;
use psm_theme::typography::{inter, jetbrains_mono, TypographyRole};
use psm_theme::{radius, spacing, MaterialVariant, ThemeConfig};
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::components::buttons::{icon_button, ui_button, ButtonProps, ButtonSize};

use crate::message::Message;
use crate::shell::notifications::{NotificationEntry, NotificationFilter, NotificationSeverity};
use crate::shell::{metrics, ShellMessage};
use crate::state::AppState;

pub fn view(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let cfg_copy = *cfg;
    let nc = &state.shell.notifications;

    let drawer_w =
        (state.shell.window_size.width - 24.0).clamp(280.0, metrics::NOTIFICATION_DRAWER_WIDTH);
    let unread = nc.unread_count();

    let header = row![
        icon_sized(Icon::Bell, 16.0, c.accent),
        text("Notifications")
            .font(inter(iced::font::Weight::Semibold))
            .size(cfg.scaled_font(TypographyRole::CardTitle.spec().size))
            .color(c.text_primary),
        if unread > 0 {
            container(
                text(unread.to_string())
                    .font(inter(iced::font::Weight::Semibold))
                    .size(cfg.scaled_font(10.0))
                    .color(c.accent_foreground),
            )
            .padding(Padding::from([2.0, 6.0]))
            .style(move |_| container::Style {
                background: Some(Background::Color(c.accent)),
                border: Border {
                    radius: radius::PILL.into(),
                    ..Border::default()
                },
                ..container::Style::default()
            })
        } else {
            container(Space::new().width(0.0).height(0.0))
        },
        Space::new().width(Length::Fill),
        icon_button(
            cfg,
            Icon::X,
            ButtonSize::Compact,
            "Close notifications (Esc)",
            Some(Message::Shell(ShellMessage::CloseOverlays)),
        ),
    ]
    .spacing(spacing::SM)
    .align_y(Alignment::Center);

    let mut filter_row = row![].spacing(4.0).align_y(Alignment::Center);
    for &f in NotificationFilter::ALL {
        let selected = nc.filter == f;
        filter_row = filter_row.push(ui_button(
            cfg,
            ButtonProps::new(f.label())
                .variant(if selected {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Ghost
                })
                .size(ButtonSize::Compact)
                .selected(selected)
                .on_press(Message::Shell(ShellMessage::SetNotificationFilter(f))),
        ));
    }

    let action_row = row![
        ui_button(
            cfg,
            ButtonProps::new("Mark all read")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Compact)
                .leading(Icon::Check)
                .on_press(Message::Shell(ShellMessage::MarkAllNotificationsRead)),
        ),
        Space::new().width(Length::Fill),
        ui_button(
            cfg,
            ButtonProps::new("Clear history")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Compact)
                .leading(Icon::Trash)
                .on_press(Message::Shell(ShellMessage::ClearEligibleNotifications)),
        ),
    ]
    .align_y(Alignment::Center);

    let mut body = column![].spacing(spacing::SM).width(Length::Fill);

    // Pinned Active Critical Errors (never cleared by Clear History).
    let critical: Vec<&NotificationEntry> = nc.critical_entries().rev().collect();
    if !critical.is_empty() {
        body = body.push(
            text("ACTIVE CRITICAL ERRORS")
                .font(inter(iced::font::Weight::Semibold))
                .size(cfg.scaled_font(10.0))
                .color(c.danger),
        );
        for entry in critical {
            body = body.push(entry_card(cfg, entry, true));
        }
        body = body.push(Space::new().height(spacing::XS));
    }

    let filtered = nc.filtered_history();
    if filtered.is_empty() && nc.critical_len() == 0 {
        body = body.push(
            container(
                column![
                    icon_sized(Icon::Bell, 28.0, c.text_muted),
                    text("No notifications")
                        .font(inter(iced::font::Weight::Semibold))
                        .size(cfg.scaled_font(TypographyRole::CardTitle.spec().size))
                        .color(c.text_primary),
                    text("Real server, backup, installation, and application events appear here.")
                        .size(cfg.scaled_font(TypographyRole::Caption.spec().size))
                        .color(c.text_muted),
                ]
                .spacing(spacing::XS)
                .align_x(Alignment::Center),
            )
            .width(Length::Fill)
            .padding(Padding::from([spacing::XXXL, spacing::MD]))
            .align_x(Alignment::Center),
        );
    } else if filtered.is_empty() {
        body = body.push(
            text("No notifications match the selected filter.")
                .size(cfg.scaled_font(TypographyRole::Caption.spec().size))
                .color(c.text_muted),
        );
    } else {
        body = body.push(
            text("SESSION HISTORY")
                .font(inter(iced::font::Weight::Semibold))
                .size(cfg.scaled_font(10.0))
                .color(c.text_muted),
        );
        for entry in filtered {
            body = body.push(entry_card(cfg, entry, false));
        }
    }

    let drawer = container(
        column![
            header,
            filter_row,
            action_row,
            container(Space::new().width(Length::Fill).height(Length::Fixed(1.0))).style(
                move |_| container::Style {
                    background: Some(Background::Color(with_alpha(c.border_subtle, 0.8))),
                    ..container::Style::default()
                },
            ),
            scrollable(body).height(Length::Fill),
        ]
        .spacing(spacing::SM)
        .height(Length::Fill),
    )
    .width(Length::Fixed(drawer_w))
    .height(Length::Fill)
    .padding(Padding::from(spacing::LG))
    .style(move |_| {
        let mut s = psm_theme::component_styles::surface::material_style(
            &cfg_copy,
            MaterialVariant::FloatingPanel,
        );
        // Solid fill prevents linear-sRGB ghosting of bright toolbar/card text underneath.
        s.background = Some(Background::Color(iced::Color {
            a: 1.0,
            ..c.surface_elevated
        }));
        s.border = Border {
            color: with_alpha(c.border_default, 0.62),
            width: 1.0,
            radius: radius::LARGE.into(),
        };
        s
    });

    let top_inset = if state.shell.decorations.uses_custom_title_bar() {
        metrics::TITLE_BAR_HEIGHT + 6.0
    } else {
        8.0
    };

    let overlay = mouse_area(
        container(
            row![Space::new().width(Length::Fill), opaque(drawer),]
                .width(Length::Fill)
                .height(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding {
            top: top_inset,
            right: 8.0,
            bottom: metrics::STATUS_BAR_HEIGHT + 6.0,
            left: 8.0,
        })
        .style(move |_| container::Style {
            background: Some(Background::Color(with_alpha(c.overlay_scrim, 0.35))),
            ..container::Style::default()
        }),
    )
    .on_press(Message::Shell(ShellMessage::CloseOverlays));

    overlay.into()
}

fn entry_card<'a>(
    cfg: &ThemeConfig,
    entry: &'a NotificationEntry,
    pinned: bool,
) -> Element<'a, Message> {
    let c = cfg.colors();
    let fg = entry.severity.tone().color(cfg);
    let ic = match entry.severity {
        NotificationSeverity::Success => Icon::CircleCheck,
        NotificationSeverity::Warning => Icon::AlertTriangle,
        NotificationSeverity::Error => Icon::CircleX,
        NotificationSeverity::Info => Icon::Info,
    };

    let time_str = entry.timestamp.format("%H:%M").to_string();
    let mut meta = row![
        text(entry.category.label())
            .size(cfg.scaled_font(10.0))
            .color(c.text_muted),
        text("·").size(cfg.scaled_font(10.0)).color(c.text_muted),
        text(time_str)
            .font(jetbrains_mono(iced::font::Weight::Normal))
            .size(cfg.scaled_font(10.0))
            .color(c.text_muted),
    ]
    .spacing(4.0)
    .align_y(Alignment::Center);

    if entry.repeat_count > 1 {
        meta = meta.push(
            container(
                text(format!("×{}", entry.repeat_count))
                    .font(jetbrains_mono(iced::font::Weight::Medium))
                    .size(cfg.scaled_font(9.5))
                    .color(fg),
            )
            .padding(Padding::from([1.0, 5.0]))
            .style(move |_| container::Style {
                background: Some(Background::Color(with_alpha(fg, 0.16))),
                border: Border {
                    radius: radius::PILL.into(),
                    ..Border::default()
                },
                ..container::Style::default()
            }),
        );
    }

    let mut actions = row![].spacing(4.0).align_y(Alignment::Center);
    if !entry.read {
        actions = actions.push(ui_button(
            cfg,
            ButtonProps::new("Mark read")
                .variant(ButtonVariant::Text)
                .size(ButtonSize::Compact)
                .on_press(Message::Shell(ShellMessage::MarkNotificationRead(entry.id))),
        ));
    }
    if entry.route.is_some() {
        actions = actions.push(ui_button(
            cfg,
            ButtonProps::new("Open")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Compact)
                .on_press(Message::Shell(ShellMessage::OpenNotificationRoute(
                    entry.id,
                ))),
        ));
    }

    container(
        row![
            icon_sized(ic, 16.0, fg),
            column![
                row![
                    text(&entry.title)
                        .font(inter(if entry.read {
                            iced::font::Weight::Normal
                        } else {
                            iced::font::Weight::Semibold
                        }))
                        .size(cfg.scaled_font(TypographyRole::Label.spec().size))
                        .color(c.text_primary)
                        .width(Length::Fill),
                    icon_button(
                        cfg,
                        Icon::X,
                        ButtonSize::Compact,
                        "Dismiss notification",
                        Some(Message::Shell(ShellMessage::DismissNotification(entry.id))),
                    ),
                ]
                .align_y(Alignment::Center),
                text(&entry.message)
                    .size(cfg.scaled_font(TypographyRole::Caption.spec().size))
                    .color(c.text_secondary),
                row![meta, Space::new().width(Length::Fill), actions].align_y(Alignment::Center),
            ]
            .spacing(4.0)
            .width(Length::Fill),
        ]
        .spacing(spacing::SM)
        .align_y(Alignment::Start),
    )
    .width(Length::Fill)
    .padding(Padding::from(spacing::MD))
    .style(move |_| container::Style {
        background: Some(Background::Color(if pinned {
            with_alpha(c.danger, 0.12)
        } else if entry.read {
            with_alpha(c.background_secondary, 0.55)
        } else {
            with_alpha(c.surface_elevated, 0.92)
        })),
        border: Border {
            color: if pinned {
                with_alpha(c.danger, 0.45)
            } else if !entry.read {
                with_alpha(fg, 0.35)
            } else {
                with_alpha(c.border_subtle, 0.65)
            },
            width: 1.0,
            radius: radius::MEDIUM.into(),
        },
        text_color: Some(c.text_primary),
        ..container::Style::default()
    })
    .into()
}
