//! Modular Phase 4 shell view components.

pub mod breadcrumbs;
pub mod command_palette;
pub mod notification_center;
pub mod overlays;
pub mod sidebar;
pub mod status_bar;
pub mod title_bar;
pub mod toolbar;
pub mod unavailable;
pub mod workspace;

use iced::widget::{column, container, image, mouse_area, row, scrollable, stack, Space};
use iced::{
    mouse, window::Direction, Background, Border, Color, ContentFit, Element, Length, Padding,
};
use psm_platform::WindowPresentationState;
use psm_theme::appearance::with_alpha;
use psm_theme::component_styles::notification::FeedbackTone;
use psm_theme::radius;
use psm_ui::components::overlays::inline_alert;
use psm_ui::responsive::Breakpoint;

use crate::message::Message;
use crate::shell::{metrics, OverlayKind, ShellMessage};
use crate::state::AppState;

/// Renders the complete production application shell wrapping the active typed route.
pub fn view(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let shell = &state.shell;

    let mut shell_col = column![].width(Length::Fill).height(Length::Fill);

    if shell.decorations.uses_custom_title_bar() {
        shell_col = shell_col.push(title_bar::view(state));
        shell_col = shell_col.push(h_divider(with_alpha(c.border_subtle, 0.9)));
    }

    let bp = shell.breakpoint;
    let content_pad = bp.page_padding();

    let is_wizard = shell.history.current() == crate::navigation::Route::CreateServer;
    let mut page_col = column![]
        .spacing(psm_theme::spacing::LG)
        .width(Length::Fill);
    if is_wizard {
        page_col = page_col.height(Length::Fill);
    }
    if let Some(ref notice) = shell.notice {
        let tone = if notice.is_warning {
            FeedbackTone::Warning
        } else {
            FeedbackTone::Info
        };
        page_col = page_col.push(inline_alert(
            cfg,
            tone,
            if notice.is_warning {
                "Notice"
            } else {
                "Information"
            },
            &notice.message,
            Some(("Dismiss", Message::Shell(ShellMessage::ClearNotice))),
        ));
    }
    page_col = page_col.push(workspace::active_route_view(state));

    let max_w = if bp == Breakpoint::ExtraWide {
        metrics::MAX_CONTENT_WIDTH_EXTRAWIDE
    } else {
        f32::INFINITY
    };

    let mut inner_content = container(page_col)
        .width(Length::Fill)
        .max_width(max_w)
        .padding(Padding::from(content_pad));
    if is_wizard {
        inner_content = inner_content.height(Length::Fill);
    }

    let scrollable_page: Element<'_, Message> = if is_wizard {
        // The wizard owns its inner scroll regions so the persistent 68px footer
        // remains pinned and reachable at 1024x640.
        container(inner_content)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(iced::Alignment::Start)
            .into()
    } else {
        scrollable(
            container(inner_content)
                .width(Length::Fill)
                .align_x(iced::Alignment::Start),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    };

    // Subtle right/bottom workspace surface separating content from the outer glass frame.
    let route_fade = 1.0 - shell.animations.route_opacity();
    let workspace_surface: Element<'_, Message> = if route_fade > 0.005 {
        let fade_scrim = Color {
            a: (route_fade * 0.65).clamp(0.0, 0.35),
            ..c.background
        };
        stack![
            container(scrollable_page)
                .width(Length::Fill)
                .height(Length::Fill)
                .style(move |_| container::Style {
                    background: Some(Background::Color(
                        if cfg.effective_mode().is_glass() && !cfg.a11y.reduced_transparency {
                            with_alpha(c.background, 0.34)
                        } else {
                            c.background
                        },
                    )),
                    ..container::Style::default()
                }),
            container(Space::new())
                .width(Length::Fill)
                .height(Length::Fill)
                .style(move |_| container::Style {
                    background: Some(Background::Color(fade_scrim)),
                    ..container::Style::default()
                }),
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    } else {
        container(scrollable_page)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| container::Style {
                background: Some(Background::Color(
                    if cfg.effective_mode().is_glass() && !cfg.a11y.reduced_transparency {
                        with_alpha(c.background, 0.34)
                    } else {
                        c.background
                    },
                )),
                ..container::Style::default()
            })
            .into()
    };

    let right_area = column![
        toolbar::view(state),
        h_divider(with_alpha(c.border_subtle, 0.72)),
        workspace_surface,
    ]
    .width(Length::Fill)
    .height(Length::Fill);

    let middle_row = row![
        sidebar::view(state),
        v_divider(with_alpha(c.border_subtle, 0.85)),
        right_area,
    ]
    .width(Length::Fill)
    .height(Length::Fill);

    shell_col = shell_col.push(middle_row);
    shell_col = shell_col.push(h_divider(with_alpha(c.border_subtle, 0.9)));
    shell_col = shell_col.push(status_bar::view(state));

    let outer_border_radius = if shell.decorations.uses_custom_title_bar()
        && shell.window_presentation != WindowPresentationState::Maximized
        && !cfg!(target_os = "windows")
    {
        radius::EXTRA_LARGE
    } else {
        0.0
    };

    let framed_fg = container(shell_col)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::Style {
            border: if shell.decorations.uses_custom_title_bar()
                && shell.window_presentation != WindowPresentationState::Maximized
            {
                Border {
                    color: if cfg.a11y.high_contrast {
                        c.border_strong
                    } else {
                        with_alpha(c.border_default, 0.45)
                    },
                    width: 1.0,
                    radius: outer_border_radius.into(),
                }
            } else {
                Border::default()
            },
            ..container::Style::default()
        });

    let mut layers: Vec<Element<'_, Message>> = Vec::with_capacity(6);

    // Layer 0: Background artwork / scrim or honest opaque fallback.
    let bg_policy = shell.effective_background_policy(cfg);
    if let (Some(scrim_alpha), Some(handle)) =
        (bg_policy.scrim_alpha(c.is_dark()), state.backdrop.as_ref())
    {
        layers.push(
            image(handle.clone())
                .width(Length::Fill)
                .height(Length::Fill)
                .content_fit(ContentFit::Cover)
                .into(),
        );
        let tint = Color {
            a: scrim_alpha,
            ..c.background
        };
        layers.push(
            container(Space::new())
                .width(Length::Fill)
                .height(Length::Fill)
                .style(move |_| container::Style {
                    background: Some(Background::Color(tint)),
                    ..container::Style::default()
                })
                .into(),
        );
    } else {
        layers.push(
            container(Space::new())
                .width(Length::Fill)
                .height(Length::Fill)
                .style(move |_| container::Style {
                    background: Some(Background::Color(c.background)),
                    ..container::Style::default()
                })
                .into(),
        );
    }

    // Layer 1: Main chrome & workspace.
    layers.push(framed_fg.into());

    // Layer 2: Non-blocking toast stack anchored above the bottom status bar.
    if !shell.toasts.is_empty() {
        layers.push(overlays::toast_overlay(state));
    }

    // Layer 3: Centralized active overlay (command palette, notification drawer, menus).
    match shell.active_overlay {
        OverlayKind::None => {}
        OverlayKind::CommandPalette => layers.push(command_palette::view(state)),
        OverlayKind::NotificationCenter => layers.push(notification_center::view(state)),
        OverlayKind::ToolbarOverflow => layers.push(overlays::toolbar_overflow_overlay(state)),
        OverlayKind::BackgroundMenu => layers.push(overlays::background_menu_overlay(state)),
    }

    // Layer 3b: Dashboard modal/popover/context-menu overlay (solid elevated fill).
    if shell.history.current() == crate::navigation::Route::Dashboard {
        if let Some(dash_overlay) = crate::views::dashboard::overlays::view(state) {
            layers.push(dash_overlay);
        }
    }

    // Layer 3c: Wizard discard / method-switch / preset-overwrite confirmation overlay.
    if shell.history.current() == crate::navigation::Route::CreateServer {
        if let Some(wiz_overlay) = crate::views::server_wizard::overlay(state) {
            layers.push(wiz_overlay);
        }
    }

    // Layer 3d: Installation manager confirmation & active-install exit modal (solid elevated fill).
    if shell.history.current() == crate::navigation::Route::Installations
        || state.installations.active_exit_modal
    {
        if let Some(inst_overlay) = crate::views::installations::overlay(state) {
            layers.push(inst_overlay);
        }
    }

    // Layer 4: Frameless resize handles (disabled when maximized or native-decorated).
    if shell.decorations.uses_custom_title_bar()
        && shell.window_presentation != WindowPresentationState::Maximized
        && shell.capabilities.edge_resize_supported
    {
        layers.push(resize_handles());
    }

    stack(layers)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn h_divider<'a>(color: Color) -> Element<'a, Message> {
    container(Space::new().width(Length::Fill).height(Length::Fixed(1.0)))
        .style(move |_| container::Style {
            background: Some(Background::Color(color)),
            ..container::Style::default()
        })
        .into()
}

