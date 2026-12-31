//! State transition handler for `ShellMessage`, separated from rendering and startup code.

use std::time::Instant;

use iced::widget::operation;
use iced::{window, Task};
use psm_platform::tray::{resolve_close_decision, CloseDecision, TrayEvent};
use psm_platform::WindowPresentationState;

use crate::message::Message;
use crate::navigation::{Route, ToolbarActionId};
use crate::shell::message::ShellMessage;
use crate::shell::persistence;
use crate::shell::routing::build_breadcrumbs;
use crate::shell::search::PaletteAction;
use crate::shell::state::{OverlayKind, ShellNotice};
use crate::state::AppState;

/// Handles a typed `ShellMessage` mutating `AppState` and returning targeted Iced `Task`s.
pub fn handle_shell_message(
    state: &mut AppState,
    window_id: Option<window::Id>,
    msg: ShellMessage,
    now: Instant,
) -> (Task<Message>, ShellOutcome) {
    let pref = state.theme.motion_preference();
    let speed = state.theme.animation_speed;

    match msg {
        ShellMessage::TitleBarDrag => {
            if let Some(wid) = window_id {
                return (window::drag(wid), ShellOutcome::None);
            }
        }
        ShellMessage::TitleBarDoubleClick => {
            if let Some(wid) = window_id {
                return (window::toggle_maximize(wid), ShellOutcome::None);
            }
        }
        ShellMessage::ShowSystemMenu => {
            if let Some(wid) = window_id {
                if state.shell.capabilities.system_menu_supported {
                    return (window::show_system_menu(wid), ShellOutcome::None);
                }
            }
        }
        ShellMessage::StartResize(dir) => {
            if let Some(wid) = window_id {
                if state.shell.window_presentation != WindowPresentationState::Maximized
                    && state.shell.decorations.uses_custom_title_bar()
                {
                    return (window::drag_resize(wid, dir), ShellOutcome::None);
                }
            }
        }
        ShellMessage::WindowMinimize => {
            if let Some(wid) = window_id {
                state.shell.window_presentation = WindowPresentationState::Minimized;
                return (window::minimize(wid, true), ShellOutcome::None);
            }
        }
        ShellMessage::WindowToggleMaximize => {
            if let Some(wid) = window_id {
                let next_max =
                    state.shell.window_presentation != WindowPresentationState::Maximized;
                state.shell.window_presentation = if next_max {
                    WindowPresentationState::Maximized
                } else {
                    WindowPresentationState::Normal
                };
                state.shell.saved_geometry.maximized = next_max;
                mark_persist_dirty(state, now);
                return (
                    window::maximize(wid, next_max).chain(
                        window::is_maximized(wid)
                            .map(|m| Message::Shell(ShellMessage::WindowMaximizedKnown(m))),
                    ),
                    ShellOutcome::None,
                );
            }
        }
        ShellMessage::WindowClose => {
            let decision = resolve_close_decision(
                state.shell.close_policy,
                state.shell.tray_status.is_available(),
                false,
            );
            return match decision {
                CloseDecision::HideToTray => (hide_to_tray(state, window_id), ShellOutcome::None),
                CloseDecision::ExitManager => (Task::none(), ShellOutcome::RequestExit),
            };
        }
        ShellMessage::WindowEvent(event) => {
            return (
                handle_window_event(state, window_id, event, now),
                ShellOutcome::None,
            );
        }
        ShellMessage::WindowMaximizedKnown(maximized) => {
            if state.shell.window_presentation != WindowPresentationState::HiddenToTray
                && state.shell.window_presentation != WindowPresentationState::Minimized
            {
                state.shell.window_presentation = if maximized {
                    WindowPresentationState::Maximized
                } else {
                    WindowPresentationState::Normal
                };
            }
            if state.shell.saved_geometry.maximized != maximized {
                state.shell.saved_geometry.maximized = maximized;
                mark_persist_dirty(state, now);
            }
        }
        ShellMessage::WindowScaleKnown(scale) => {
            if scale.is_finite() && scale > 0.25 {
                state.shell.scale_factor = scale;
            }
        }
        ShellMessage::Navigate(route) => {
            return (navigate_to(state, route, now), ShellOutcome::None);
        }
        ShellMessage::NavigateBack => {
            if let Some(notice) = state.shell.history.go_back(&state.servers) {
                state.shell.notice = Some(ShellNotice {
                    message: notice,
                    is_warning: true,
                });
            } else {
                state.shell.notice = None;
            }
            state.selected_route = state.shell.history.current();
            state.shell.animations.trigger_route_enter(now, pref, speed);
            mark_persist_dirty(state, now);
            if state.selected_route == Route::Dashboard {
                return (
                    crate::dashboard::update::schedule_immediate_refresh(state, false, now),
                    ShellOutcome::None,
                );
            }
        }
        ShellMessage::NavigateForward => {
            if let Some(notice) = state.shell.history.go_forward(&state.servers) {
                state.shell.notice = Some(ShellNotice {
                    message: notice,
                    is_warning: true,
                });
            } else {
                state.shell.notice = None;
            }
            state.selected_route = state.shell.history.current();
            state.shell.animations.trigger_route_enter(now, pref, speed);
            mark_persist_dirty(state, now);
            if state.selected_route == Route::Dashboard {
                return (
                    crate::dashboard::update::schedule_immediate_refresh(state, false, now),
                    ShellOutcome::None,
                );
            }
        }
        ShellMessage::BreadcrumbClick(idx) => {
            let compact = state.shell.breakpoint == psm_ui::responsive::Breakpoint::Compact;
            let segments =
                build_breadcrumbs(state.shell.history.current(), &state.servers, compact);
            if let Some(target) = segments.get(idx).and_then(|s| s.target) {
                return (navigate_to(state, target, now), ShellOutcome::None);
            }
        }
        ShellMessage::ToolbarAction(action) => match action {
            ToolbarActionId::DashboardRefresh => {
                return (
                    crate::dashboard::update::schedule_immediate_refresh(state, true, now),
                    ShellOutcome::None,
                );
            }
            ToolbarActionId::DashboardPreferences => {
                state.shell.active_overlay = OverlayKind::None;
                state.dashboard.context_menu_server_id = None;
                state.dashboard.confirm_dialog = None;
                state.dashboard.preferences_open = !state.dashboard.preferences_open;
            }
            ToolbarActionId::CreateServer => {
                return (
                    navigate_to(state, Route::CreateServer, now),
                    ShellOutcome::None,
                );
            }
            ToolbarActionId::InstallRefresh => {
                return (
                    crate::installations::update::refresh_snapshot_task(state),
                    ShellOutcome::None,
                );
            }
            ToolbarActionId::InstallSteamCmdSetup => {
                state.installations.tab = crate::installations::InstallTab::SteamCmd;
                return (
                    crate::installations::update::refresh_snapshot_task(state),
                    ShellOutcome::None,
                );
            }
            ToolbarActionId::InstallRunDiagnostics => {
                if let Some(sid) = state
                    .installations
                    .selected_server(&state.servers)
                    .map(|s| s.id)
                {
                    let (t, _) = crate::installations::update::handle_installations_message(
                        state,
                        crate::installations::InstallationsMessage::RunDiagnostics(sid),
                        now,
                    );
                    return (t, ShellOutcome::None);
                }
            }
            ToolbarActionId::CycleAppearance => {
                state.theme.mode = state.theme.mode.toggle();
                state.theme.a11y.high_contrast =
                    state.theme.mode == psm_theme::AppearanceMode::HighContrast;
            }
            ToolbarActionId::OpenBackgroundMenu => {
                let next = if state.shell.active_overlay == OverlayKind::BackgroundMenu {
                    OverlayKind::None
                } else {
                    OverlayKind::BackgroundMenu
                };
                state.shell.active_overlay = next;
            }
            ToolbarActionId::OpenDataFolder => open_data_folder(state),
            ToolbarActionId::BackToServers => {
                return (navigate_to(state, Route::Servers, now), ShellOutcome::None);
            }
        },
        ShellMessage::ToggleSidebar => {
            let bp = state.shell.breakpoint;
            let persist = state.shell.sidebar.toggle(bp);
            let collapsed = state.shell.sidebar.effective_collapsed(bp);
            let target_w = state.shell.sidebar.target_width(bp);
            state
                .shell
                .animations
                .animate_sidebar(target_w, collapsed, now, pref, speed);
            if persist {
                mark_persist_dirty(state, now);
            }
        }
        ShellMessage::OpenCommandPalette => {
            if state.shell.active_overlay == OverlayKind::CommandPalette {
                state.shell.active_overlay = OverlayKind::None;
                state
                    .shell
                    .animations
                    .animate_overlay(OverlayKind::None, now, pref, speed);
            } else {
                state.shell.active_overlay = OverlayKind::CommandPalette;
                state.shell.palette.query.clear();
                state.shell.palette.selected_index = 0;
                state.shell.palette.refresh(&state.servers);
                state.shell.animations.animate_overlay(
                    OverlayKind::CommandPalette,
                    now,
                    pref,
                    speed,
                );
                let id = state.shell.palette.input_id.clone();
                return (operation::focus(id), ShellOutcome::None);
            }
        }
        ShellMessage::CloseOverlays => {
            if state.installations.active_exit_modal {
                state.installations.active_exit_modal = false;
                return (Task::none(), ShellOutcome::None);
            }
            if state.installations.pending_confirm.is_some() {
                state.installations.pending_confirm = None;
                return (Task::none(), ShellOutcome::None);
            }
            if state.wizard.discard_target.is_some() {
                state.wizard.discard_target = None;
                return (Task::none(), ShellOutcome::None);
            }
            if state.wizard.pending_method_switch.is_some() {
                state.wizard.pending_method_switch = None;
                return (Task::none(), ShellOutcome::None);
            }
            if state.wizard.pending_preset_overwrite.is_some() {
                state.wizard.pending_preset_overwrite = None;
                return (Task::none(), ShellOutcome::None);
            }
            if state.dashboard.confirm_dialog.is_some() {
                state.dashboard.confirm_dialog = None;
                return (Task::none(), ShellOutcome::None);
            }
            if state.dashboard.context_menu_server_id.is_some() {
                state.dashboard.context_menu_server_id = None;
                return (Task::none(), ShellOutcome::None);
            }
            if state.dashboard.preferences_open {
                state.dashboard.preferences_open = false;
                return (Task::none(), ShellOutcome::None);
            }
            if state.shell.active_overlay != OverlayKind::None {
                state.shell.active_overlay = OverlayKind::None;
                state
                    .shell
                    .animations
                    .animate_overlay(OverlayKind::None, now, pref, speed);
                return (
                    Task::done(Message::Shell(ShellMessage::FocusRestored)),
                    ShellOutcome::None,
                );
            }
        }
        ShellMessage::PaletteQueryChanged(q) => {
            state.shell.palette.query = q;
            state.shell.palette.selected_index = 0;
            state.shell.palette.refresh(&state.servers);
        }
        ShellMessage::PaletteMoveUp => state.shell.palette.move_up(),
        ShellMessage::PaletteMoveDown => state.shell.palette.move_down(),
        ShellMessage::PaletteHome => state.shell.palette.move_home(),
        ShellMessage::PaletteEnd => state.shell.palette.move_end(),
        ShellMessage::PaletteActivateSelected => {
            let idx = state.shell.palette.selected_index;
            return (activate_palette_index(state, idx, now), ShellOutcome::None);
        }
        ShellMessage::PaletteActivateIndex(idx) => {
            return (activate_palette_index(state, idx, now), ShellOutcome::None);
        }
        ShellMessage::ToggleNotificationCenter => {
            let next = if state.shell.active_overlay == OverlayKind::NotificationCenter {
                OverlayKind::None
            } else {
                OverlayKind::NotificationCenter
            };
            state.shell.active_overlay = next;
            state
                .shell
                .animations
                .animate_overlay(next, now, pref, speed);
        }
        ShellMessage::MarkNotificationRead(id) => state.shell.notifications.mark_read(id),
        ShellMessage::MarkAllNotificationsRead => state.shell.notifications.mark_all_read(),
        ShellMessage::DismissNotification(id) => state.shell.notifications.dismiss(id),
        ShellMessage::ClearEligibleNotifications => state.shell.notifications.clear_eligible(),
        ShellMessage::SetNotificationFilter(f) => state.shell.notifications.filter = f,
        ShellMessage::OpenNotificationRoute(id) => {
            state.shell.notifications.mark_read(id);
            if let Some(route) = state.shell.notifications.find_route(id) {
                state.shell.active_overlay = OverlayKind::None;
                state
                    .shell
                    .animations
                    .animate_overlay(OverlayKind::None, now, pref, speed);
                return (navigate_to(state, route, now), ShellOutcome::None);
            }
        }
        ShellMessage::DismissToast(id) => state.shell.toasts.dismiss(id),
        ShellMessage::ToastTick => state.shell.toasts.tick(500, None),
        ShellMessage::ToggleToolbarOverflow => {
            state.shell.active_overlay =
                if state.shell.active_overlay == OverlayKind::ToolbarOverflow {
                    OverlayKind::None
                } else {
                    OverlayKind::ToolbarOverflow
                };
        }
        ShellMessage::SetBackgroundPolicy(policy) => {
            state.shell.background_policy = policy;
            state.shell.active_overlay = OverlayKind::None;
            mark_persist_dirty(state, now);
        }
        ShellMessage::CycleAppearance => {
            state.theme.mode = state.theme.mode.toggle();
            state.theme.a11y.high_contrast =
                state.theme.mode == psm_theme::AppearanceMode::HighContrast;
        }
        ShellMessage::SetClosePolicy(policy) => {
            state.shell.close_policy = policy;
            mark_persist_dirty(state, now);
        }
        ShellMessage::ClearNotice => state.shell.notice = None,
        ShellMessage::TrayEvent(ev) => {
            return handle_tray_event(state, window_id, ev, now);
        }
        ShellMessage::KeyPressed {
            key,
            modifiers,
            repeat,
        } => {
            let dash_overlay = state.dashboard.confirm_dialog.is_some()
                || state.dashboard.context_menu_server_id.is_some()
                || state.dashboard.preferences_open;
            let ctx = crate::shell::shortcuts::ShortcutContext {
                palette_open: state.shell.active_overlay == OverlayKind::CommandPalette,
                any_overlay_open: state.shell.active_overlay_open() || dash_overlay,
                text_input_focused: state.shell.active_overlay == OverlayKind::CommandPalette,
            };
            if let Some(decoded) =
                crate::shell::shortcuts::decode_shortcut(&key, modifiers, repeat, ctx)
            {
                return handle_shell_message(state, window_id, decoded, now);
            }
        }
        ShellMessage::PersistFlushTick => {
            if !state.safe_mode && state.shell.persistence.should_flush(now) {
                state.shell.persistence.clear();
                if let Some(ref hub) = state.hub {
                    persistence::spawn_save(hub.db.clone(), state.shell.snapshot_preferences());
                }
            }
        }
        ShellMessage::AnimTick(tick) => {
            state.shell.animations.tick(tick);
        }
        ShellMessage::FocusRestored => {}
    }

    (Task::none(), ShellOutcome::None)
}

