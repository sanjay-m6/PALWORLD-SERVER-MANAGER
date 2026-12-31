//! Custom frameless `44px` application title bar with native window controls.

use iced::widget::{button, container, image, mouse_area, row, text, tooltip, Space};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding};
use psm_platform::WindowPresentationState;
use psm_theme::appearance::with_alpha;
use psm_theme::typography::{inter, jetbrains_mono};
use psm_theme::{radius, spacing, MaterialVariant, ThemeConfig};
use psm_ui::assets::{icon_sized, Icon};

use crate::main_logo_handle;
use crate::message::Message;
use crate::shell::{metrics, OverlayKind, ShellMessage};
use crate::state::AppState;

const CLOSE_HOVER_BG: Color = Color {
    r: 0.91,
    g: 0.067,
    b: 0.137,
    a: 1.0,
};
const CLOSE_PRESSED_BG: Color = Color {
    r: 0.78,
    g: 0.055,
    b: 0.115,
    a: 1.0,
};

pub fn view(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let shell = &state.shell;
    let focused = shell.window_focused;
    let maximized = shell.window_presentation == WindowPresentationState::Maximized;
    let title_fg = if focused {
        c.text_primary
    } else {
        c.text_muted
    };

    // Left: app icon + title + restrained preview/safe-mode pill.
    let mut left = row![
        image(main_logo_handle()).width(22).height(22),
        text("Palworld Server Manager")
            .font(inter(iced::font::Weight::Semibold))
            .size(cfg.scaled_font(14.0))
            .color(title_fg),
    ]
    .spacing(spacing::SM)
    .align_y(Alignment::Center);

    if state.app_version.contains("alpha") || state.app_version.contains("beta") {
        left = left.push(
            container(
                text("ALPHA")
                    .font(jetbrains_mono(iced::font::Weight::Medium))
                    .size(cfg.scaled_font(9.0))
                    .color(if focused { c.accent } else { c.text_muted }),
            )
            .padding(Padding::from([2.0, 6.0]))
            .style(move |_| container::Style {
                background: Some(Background::Color(with_alpha(c.accent, 0.14))),
                border: Border {
                    color: with_alpha(c.accent, 0.35),
                    width: 1.0,
                    radius: radius::PILL.into(),
                },
                ..container::Style::default()
            }),
        );
    }

    if state.safe_mode {
        left = left.push(
            container(
                text("Safe Mode")
                    .font(inter(iced::font::Weight::Medium))
                    .size(cfg.scaled_font(10.0))
                    .color(c.warning),
            )
            .padding(Padding::from([2.0, 7.0]))
            .style(move |_| container::Style {
                background: Some(Background::Color(with_alpha(c.warning, 0.15))),
                border: Border {
                    color: with_alpha(c.warning, 0.45),
                    width: 1.0,
                    radius: radius::PILL.into(),
                },
                ..container::Style::default()
            }),
        );
    }

    let drag_left = mouse_area(
        container(left)
            .padding(Padding {
                top: 0.0,
                right: spacing::MD,
                bottom: 0.0,
                left: spacing::MD,
            })
            .height(Length::Fill)
            .align_y(Alignment::Center),
    )
    .on_press(Message::Shell(ShellMessage::TitleBarDrag))
    .on_double_click(Message::Shell(ShellMessage::TitleBarDoubleClick))
    .on_right_press(Message::Shell(ShellMessage::ShowSystemMenu));

    // Center: draggable space, plus compact search trigger ONLY when not duplicated in toolbar.
    let center_inner: Element<'_, Message> =
        if shell.search_in_title_bar(cfg.a11y.clamped_text_scale()) {
            let search_btn = button(
                row![
                    icon_sized(Icon::Search, 14.0, c.text_muted),
                    text("Search commands, routes, servers...")
                        .font(inter(iced::font::Weight::Normal))
                        .size(cfg.scaled_font(12.0))
                        .wrapping(iced::widget::text::Wrapping::None)
                        .color(c.text_muted)
                        .width(Length::Fill),
                    container(
                        text("Ctrl+K")
                            .font(jetbrains_mono(iced::font::Weight::Normal))
                            .size(cfg.scaled_font(10.0))
                            .color(c.text_secondary),
                    )
                    .padding(Padding::from([1.0, 5.0]))
                    .style(move |_| container::Style {
                        background: Some(Background::Color(with_alpha(c.surface_elevated, 0.8))),
                        border: Border {
                            color: with_alpha(c.border_default, 0.4),
                            width: 1.0,
                            radius: radius::EXTRA_SMALL.into(),
                        },
                        ..container::Style::default()
                    }),
                ]
                .spacing(spacing::SM)
                .align_y(Alignment::Center),
            )
            .width(Length::Fixed(320.0))
            .height(Length::Fixed(28.0))
            .padding(Padding::from([0.0, 10.0]))
            .style(move |_, status| button::Style {
                background: Some(Background::Color(match status {
                    button::Status::Hovered => with_alpha(c.surface_interactive, 0.9),
                    button::Status::Pressed => with_alpha(c.surface_selected, 0.9),
                    _ => with_alpha(c.background_secondary, 0.72),
                })),
                border: Border {
                    color: match status {
                        button::Status::Hovered => with_alpha(c.accent, 0.5),
                        _ => with_alpha(c.border_default, 0.4),
                    },
                    width: 1.0,
                    radius: radius::MEDIUM.into(),
                },
                text_color: c.text_secondary,
                ..button::Style::default()
            })
            .on_press(Message::Shell(ShellMessage::OpenCommandPalette));

            row![
                mouse_area(Space::new().width(Length::Fill).height(Length::Fill))
                    .on_press(Message::Shell(ShellMessage::TitleBarDrag))
                    .on_double_click(Message::Shell(ShellMessage::TitleBarDoubleClick))
                    .on_right_press(Message::Shell(ShellMessage::ShowSystemMenu)),
                container(search_btn)
                    .height(Length::Fill)
                    .align_y(Alignment::Center),
                mouse_area(Space::new().width(Length::Fill).height(Length::Fill))
                    .on_press(Message::Shell(ShellMessage::TitleBarDrag))
                    .on_double_click(Message::Shell(ShellMessage::TitleBarDoubleClick))
                    .on_right_press(Message::Shell(ShellMessage::ShowSystemMenu)),
            ]
            .width(Length::Fill)
            .height(Length::Fill)
            .align_y(Alignment::Center)
            .into()
        } else {
            mouse_area(Space::new().width(Length::Fill).height(Length::Fill))
                .on_press(Message::Shell(ShellMessage::TitleBarDrag))
                .on_double_click(Message::Shell(ShellMessage::TitleBarDoubleClick))
                .on_right_press(Message::Shell(ShellMessage::ShowSystemMenu))
                .into()
        };

    // Right: active job chip (if any) + notification bell + minimize/max/close.
    let mut right = row![]
        .spacing(0.0)
        .align_y(Alignment::Center)
        .height(Length::Fill);

    if let Some(ref job) = shell.active_job_summary {
        right = right.push(
            container(
                row![
                    icon_sized(Icon::LoaderCircle, 12.0, c.accent),
                    text(job)
                        .size(cfg.scaled_font(11.0))
                        .color(c.text_secondary),
                ]
                .spacing(5.0)
                .align_y(Alignment::Center),
            )
            .padding(Padding::from([3.0, 8.0]))
            .style(move |_| container::Style {
                background: Some(Background::Color(with_alpha(c.accent, 0.14))),
                border: Border {
                    color: with_alpha(c.accent, 0.3),
                    width: 1.0,
                    radius: radius::PILL.into(),
                },
                ..container::Style::default()
            }),
        );
        right = right.push(Space::new().width(spacing::XS));
    }

    let unread = shell.notifications.unread_count();
    let bell_active = shell.active_overlay == OverlayKind::NotificationCenter;
    let has_critical = shell.notifications.has_unread_critical();
    right = right.push(bell_button(cfg, unread, has_critical, bell_active, focused));
    right = right.push(Space::new().width(spacing::XS));

    right = right.push(win_control_btn(
        cfg,
        Icon::Minus,
        "Minimize",
        false,
        focused,
        Message::Shell(ShellMessage::WindowMinimize),
    ));
    right = right.push(win_control_btn(
        cfg,
        if maximized { Icon::Copy } else { Icon::Square },
        if maximized { "Restore" } else { "Maximize" },
        false,
        focused,
        Message::Shell(ShellMessage::WindowToggleMaximize),
    ));
    right = right.push(win_control_btn(
        cfg,
        Icon::X,
        "Close",
        true,
        focused,
        Message::Shell(ShellMessage::WindowClose),
    ));

    let bar_row = row![drag_left, center_inner, right]
        .width(Length::Fill)
        .height(Length::Fixed(metrics::TITLE_BAR_HEIGHT))
        .align_y(Alignment::Center);

    let cfg_copy = *cfg;
    container(bar_row)
        .width(Length::Fill)
        .height(Length::Fixed(metrics::TITLE_BAR_HEIGHT))
        .style(move |_| {
            let mut s = psm_theme::component_styles::surface::material_style(
                &cfg_copy,
                MaterialVariant::ToolbarGlass,
            );
            s.border = Border {
                color: with_alpha(c.border_subtle, if focused { 0.85 } else { 0.45 }),
                width: 0.0,
                radius: 0.0.into(),
            };
            s.shadow = iced::Shadow::default();
            s
        })
        .into()
}

