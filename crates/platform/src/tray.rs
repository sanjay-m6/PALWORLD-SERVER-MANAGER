//! Native system tray integration powered by `tray-icon` and `muda`.
//!
//! Uses event-driven channel forwarding via `TrayIconEvent::set_event_handler` and
//! `MenuEvent::set_event_handler` (zero polling). Keeps tray and menu alive on the
//! owning thread and gracefully falls back when the OS tray host is unavailable.

use std::sync::{Arc, Mutex, Once};

use muda::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use psm_core::error::{AppError, AppResult};
use tokio::sync::mpsc;
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

use crate::window_state::ClosePolicy;

static TRAY_HANDLER_INIT: Once = Once::new();
static TRAY_EVENT_SENDER: Mutex<Option<mpsc::Sender<TrayEvent>>> = Mutex::new(None);

pub const MENU_ID_SHOW: &str = "show";
pub const MENU_ID_HIDE: &str = "hide";
pub const MENU_ID_SERVERS: &str = "servers";
pub const MENU_ID_NOTIFICATIONS: &str = "notifications";
pub const MENU_ID_ABOUT: &str = "about";
pub const MENU_ID_QUIT: &str = "quit";

const TRAY_CHANNEL_CAPACITY: usize = 32;

/// Typed events emitted from the native OS tray icon or context menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayEvent {
    ShowRequested,
    HideRequested,
    OpenServers,
    OpenNotifications,
    OpenAbout,
    ExitRequested,
    IconClicked,
    IconDoubleClicked,
}

/// Honest runtime status of the system tray integration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrayStatus {
    Available,
    Unavailable(String),
    DisabledSafeMode,
}

impl TrayStatus {
    pub const fn is_available(&self) -> bool {
        matches!(self, TrayStatus::Available)
    }

    pub fn label(&self) -> &'static str {
        match self {
            TrayStatus::Available => "Available",
            TrayStatus::Unavailable(_) => "Unavailable",
            TrayStatus::DisabledSafeMode => "Disabled (Safe Mode)",
        }
    }
}

/// Decision made when the user requests to close the main application window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloseDecision {
    ExitManager,
    HideToTray,
}

/// Resolves whether closing the main window should hide to tray or exit cleanly.
///
/// Never hides the application when the system tray is unavailable so the user always
/// retains a verified recovery path (SHELL RULE 11).
pub fn resolve_close_decision(
    close_policy: ClosePolicy,
    tray_available: bool,
    explicit_exit: bool,
) -> CloseDecision {
    if explicit_exit {
        return CloseDecision::ExitManager;
    }
    match (close_policy, tray_available) {
        (ClosePolicy::HideToTray, true) => CloseDecision::HideToTray,
        _ => CloseDecision::ExitManager,
    }
}

/// Maps a native `muda` menu item identifier to a typed `TrayEvent`.
pub fn map_menu_id(id: &str) -> Option<TrayEvent> {
    match id {
        MENU_ID_SHOW => Some(TrayEvent::ShowRequested),
        MENU_ID_HIDE => Some(TrayEvent::HideRequested),
        MENU_ID_SERVERS => Some(TrayEvent::OpenServers),
        MENU_ID_NOTIFICATIONS => Some(TrayEvent::OpenNotifications),
        MENU_ID_ABOUT => Some(TrayEvent::OpenAbout),
        MENU_ID_QUIT => Some(TrayEvent::ExitRequested),
        _ => None,
    }
}

/// Owns the native tray icon and its context menu lifetime.
///
/// Must be constructed and dropped on the application main thread on Windows and macOS.
pub struct SystemTray {
    tray: TrayIcon,
    _menu: Menu,
}