/// Signal emitted back to `PalworldApp` when shell logic requests app-level shutdown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShellOutcome {
    None,
    RequestExit,
}

fn handle_window_event(
    state: &mut AppState,
    window_id: Option<window::Id>,
    event: window::Event,
    now: Instant,
) -> Task<Message> {
    match event {
        window::Event::Resized(size) => {
            state.shell.update_viewport(size, now, &state.theme);
            mark_persist_dirty(state, now);
            if let Some(wid) = window_id {
                return window::is_maximized(wid)
                    .map(|m| Message::Shell(ShellMessage::WindowMaximizedKnown(m)));
            }
        }
        window::Event::Moved(pt) => {
            state.shell.saved_geometry.record_normal_position(
                pt.x,
                pt.y,
                state.shell.window_presentation,
            );
            mark_persist_dirty(state, now);
        }
        window::Event::Rescaled(scale) => {
            if scale.is_finite() && scale > 0.25 {
                state.shell.scale_factor = scale;
            }
        }
        window::Event::Focused => {
            state.shell.window_focused = true;
            if state.shell.window_presentation == WindowPresentationState::Minimized {
                state.shell.window_presentation = if state.shell.saved_geometry.maximized {
                    WindowPresentationState::Maximized
                } else {
                    WindowPresentationState::Normal
                };
            }
        }
        window::Event::Unfocused => {
            state.shell.window_focused = false;
        }
        _ => {}
    }
    Task::none()
}

