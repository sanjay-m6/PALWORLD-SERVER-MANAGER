//! Centralized shell overlays: toast stack, toolbar overflow menu, and background policy menu.

use iced::widget::{button, column, container, mouse_area, opaque, row, text, Space};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding};
use psm_theme::appearance::with_alpha;
use psm_theme::typography::TypographyRole;
use psm_theme::{radius, spacing, MaterialVariant};
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::components::overlays::toast_stack;

use crate::message::Message;
use crate::navigation::ToolbarActionId;
use crate::shell::{metrics, BackgroundPolicy, ShellMessage};
use crate::state::AppState;

/// Bottom-right transient toast stack floating above the `30px` status bar.
pub fn toast_overlay(state: &AppState) -> Element<'_, Message> {
    let stack_el = toast_stack(&state.theme, &state.shell.toasts, |id| {
        Message::Shell(ShellMessage::DismissToast(id))
    });

    container(
        column![
            Space::new().height(Length::Fill),
            row![Space::new().width(Length::Fill), stack_el].width(Length::Fill),
        ]
        .width(Length::Fill)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .padding(Padding {
        top: metrics::TITLE_BAR_HEIGHT + 12.0,
        right: spacing::LG,
        bottom: metrics::STATUS_BAR_HEIGHT + spacing::MD,
        left: spacing::LG,
    })
    .into()
}

/// Compact-mode overflow menu surfacing route toolbar actions.
pub fn toolbar_overflow_overlay(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let cfg_copy = *cfg;
    let actions = state.shell.history.current().descriptor().toolbar_actions;

    let mut menu = column![].spacing(2.0);
    for &action in actions {
        let (label, ic) = match action {
            ToolbarActionId::DashboardRefresh => ("Refresh dashboard", Icon::RefreshCw),
            ToolbarActionId::DashboardPreferences => ("Dashboard layout…", Icon::SlidersHorizontal),
            ToolbarActionId::CreateServer => ("Create / Import Server", Icon::Plus),
            ToolbarActionId::InstallRefresh => ("Refresh installations", Icon::RefreshCw),
            ToolbarActionId::InstallSteamCmdSetup => ("SteamCMD setup", Icon::Terminal),
            ToolbarActionId::InstallRunDiagnostics => ("Run diagnostics", Icon::Shield),
            ToolbarActionId::CycleAppearance => ("Cycle appearance mode", Icon::Palette),
            ToolbarActionId::OpenBackgroundMenu => ("Background policy…", Icon::Layers),
            ToolbarActionId::OpenDataFolder => ("Open data folder", Icon::FolderOpen),
            ToolbarActionId::BackToServers => ("Back to Servers", Icon::ArrowLeft),
        };
        menu = menu.push(menu_row(
            cfg,
            ic,
            label,
            false,
            Message::Shell(ShellMessage::ToolbarAction(action)),
        ));
    }

    dropdown_overlay(
        state,
        container(menu)
            .width(Length::Fixed(220.0))
            .padding(Padding::from(spacing::XS))
            .style(move |_| {
                let mut s = psm_theme::component_styles::surface::material_style(
                    &cfg_copy,
                    MaterialVariant::DropdownGlass,
                );
                s.background = Some(Background::Color(Color {
                    a: 1.0,
                    ..cfg_copy.colors().surface_elevated
                }));
                s
            })
            .into(),
        with_alpha(c.overlay_scrim, 0.0),
    )
}

/// Background artwork policy selector dropdown anchored below the toolbar.
pub fn background_menu_overlay(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let cfg_copy = *cfg;
    let mut menu = column![].spacing(2.0);
    for &policy in BackgroundPolicy::ALL {
        let selected = state.shell.background_policy == policy;
        menu = menu.push(menu_row(
            cfg,
            if selected { Icon::Check } else { Icon::Layers },
            policy.label(),
            selected,
            Message::Shell(ShellMessage::SetBackgroundPolicy(policy)),
        ));
    }

    dropdown_overlay(
        state,
        container(menu)
            .width(Length::Fixed(200.0))
            .padding(Padding::from(spacing::XS))
            .style(move |_| {
                let mut s = psm_theme::component_styles::surface::material_style(
                    &cfg_copy,
                    MaterialVariant::DropdownGlass,
                );
                s.background = Some(Background::Color(Color {
                    a: 1.0,
                    ..cfg_copy.colors().surface_elevated
                }));
                s
            })
            .into(),
        Color::TRANSPARENT,
    )
}

fn dropdown_overlay<'a>(
    state: &AppState,
    card: Element<'a, Message>,
    scrim: Color,
) -> Element<'a, Message> {
    let top_inset = if state.shell.decorations.uses_custom_title_bar() {
        metrics::TITLE_BAR_HEIGHT + metrics::TOOLBAR_HEIGHT + 4.0
    } else {
        metrics::TOOLBAR_HEIGHT + 4.0
    };
    mouse_area(
        container(
            column![
                Space::new().height(Length::Fixed(top_inset)),
                row![Space::new().width(Length::Fill), opaque(card)],
                Space::new().height(Length::Fill),
            ]
            .padding(Padding {
                top: 0.0,
                right: spacing::LG,
                bottom: 0.0,
                left: spacing::LG,
            })
            .width(Length::Fill)
            .height(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(scrim)),
            ..container::Style::default()
        }),
    )
    .on_press(Message::Shell(ShellMessage::CloseOverlays))
    .into()
}

fn menu_row<'a>(
    cfg: &psm_theme::ThemeConfig,
    ic: Icon,
    label: &'static str,
    selected: bool,
    on_press: Message,
) -> Element<'a, Message> {
    let c = cfg.colors();
    let fg = if selected { c.accent } else { c.text_primary };
    button(
        row![
            icon_sized(ic, 14.0, fg),
            text(label)
                .size(cfg.scaled_font(TypographyRole::BodySmall.spec().size))
                .color(fg),
        ]
        .spacing(spacing::SM)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding(Padding::from([7.0, 10.0]))
    .style(move |_, status| button::Style {
        background: Some(Background::Color(if selected {
            with_alpha(c.accent, 0.14)
        } else {
            match status {
                button::Status::Hovered => with_alpha(c.surface_interactive, 0.9),
                _ => Color::TRANSPARENT,
            }
        })),
        border: Border {
            radius: radius::SMALL.into(),
            ..Border::default()
        },
        text_color: fg,
        ..button::Style::default()
    })
    .on_press(on_press)
    .into()
}