impl SystemTray {
    /// Creates a tray icon with the full Phase 4 context menu and installs bounded,
    /// event-driven forwarding into the returned receiver.
    pub fn build_with_events(
        tooltip: &str,
        rgba: Vec<u8>,
        width: u32,
        height: u32,
    ) -> AppResult<(Self, mpsc::Receiver<TrayEvent>)> {
        let icon = Icon::from_rgba(rgba, width, height)
            .map_err(|e| AppError::Platform(format!("Invalid tray icon RGBA data: {e}")))?;

        let menu = Menu::new();
        let show_item = MenuItem::with_id(MENU_ID_SHOW, "Show Palworld Server Manager", true, None);
        let hide_item = MenuItem::with_id(MENU_ID_HIDE, "Hide to Tray", true, None);
        let sep1 = PredefinedMenuItem::separator();
        let servers_item = MenuItem::with_id(MENU_ID_SERVERS, "Open Server List", true, None);
        let notif_item = MenuItem::with_id(
            MENU_ID_NOTIFICATIONS,
            "Open Notification Center",
            true,
            None,
        );
        let sep2 = PredefinedMenuItem::separator();
        let about_item = MenuItem::with_id(MENU_ID_ABOUT, "About", true, None);
        let quit_item = MenuItem::with_id(MENU_ID_QUIT, "Exit Manager", true, None);

        let append_err = |e: muda::Error| AppError::Platform(format!("Tray menu error: {e}"));
        menu.append(&show_item).map_err(append_err)?;
        menu.append(&hide_item).map_err(append_err)?;
        menu.append(&sep1).map_err(append_err)?;
        menu.append(&servers_item).map_err(append_err)?;
        menu.append(&notif_item).map_err(append_err)?;
        menu.append(&sep2).map_err(append_err)?;
        menu.append(&about_item).map_err(append_err)?;
        menu.append(&quit_item).map_err(append_err)?;

        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu.clone()))
            .with_tooltip(tooltip)
            .with_icon(icon)
            .with_menu_on_left_click(false)
            .build()
            .map_err(|e| AppError::Platform(format!("Failed to create tray icon: {e}")))?;

        let (tx, rx) = mpsc::channel(TRAY_CHANNEL_CAPACITY);
        if let Ok(mut slot) = TRAY_EVENT_SENDER.lock() {
            *slot = Some(tx.clone());
        }
        MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
            if let Some(mapped) = map_menu_id(event.id().as_ref()) {
                if let Ok(slot) = TRAY_EVENT_SENDER.lock() {
                    if let Some(sender) = slot.as_ref() {
                        let _ = sender.try_send(mapped);
                    }
                }
            }
        })));

        // `TrayIconEvent::set_event_handler` uses a `OnceLock` internally in tray-icon 0.29;
        // install it once and route through the replaceable `TRAY_EVENT_SENDER`.
        TRAY_HANDLER_INIT.call_once(|| {
            TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
                let mapped = match event {
                    TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } => Some(TrayEvent::IconClicked),
                    TrayIconEvent::DoubleClick {
                        button: MouseButton::Left,
                        ..
                    } => Some(TrayEvent::IconDoubleClicked),
                    _ => None,
                };
                if let Some(ev) = mapped {
                    if let Ok(slot) = TRAY_EVENT_SENDER.lock() {
                        if let Some(sender) = slot.as_ref() {
                            let _ = sender.try_send(ev);
                        }
                    }
                }
            }));
        });

        Ok((Self { tray, _menu: menu }, rx))
    }

    /// Backwards-compatible builder retained for callers that do not bind event streams.
    pub fn build(tooltip: &str, rgba: Vec<u8>, width: u32, height: u32) -> AppResult<Self> {
        let (tray, _rx) = Self::build_with_events(tooltip, rgba, width, height)?;
        Ok(tray)
    }

    /// Updates the native hover tooltip text.
    pub fn set_tooltip(&self, tooltip: &str) -> AppResult<()> {
        self.tray
            .set_tooltip(Some(tooltip))
            .map_err(|e| AppError::Platform(format!("Failed to update tray tooltip: {e}")))
    }
}

impl Drop for SystemTray {
    fn drop(&mut self) {
        // Detach event channel and menu handler cleanly on shutdown.
        if let Ok(mut slot) = TRAY_EVENT_SENDER.lock() {
            *slot = None;
        }
        MenuEvent::set_event_handler(None);
        let _ = self.tray.set_visible(false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_all_tray_menu_ids() {
        assert_eq!(map_menu_id(MENU_ID_SHOW), Some(TrayEvent::ShowRequested));
        assert_eq!(map_menu_id(MENU_ID_HIDE), Some(TrayEvent::HideRequested));
        assert_eq!(map_menu_id(MENU_ID_SERVERS), Some(TrayEvent::OpenServers));
        assert_eq!(
            map_menu_id(MENU_ID_NOTIFICATIONS),
            Some(TrayEvent::OpenNotifications)
        );
        assert_eq!(map_menu_id(MENU_ID_ABOUT), Some(TrayEvent::OpenAbout));
        assert_eq!(map_menu_id(MENU_ID_QUIT), Some(TrayEvent::ExitRequested));
        assert_eq!(map_menu_id("unknown"), None);
    }

    #[test]
    fn never_hides_to_tray_when_tray_unavailable_or_exit_explicit() {
        assert_eq!(
            resolve_close_decision(ClosePolicy::HideToTray, false, false),
            CloseDecision::ExitManager
        );
        assert_eq!(
            resolve_close_decision(ClosePolicy::HideToTray, true, false),
            CloseDecision::HideToTray
        );
        assert_eq!(
            resolve_close_decision(ClosePolicy::HideToTray, true, true),
            CloseDecision::ExitManager
        );
        assert_eq!(
            resolve_close_decision(ClosePolicy::ExitManager, true, false),
            CloseDecision::ExitManager
        );
    }
}