fn handle_tray_event(
    state: &mut AppState,
    window_id: Option<window::Id>,
    ev: TrayEvent,
    now: Instant,
) -> (Task<Message>, ShellOutcome) {
    match ev {
        TrayEvent::ShowRequested | TrayEvent::IconClicked | TrayEvent::IconDoubleClicked => {
            (restore_from_tray(state, window_id, now), ShellOutcome::None)
        }
        TrayEvent::HideRequested => {
            if state.shell.tray_status.is_available() {
                (hide_to_tray(state, window_id), ShellOutcome::None)
            } else {
                state.shell.notice = Some(ShellNotice {
                    message: "System tray is unavailable; window remains visible.".to_string(),
                    is_warning: true,
                });
                (Task::none(), ShellOutcome::None)
            }
        }
        TrayEvent::OpenServers => (
            Task::batch([
                restore_from_tray(state, window_id, now),
                navigate_to(state, Route::Servers, now),
            ]),
            ShellOutcome::None,
        ),
        TrayEvent::OpenNotifications => {
            state.shell.active_overlay = OverlayKind::NotificationCenter;
            let pref = state.theme.motion_preference();
            let speed = state.theme.animation_speed;
            state.shell.animations.animate_overlay(
                OverlayKind::NotificationCenter,
                now,
                pref,
                speed,
            );
            (restore_from_tray(state, window_id, now), ShellOutcome::None)
        }
        TrayEvent::OpenAbout => (
            Task::batch([
                restore_from_tray(state, window_id, now),
                navigate_to(state, Route::About, now),
            ]),
            ShellOutcome::None,
        ),
        TrayEvent::ExitRequested => (Task::none(), ShellOutcome::RequestExit),
    }
}

