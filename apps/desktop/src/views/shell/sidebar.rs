//! Collapsible frosted-glass navigation sidebar (`232px` expanded / `64px` collapsed).

use iced::widget::{button, column, container, image, row, scrollable, text, tooltip, Space};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding};
use psm_theme::appearance::with_alpha;
use psm_theme::typography::inter;
use psm_theme::{borders, radius, spacing, MaterialVariant, ThemeConfig};
use psm_ui::assets::{icon_sized, Icon};

use crate::main_logo_handle;
use crate::message::Message;
use crate::navigation::{NavGroup, Route, ServerSection};
use crate::shell::routing::truncate_label;
use crate::shell::{metrics, ShellMessage};
use crate::state::AppState;

pub fn view(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let shell = &state.shell;
    let width = shell.animations.sidebar_width();
    let label_alpha = shell.animations.sidebar_label_opacity();
    let compact = shell.sidebar.effective_collapsed(shell.breakpoint) || width < 130.0;
    let active_route = shell.history.current();

    // Header: avoid duplicating logo/title when custom title bar already renders identity.
    let collapse_tip = if compact {
        "Expand sidebar (Ctrl+B)"
    } else {
        "Collapse sidebar (Ctrl+B)"
    };
    let toggle_btn = collapse_button(cfg, compact, collapse_tip);

    let header: Element<'_, Message> = if compact {
        container(toggle_btn)
            .width(Length::Fill)
            .align_x(Alignment::Center)
            .padding(Padding::from([spacing::XS, 0.0]))
            .into()
    } else if !shell.decorations.uses_custom_title_bar() {
        row![
            image(main_logo_handle()).width(24).height(24),
            text("Palworld")
                .font(inter(iced::font::Weight::Semibold))
                .size(cfg.scaled_font(14.0))
                .color(c.text_primary)
                .width(Length::Fill),
            toggle_btn,
        ]
        .spacing(spacing::SM)
        .align_y(Alignment::Center)
        .padding(Padding::from([spacing::XS, spacing::XS]))
        .into()
    } else {
        row![
            text("NAVIGATION")
                .font(inter(iced::font::Weight::Semibold))
                .size(cfg.scaled_font(10.0))
                .color(with_alpha(c.text_muted, label_alpha))
                .width(Length::Fill),
            toggle_btn,
        ]
        .spacing(spacing::XS)
        .align_y(Alignment::Center)
        .padding(Padding::from([spacing::XS, spacing::SM]))
        .into()
    };

    let mut scroll_col = column![]
        .spacing(spacing::MD)
        .padding(Padding {
            top: 0.0,
            right: if compact { 0.0 } else { 8.0 },
            bottom: 0.0,
            left: 0.0,
        })
        .width(Length::Fill);

    scroll_col = scroll_col.push(nav_group(
        cfg,
        NavGroup::Workspace.label(),
        Route::WORKSPACE,
        active_route,
        compact,
        label_alpha,
    ));

    // Contextual server navigation when viewing a specific server.
    if let Route::ServerDetail { server_id, section } = active_route {
        let srv_name = state
            .servers
            .iter()
            .find(|s| s.id == server_id)
            .map(|s| s.name.as_str())
            .unwrap_or("Selected Server");
        let mut ctx_col = column![].spacing(4.0).width(Length::Fill);
        if !compact {
            let truncated = truncate_label(srv_name, 22);
            let label_el = text(truncated)
                .font(inter(iced::font::Weight::Semibold))
                .size(cfg.scaled_font(10.0))
                .wrapping(iced::widget::text::Wrapping::None)
                .color(with_alpha(c.accent, label_alpha));
            let header_el: Element<'_, Message> = if srv_name.chars().count() > 22 {
                let cfg_tip = *cfg;
                tooltip(
                    label_el,
                    container(
                        text(srv_name)
                            .size(cfg.scaled_font(11.0))
                            .color(c.text_primary),
                    )
                    .padding(Padding::from([4.0, 8.0]))
                    .style(move |_| {
                        psm_theme::component_styles::surface::material_style(
                            &cfg_tip,
                            MaterialVariant::TooltipSurface,
                        )
                    }),
                    tooltip::Position::Right,
                )
                .into()
            } else {
                label_el.into()
            };
            ctx_col = ctx_col.push(container(header_el).padding(Padding::from([0.0, spacing::SM])));
        }
        for &sec in ServerSection::ALL {
            let route = Route::ServerDetail {
                server_id,
                section: sec,
            };
            ctx_col = ctx_col.push(nav_item(
                cfg,
                sec.icon(),
                sec.label(),
                section == sec,
                sec.availability().is_unavailable(),
                compact,
                label_alpha,
                route,
            ));
        }
        scroll_col = scroll_col.push(ctx_col);
    }

    scroll_col = scroll_col.push(nav_group(
        cfg,
        NavGroup::Management.label(),
        Route::MANAGEMENT,
        active_route,
        compact,
        label_alpha,
    ));
    scroll_col = scroll_col.push(nav_group(
        cfg,
        NavGroup::Community.label(),
        Route::COMMUNITY,
        active_route,
        compact,
        label_alpha,
    ));
    scroll_col = scroll_col.push(nav_group(
        cfg,
        NavGroup::System.label(),
        Route::SYSTEM,
        active_route,
        compact,
        label_alpha,
    ));

    // Bottom pinned items (Settings, Help, About).
    let mut bottom_col = column![
        container(Space::new().width(Length::Fill).height(Length::Fixed(1.0))).style(move |_| {
            container::Style {
                background: Some(Background::Color(with_alpha(c.border_subtle, 0.7))),
                ..container::Style::default()
            }
        }),
        Space::new().height(spacing::XS),
    ]
    .spacing(4.0)
    .width(Length::Fill);

    for &route in Route::BOTTOM {
        let desc = route.descriptor();
        bottom_col = bottom_col.push(nav_item(
            cfg,
            desc.icon,
            desc.label,
            active_route == route,
            desc.availability.is_unavailable(),
            compact,
            label_alpha,
            route,
        ));
    }

    let sidebar_content = column![
        header,
        Space::new().height(spacing::XS),
        scrollable(scroll_col).height(Length::Fill),
        Space::new().height(spacing::XS),
        bottom_col,
    ]
    .spacing(spacing::XS)
    .width(Length::Fill)
    .height(Length::Fill);

    let cfg_copy = *cfg;
    let pad_x = if compact { 8.0 } else { spacing::MD };
    container(sidebar_content)
        .width(Length::Fixed(width.round()))
        .height(Length::Fill)
        .padding(Padding::from([spacing::MD, pad_x]))
        .style(move |_| {
            let mut s = psm_theme::component_styles::surface::material_style(
                &cfg_copy,
                MaterialVariant::SidebarGlass,
            );
            s.border = Border {
                color: with_alpha(c.border_subtle, 0.8),
                width: 0.0,
                radius: 0.0.into(),
            };
            s.shadow = iced::Shadow::default();
            s
        })
        .into()
}