fn bell_button<'a>(
    cfg: &ThemeConfig,
    unread: usize,
    has_critical: bool,
    selected: bool,
    focused: bool,
) -> Element<'a, Message> {
    let c = cfg.colors();
    let cfg_tip = *cfg;
    let icon_color = if selected {
        c.accent
    } else if has_critical {
        c.danger
    } else if focused {
        c.text_secondary
    } else {
        c.text_muted
    };

    let mut content = row![icon_sized(Icon::Bell, 15.0, icon_color)]
        .spacing(4.0)
        .align_y(Alignment::Center);
    if unread > 0 {
        let badge_bg = if has_critical { c.danger } else { c.accent };
        let badge_fg = if has_critical {
            Color::WHITE
        } else {
            c.accent_foreground
        };
        let label = if unread > 99 {
            "99+".to_string()
        } else {
            unread.to_string()
        };
        content = content.push(
            container(
                text(label)
                    .font(inter(iced::font::Weight::Semibold))
                    .size(cfg.scaled_font(9.0))
                    .color(badge_fg),
            )
            .padding(Padding::from([1.0, 4.0]))
            .style(move |_| container::Style {
                background: Some(Background::Color(badge_bg)),
                border: Border {
                    radius: radius::PILL.into(),
                    ..Border::default()
                },
                ..container::Style::default()
            }),
        );
    }

    let btn = button(
        container(content)
            .height(Length::Fixed(30.0))
            .align_y(Alignment::Center)
            .align_x(Alignment::Center),
    )
    .padding(Padding::from([0.0, 8.0]))
    .style(move |_, status| button::Style {
        background: Some(Background::Color(if selected {
            c.surface_selected
        } else {
            match status {
                button::Status::Hovered => with_alpha(c.surface_interactive, 0.9),
                button::Status::Pressed => c.surface_elevated,
                _ => Color::TRANSPARENT,
            }
        })),
        border: Border {
            color: if selected {
                with_alpha(c.accent, 0.45)
            } else {
                Color::TRANSPARENT
            },
            width: 1.0,
            radius: radius::SMALL.into(),
        },
        text_color: icon_color,
        ..button::Style::default()
    })
    .on_press(Message::Shell(ShellMessage::ToggleNotificationCenter));

    tooltip(
        btn,
        container(
            text("Notifications (Ctrl+Shift+N)")
                .size(cfg.scaled_font(11.0))
                .color(c.text_primary),
        )
        .padding(Padding::from([5.0, 8.0]))
        .style(move |_| {
            psm_theme::component_styles::surface::material_style(
                &cfg_tip,
                MaterialVariant::TooltipSurface,
            )
        }),
        tooltip::Position::Bottom,
    )
    .into()
}