fn hide_to_tray(state: &mut AppState, window_id: Option<window::Id>) -> Task<Message> {
    if !state.shell.tray_status.is_available() {
        return Task::none();
    }
    state.shell.window_presentation = WindowPresentationState::HiddenToTray;
    state.shell.animations.set_paused(true);
    state.shell.hidden_paused_animations = true;
    if let Some(wid) = window_id {
        window::set_mode(wid, window::Mode::Hidden)
    } else {
        Task::none()
    }
}

fn restore_from_tray(
    state: &mut AppState,
    window_id: Option<window::Id>,
    now: Instant,
) -> Task<Message> {
    state.shell.window_presentation = if state.shell.saved_geometry.maximized {
        WindowPresentationState::Maximized
    } else {
        WindowPresentationState::Normal
    };
    state.shell.window_focused = true;
    if state.shell.hidden_paused_animations {
        state.shell.animations.set_paused(false);
        state.shell.hidden_paused_animations = false;
    }
    let mut tasks = Vec::new();
    if let Some(wid) = window_id {
        tasks.push(window::set_mode(wid, window::Mode::Windowed));
        tasks.push(window::minimize(wid, false));
        tasks.push(window::gain_focus(wid));
    }
    if state.shell.history.current() == Route::Dashboard {
        tasks.push(crate::dashboard::update::schedule_immediate_refresh(
            state, false, now,
        ));
    } else if state.shell.history.current() == Route::Installations {
        tasks.push(crate::installations::update::refresh_snapshot_task(state));
    }
    Task::batch(tasks)
}

