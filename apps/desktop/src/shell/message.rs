//! Typed messages emitted by the Phase 4 application shell chrome and overlays.

use iced::window;
use iced::window::Direction;
use psm_platform::tray::TrayEvent;
use psm_platform::ClosePolicy;

use crate::navigation::{Route, ToolbarActionId};
use crate::shell::notifications::NotificationFilter;
use crate::shell::state::BackgroundPolicy;

#[derive(Debug, Clone)]
pub enum ShellMessage {
    // Window controls & frameless chrome
    TitleBarDrag,
    TitleBarDoubleClick,
    ShowSystemMenu,
    StartResize(Direction),
    WindowMinimize,
    WindowToggleMaximize,
    WindowClose,
    WindowEvent(window::Event),
    WindowMaximizedKnown(bool),
    WindowScaleKnown(f32),

    // Navigation & routing
    Navigate(Route),
    NavigateBack,
    NavigateForward,
    BreadcrumbClick(usize),
    ToolbarAction(ToolbarActionId),

    // Sidebar
    ToggleSidebar,

    // Global search & command palette
    OpenCommandPalette,
    CloseOverlays,
    PaletteQueryChanged(String),
    PaletteMoveUp,
    PaletteMoveDown,
    PaletteHome,
    PaletteEnd,
    PaletteActivateSelected,
    PaletteActivateIndex(usize),

    // Notification center & toasts
    ToggleNotificationCenter,
    MarkNotificationRead(u64),
    MarkAllNotificationsRead,
    DismissNotification(u64),
    ClearEligibleNotifications,
    SetNotificationFilter(NotificationFilter),
    OpenNotificationRoute(u64),
    DismissToast(u64),
    ToastTick,

    // Overflow & appearance / preferences
    ToggleToolbarOverflow,
    SetBackgroundPolicy(BackgroundPolicy),
    CycleAppearance,
    SetClosePolicy(ClosePolicy),
    ClearNotice,

    // System tray
    TrayEvent(TrayEvent),

    // Persistence, keyboard shortcuts & animation ticks
    KeyPressed {
        key: iced::keyboard::Key,
        modifiers: iced::keyboard::Modifiers,
        repeat: bool,
    },
    PersistFlushTick,
    AnimTick(std::time::Instant),
    FocusRestored,
}