fn nav_group<'a>(
    cfg: &ThemeConfig,
    heading: &'static str,
    routes: &'static [Route],
    active_route: Route,
    compact: bool,
    label_alpha: f32,
) -> Element<'a, Message> {
    let c = cfg.colors();
    let mut col = column![].spacing(4.0).width(Length::Fill);

    if !compact {
        col = col.push(
            container(
                text(heading)
                    .font(inter(iced::font::Weight::Semibold))
                    .size(cfg.scaled_font(10.0))
                    .color(with_alpha(c.text_muted, label_alpha)),
            )
            .padding(Padding::from([2.0, spacing::SM])),
        );
    }

    for &route in routes {
        let desc = route.descriptor();
        let selected = active_route == route;
        col = col.push(nav_item(
            cfg,
            desc.icon,
            desc.label,
            selected,
            desc.availability.is_unavailable(),
            compact,
            label_alpha,
            route,
        ));
    }
    col.into()
}

#[allow(clippy::too_many_arguments)]
fn nav_item<'a>(
    cfg: &ThemeConfig,
    ic: Icon,
    label: &'static str,
    selected: bool,
    unavailable: bool,
    compact: bool,
    label_alpha: f32,
    route: Route,
) -> Element<'a, Message> {
    let c = cfg.colors();
    let icon_color = if selected {
        c.accent
    } else if unavailable {
        c.text_muted
    } else {
        c.text_secondary
    };
    let text_color = if selected {
        c.text_primary
    } else if unavailable {
        c.text_muted
    } else {
        c.text_secondary
    };

    let indicator = container(
        Space::new()
            .width(Length::Fixed(3.0))
            .height(Length::Fixed(18.0)),
    )
    .style(move |_| container::Style {
        background: Some(Background::Color(if selected {
            c.accent
        } else {
            Color::TRANSPARENT
        })),
        border: Border {
            radius: radius::PILL.into(),
            ..Border::default()
        },
        ..container::Style::default()
    });

    let inner: Element<'_, Message> = if compact {
        row![
            indicator,
            container(icon_sized(ic, metrics::SIDEBAR_ICON_SIZE, icon_color))
                .width(Length::Fill)
                .align_x(Alignment::Center)
                .align_y(Alignment::Center),
        ]
        .spacing(0.0)
        .align_y(Alignment::Center)
        .height(Length::Fixed(metrics::SIDEBAR_ITEM_HEIGHT))
        .into()
    } else {
        let mut r = row![
            indicator,
            icon_sized(ic, metrics::SIDEBAR_ICON_SIZE, icon_color),
            text(label)
                .font(inter(if selected {
                    iced::font::Weight::Medium
                } else {
                    iced::font::Weight::Normal
                }))
                .size(cfg.scaled_font(13.0))
                .color(with_alpha(text_color, label_alpha))
                .width(Length::Fill),
        ]
        .spacing(10.0)
        .align_y(Alignment::Center)
        .height(Length::Fixed(metrics::SIDEBAR_ITEM_HEIGHT));

        if unavailable && label_alpha > 0.4 {
            r = r.push(icon_sized(
                Icon::Clock,
                12.0,
                with_alpha(c.text_muted, label_alpha * 0.7),
            ));
        }
        r.into()
    };

    let btn = button(inner)
        .width(Length::Fill)
        .padding(Padding::from([0.0, if compact { 4.0 } else { 8.0 }]))
        .style(move |_, status| {
            let (bg, border_color) = if selected {
                (
                    with_alpha(c.accent, if c.is_dark() { 0.14 } else { 0.16 }),
                    with_alpha(c.accent, 0.28),
                )
            } else {
                match status {
                    button::Status::Hovered => (
                        with_alpha(c.surface_interactive, 0.85),
                        with_alpha(c.border_default, 0.25),
                    ),
                    button::Status::Pressed => (
                        with_alpha(c.surface_elevated, 0.9),
                        with_alpha(c.border_default, 0.35),
                    ),
                    _ => (Color::TRANSPARENT, Color::TRANSPARENT),
                }
            };
            button::Style {
                background: Some(Background::Color(bg)),
                text_color,
                border: Border {
                    color: border_color,
                    width: borders::HAIRLINE,
                    radius: radius::MEDIUM.into(),
                },
                snap: true,
                ..button::Style::default()
            }
        })
        .on_press(Message::Shell(ShellMessage::Navigate(route)));

    if compact {
        let cfg_tip = *cfg;
        let tip_text = if unavailable {
            format!("{label} (Upcoming)")
        } else {
            label.to_string()
        };
        tooltip(
            btn,
            container(
                text(tip_text)
                    .size(cfg.scaled_font(12.0))
                    .color(c.text_primary),
            )
            .padding(Padding::from([5.0, 9.0]))
            .style(move |_| {
                psm_theme::component_styles::surface::material_style(
                    &cfg_tip,
                    MaterialVariant::TooltipSurface,
                )
            }),
            tooltip::Position::Right,
        )
        .into()
    } else {
        btn.into()
    }
}