fn navigate_to(state: &mut AppState, route: Route, now: Instant) -> Task<Message> {
    // Intercept leaving a dirty creation wizard with a clean confirmation dialog instead of silently failing.
    if state.shell.history.current() == Route::CreateServer
        && route != Route::CreateServer
        && state.wizard.is_dirty()
    {
        state.wizard.discard_target = Some(route);
        return Task::none();
    }
    let pref = state.theme.motion_preference();
    let speed = state.theme.animation_speed;
    if let Some(notice) = state.shell.history.navigate(route, &state.servers) {
        state.shell.notice = Some(ShellNotice {
            message: notice,
            is_warning: true,
        });
    } else {
        state.shell.notice = None;
    }
    state.selected_route = state.shell.history.current();
    state.shell.active_overlay = OverlayKind::None;
    state.dashboard.preferences_open = false;
    state.dashboard.context_menu_server_id = None;
    state.shell.animations.trigger_route_enter(now, pref, speed);
    mark_persist_dirty(state, now);
    if state.selected_route == Route::Dashboard
        && !matches!(
            state.shell.window_presentation,
            WindowPresentationState::HiddenToTray | WindowPresentationState::Minimized
        )
    {
        return crate::dashboard::update::schedule_immediate_refresh(state, false, now);
    }
    if state.selected_route == Route::Installations
        && !matches!(
            state.shell.window_presentation,
            WindowPresentationState::HiddenToTray | WindowPresentationState::Minimized
        )
    {
        return crate::installations::update::refresh_snapshot_task(state);
    }
    Task::none()
}

fn activate_palette_index(state: &mut AppState, idx: usize, now: Instant) -> Task<Message> {
    let Some(item) = state.shell.palette.results.get(idx).cloned() else {
        return Task::none();
    };
    state.shell.active_overlay = OverlayKind::None;
    let pref = state.theme.motion_preference();
    let speed = state.theme.animation_speed;
    state
        .shell
        .animations
        .animate_overlay(OverlayKind::None, now, pref, speed);

    match item.action {
        PaletteAction::Navigate(route) => navigate_to(state, route, now),
        PaletteAction::ToggleSidebar => {
            let (t, _) = handle_shell_message(state, None, ShellMessage::ToggleSidebar, now);
            t
        }
        PaletteAction::CycleAppearance => {
            state.theme.mode = state.theme.mode.toggle();
            state.theme.a11y.high_contrast =
                state.theme.mode == psm_theme::AppearanceMode::HighContrast;
            Task::none()
        }
        PaletteAction::OpenNotifications => {
            state.shell.active_overlay = OverlayKind::NotificationCenter;
            state.shell.animations.animate_overlay(
                OverlayKind::NotificationCenter,
                now,
                pref,
                speed,
            );
            Task::none()
        }
        PaletteAction::OpenDataFolder => {
            open_data_folder(state);
            Task::none()
        }
    }
}

