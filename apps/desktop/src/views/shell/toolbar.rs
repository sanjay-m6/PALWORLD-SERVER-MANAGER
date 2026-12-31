//! Global `52px` workspace toolbar with history controls, breadcrumbs, and route actions.

use iced::widget::{column, container, row, text, Space};
use iced::{Alignment, Border, Element, Length, Padding};
use psm_theme::appearance::with_alpha;
use psm_theme::component_styles::button::ButtonVariant;
use psm_theme::typography::{inter, TypographyRole};
use psm_theme::{spacing, MaterialVariant, ThemeConfig};
use psm_ui::assets::Icon;
use psm_ui::components::buttons::{icon_button, ui_button, ButtonProps, ButtonSize};
use psm_ui::responsive::Breakpoint;

use crate::message::Message;
use crate::navigation::ToolbarActionId;
use crate::shell::{metrics, ShellMessage};
use crate::state::AppState;
use crate::views::shell::breadcrumbs;

pub fn view(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let shell = &state.shell;
    let route = shell.history.current();
    let desc = route.descriptor();
    let is_compact = shell.breakpoint == Breakpoint::Compact;

    let back_msg = shell
        .history
        .can_go_back()
        .then_some(Message::Shell(ShellMessage::NavigateBack));
    let fwd_msg = shell
        .history
        .can_go_forward()
        .then_some(Message::Shell(ShellMessage::NavigateForward));

    let title_block = column![
        breadcrumbs::view(state),
        text(desc.page_title)
            .font(inter(iced::font::Weight::Semibold))
            .size(cfg.scaled_font(TypographyRole::CardTitle.spec().size))
            .color(c.text_primary),
    ]
    .spacing(0.0)
    .width(Length::Shrink);

    let mut left = row![
        icon_button(
            cfg,
            Icon::ChevronLeft,
            ButtonSize::Compact,
            "Back (Alt+Left)",
            back_msg,
        ),
        icon_button(
            cfg,
            Icon::ChevronRight,
            ButtonSize::Compact,
            "Forward (Alt+Right)",
            fwd_msg,
        ),
        Space::new().width(spacing::XS),
        title_block,
    ]
    .spacing(spacing::XS)
    .align_y(Alignment::Center);

    if is_compact {
        left = left.push(Space::new().width(spacing::XS));
    }

    let mut right = row![].spacing(spacing::XS).align_y(Alignment::Center);

    // Search trigger lives in the toolbar ONLY when not already placed in the title bar.
    if !shell.search_in_title_bar(cfg.a11y.clamped_text_scale()) {
        right = right.push(if is_compact {
            icon_button(
                cfg,
                Icon::Search,
                ButtonSize::Compact,
                "Search (Ctrl+K)",
                Some(Message::Shell(ShellMessage::OpenCommandPalette)),
            )
        } else {
            ui_button(
                cfg,
                ButtonProps::new("Search")
                    .variant(ButtonVariant::Secondary)
                    .size(ButtonSize::Compact)
                    .leading(Icon::Search)
                    .tooltip("Open command palette (Ctrl+K)")
                    .on_press(Message::Shell(ShellMessage::OpenCommandPalette)),
            )
        });
    }

    // Native-decorated fallback hosts have no custom title bar bell, so surface it cleanly here.
    if !shell.decorations.uses_custom_title_bar() {
        right = right.push(icon_button(
            cfg,
            Icon::Bell,
            ButtonSize::Compact,
            "Notifications (Ctrl+Shift+N)",
            Some(Message::Shell(ShellMessage::ToggleNotificationCenter)),
        ));
    }

    if is_compact {
        if !desc.toolbar_actions.is_empty() {
            right = right.push(icon_button(
                cfg,
                Icon::Ellipsis,
                ButtonSize::Compact,
                "More actions",
                Some(Message::Shell(ShellMessage::ToggleToolbarOverflow)),
            ));
        }
    } else {
        for &action in desc.toolbar_actions {
            right = right.push(render_action(cfg, action));
        }
    }

    let bar = row![left, Space::new().width(Length::Fill), right]
        .width(Length::Fill)
        .height(Length::Fixed(metrics::TOOLBAR_HEIGHT))
        .padding(Padding::from([0.0, spacing::LG]))
        .align_y(Alignment::Center);

    let cfg_copy = *cfg;
    container(bar)
        .width(Length::Fill)
        .height(Length::Fixed(metrics::TOOLBAR_HEIGHT))
        .style(move |_| {
            let mut s = psm_theme::component_styles::surface::material_style(
                &cfg_copy,
                MaterialVariant::ToolbarGlass,
            );
            s.border = Border {
                color: with_alpha(c.border_subtle, 0.7),
                width: 0.0,
                radius: 0.0.into(),
            };
            s.shadow = iced::Shadow::default();
            s
        })
        .into()
}