fn win_control_btn<'a>(
    cfg: &ThemeConfig,
    ic: Icon,
    tip: &'static str,
    is_close: bool,
    focused: bool,
    on_press: Message,
) -> Element<'a, Message> {
    let c = cfg.colors();
    let cfg_tip = *cfg;
    let base_fg = if focused {
        c.text_secondary
    } else {
        c.text_muted
    };

    let btn = button(
        container(icon_sized(
            ic,
            if ic == Icon::Square { 11.5 } else { 14.0 },
            base_fg,
        ))
        .width(Length::Fixed(metrics::WINDOW_CONTROL_WIDTH))
        .height(Length::Fixed(metrics::TITLE_BAR_HEIGHT))
        .align_x(Alignment::Center)
        .align_y(Alignment::Center),
    )
    .padding(0)
    .style(move |_, status| {
        let bg = if is_close {
            match status {
                button::Status::Hovered => CLOSE_HOVER_BG,
                button::Status::Pressed => CLOSE_PRESSED_BG,
                _ => Color::TRANSPARENT,
            }
        } else {
            match status {
                button::Status::Hovered => with_alpha(c.surface_interactive, 0.92),
                button::Status::Pressed => c.surface_elevated,
                _ => Color::TRANSPARENT,
            }
        };
        let fg = if is_close && matches!(status, button::Status::Hovered | button::Status::Pressed)
        {
            Color::WHITE
        } else if matches!(status, button::Status::Hovered) {
            c.text_primary
        } else {
            base_fg
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: fg,
            border: Border::default(),
            snap: true,
            ..button::Style::default()
        }
    })
    .on_press(on_press);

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
        tooltip::Position::Bottom,
    )
    .into()
}