fn open_data_folder(state: &mut AppState) {
    let dir = state
        .db_status
        .path
        .as_ref()
        .and_then(|p| p.parent())
        .map(std::path::Path::to_path_buf)
        .or_else(|| state.hub.as_ref().map(|h| h.ctx.app_data_dir()));
    if let Some(d) = dir {
        if let Err(err) = psm_platform::opener::open_folder(&d) {
            state.shell.notice = Some(ShellNotice {
                message: format!("Unable to open data folder: {err}"),
                is_warning: true,
            });
        }
    }
}

fn mark_persist_dirty(state: &mut AppState, now: Instant) {
    if !state.safe_mode {
        state.shell.persistence.mark_dirty(now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use psm_platform::tray::TrayStatus;
    use psm_platform::ClosePolicy;

    #[test]
    fn close_falls_back_to_exit_when_tray_unavailable() {
        let mut state = AppState::new(false);
        state.shell.close_policy = ClosePolicy::HideToTray;
        state.shell.tray_status = TrayStatus::Unavailable("no tray".into());
        let (_, outcome) =
            handle_shell_message(&mut state, None, ShellMessage::WindowClose, Instant::now());
        assert_eq!(outcome, ShellOutcome::RequestExit);
    }

    #[test]
    fn tray_hide_and_restore_preserves_route_and_pauses_animations() {
        let mut state = AppState::new(false);
        state.shell.tray_status = TrayStatus::Available;
        let now = Instant::now();
        let _ = handle_shell_message(&mut state, None, ShellMessage::Navigate(Route::Help), now);
        let _ = handle_shell_message(
            &mut state,
            None,
            ShellMessage::TrayEvent(TrayEvent::HideRequested),
            now,
        );
        assert_eq!(
            state.shell.window_presentation,
            WindowPresentationState::HiddenToTray
        );
        assert!(state.shell.hidden_paused_animations);

        let _ = handle_shell_message(
            &mut state,
            None,
            ShellMessage::TrayEvent(TrayEvent::ShowRequested),
            now,
        );
        assert_eq!(
            state.shell.window_presentation,
            WindowPresentationState::Normal
        );
        assert!(!state.shell.hidden_paused_animations);
        assert_eq!(state.shell.history.current(), Route::Help);
    }

    #[test]
    fn palette_and_notifications_lifecycle_and_explicit_tray_exit() {
        let mut state = AppState::new(false);
        let now = Instant::now();
        let _ = handle_shell_message(&mut state, None, ShellMessage::OpenCommandPalette, now);
        assert_eq!(state.shell.active_overlay, OverlayKind::CommandPalette);
        assert!(!state.shell.palette.results.is_empty());

        let _ = handle_shell_message(&mut state, None, ShellMessage::CloseOverlays, now);
        assert_eq!(state.shell.active_overlay, OverlayKind::None);

        let (_, outcome) = handle_shell_message(
            &mut state,
            None,
            ShellMessage::TrayEvent(TrayEvent::ExitRequested),
            now,
        );
        assert_eq!(outcome, ShellOutcome::RequestExit);
    }

    #[test]
    fn repeated_navigation_keeps_history_and_animations_bounded() {
        let mut state = AppState::new(false);
        let t0 = Instant::now();
        for i in 0..150 {
            let route = match i % 4 {
                0 => Route::Dashboard,
                1 => Route::Servers,
                2 => Route::Help,
                _ => Route::About,
            };
            let _ = handle_shell_message(
                &mut state,
                None,
                ShellMessage::Navigate(route),
                t0 + std::time::Duration::from_millis(i * 10),
            );
        }
        assert!(state.shell.history.back_len() <= crate::shell::routing::MAX_HISTORY_ENTRIES);
        assert!(!state
            .shell
            .animations
            .tick(t0 + std::time::Duration::from_secs(5)));
        assert_eq!(state.shell.animations.active_count(), 0);
    }
}