fn render_action<'a>(cfg: &ThemeConfig, action: ToolbarActionId) -> Element<'a, Message> {
    match action {
        ToolbarActionId::DashboardRefresh => ui_button(
            cfg,
            ButtonProps::new("Refresh")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Compact)
                .leading(Icon::RefreshCw)
                .tooltip("Refresh server status and host metrics")
                .on_press(Message::Shell(ShellMessage::ToolbarAction(action))),
        ),
        ToolbarActionId::DashboardPreferences => ui_button(
            cfg,
            ButtonProps::new("Layout")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Compact)
                .leading(Icon::SlidersHorizontal)
                .tooltip("Dashboard display preferences")
                .on_press(Message::Shell(ShellMessage::ToolbarAction(action))),
        ),
        ToolbarActionId::CreateServer => ui_button(
            cfg,
            ButtonProps::new("Create Server")
                .variant(ButtonVariant::Primary)
                .size(ButtonSize::Compact)
                .leading(Icon::Plus)
                .tooltip("Create, import, or connect a Palworld server")
                .on_press(Message::Shell(ShellMessage::ToolbarAction(action))),
        ),
        ToolbarActionId::InstallRefresh => ui_button(
            cfg,
            ButtonProps::new("Refresh")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Compact)
                .leading(Icon::RefreshCw)
                .tooltip("Refresh SteamCMD, queue, and installation history")
                .on_press(Message::Shell(ShellMessage::ToolbarAction(action))),
        ),
        ToolbarActionId::InstallSteamCmdSetup => ui_button(
            cfg,
            ButtonProps::new("SteamCMD")
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Compact)
                .leading(Icon::Terminal)
                .tooltip("Manage SteamCMD detection and setup")
                .on_press(Message::Shell(ShellMessage::ToolbarAction(action))),
        ),
        ToolbarActionId::InstallRunDiagnostics => ui_button(
            cfg,
            ButtonProps::new("Diagnostics")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Compact)
                .leading(Icon::Shield)
                .tooltip("Run read-only installation diagnostics")
                .on_press(Message::Shell(ShellMessage::ToolbarAction(action))),
        ),
        ToolbarActionId::CycleAppearance => ui_button(
            cfg,
            ButtonProps::new(cfg.mode.label())
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Compact)
                .leading(Icon::Palette)
                .tooltip("Cycle appearance mode")
                .on_press(Message::Shell(ShellMessage::ToolbarAction(action))),
        ),
        ToolbarActionId::OpenBackgroundMenu => ui_button(
            cfg,
            ButtonProps::new("Backdrop")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Compact)
                .leading(Icon::Layers)
                .tooltip("Change background policy")
                .on_press(Message::Shell(ShellMessage::ToolbarAction(action))),
        ),
        ToolbarActionId::OpenDataFolder => ui_button(
            cfg,
            ButtonProps::new("Data folder")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Compact)
                .leading(Icon::FolderOpen)
                .tooltip("Open local database folder")
                .on_press(Message::Shell(ShellMessage::ToolbarAction(action))),
        ),
        ToolbarActionId::BackToServers => ui_button(
            cfg,
            ButtonProps::new("All servers")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Compact)
                .leading(Icon::ArrowLeft)
                .on_press(Message::Shell(ShellMessage::ToolbarAction(action))),
        ),
    }
}