fn v_divider<'a>(color: Color) -> Element<'a, Message> {
    container(Space::new().width(Length::Fixed(1.0)).height(Length::Fill))
        .style(move |_| container::Style {
            background: Some(Background::Color(color)),
            ..container::Style::default()
        })
        .into()
}

fn resize_handles<'a>() -> Element<'a, Message> {
    let e = metrics::RESIZE_EDGE_THICKNESS;
    let c = 10.0_f32;

    let handle = |w: Length, h: Length, dir: Direction, cursor: mouse::Interaction| {
        mouse_area(Space::new().width(w).height(h))
            .interaction(cursor)
            .on_press(Message::Shell(ShellMessage::StartResize(dir)))
    };

    let top = row![
        handle(
            Length::Fixed(c),
            Length::Fixed(e),
            Direction::NorthWest,
            mouse::Interaction::ResizingDiagonallyDown,
        ),
        handle(
            Length::Fill,
            Length::Fixed(e),
            Direction::North,
            mouse::Interaction::ResizingVertically,
        ),
        handle(
            Length::Fixed(c),
            Length::Fixed(e),
            Direction::NorthEast,
            mouse::Interaction::ResizingDiagonallyUp,
        ),
    ]
    .width(Length::Fill);

    let middle = row![
        handle(
            Length::Fixed(e),
            Length::Fill,
            Direction::West,
            mouse::Interaction::ResizingHorizontally,
        ),
        Space::new().width(Length::Fill).height(Length::Fill),
        handle(
            Length::Fixed(e),
            Length::Fill,
            Direction::East,
            mouse::Interaction::ResizingHorizontally,
        ),
    ]
    .width(Length::Fill)
    .height(Length::Fill);

    let bottom = row![
        handle(
            Length::Fixed(c),
            Length::Fixed(e),
            Direction::SouthWest,
            mouse::Interaction::ResizingDiagonallyUp,
        ),
        handle(
            Length::Fill,
            Length::Fixed(e),
            Direction::South,
            mouse::Interaction::ResizingVertically,
        ),
        handle(
            Length::Fixed(c),
            Length::Fixed(e),
            Direction::SouthEast,
            mouse::Interaction::ResizingDiagonallyDown,
        ),
    ]
    .width(Length::Fill);

    column![top, middle, bottom]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