fn collapse_button<'a>(
    cfg: &ThemeConfig,
    compact: bool,
    tip: &'static str,
) -> Element<'a, Message> {
    let c = cfg.colors();
    let cfg_tip = *cfg;
    let btn = button(
        container(icon_sized(
            if compact {
                Icon::ChevronRight
            } else {
                Icon::PanelLeft
            },
            16.0,
            c.text_secondary,
        ))
        .width(Length::Fixed(30.0))
        .height(Length::Fixed(30.0))
        .align_x(Alignment::Center)
        .align_y(Alignment::Center),
    )
    .padding(0)
    .style(move |_, status| button::Style {
        background: Some(Background::Color(match status {
            button::Status::Hovered => with_alpha(c.surface_interactive, 0.85),
            button::Status::Pressed => c.surface_elevated,
            _ => Color::TRANSPARENT,
        })),
        border: Border {
            radius: radius::SMALL.into(),
            ..Border::default()
        },
        text_color: c.text_secondary,
        ..button::Style::default()
    })
    .on_press(Message::Shell(ShellMessage::ToggleSidebar));

    tooltip(
        btn,
        container(text(tip).size(cfg.scaled_font(11.0)).color(c.text_primary))
            .padding(Padding::from([5.0, 8.0]))
            .style(move |_| {
                psm_theme::component_styles::surface::material_style(
                    &cfg_tip,
                    MaterialVariant::TooltipSurface,
                )
            }),
        tooltip::Position::Right,
    )
    .into()
}
