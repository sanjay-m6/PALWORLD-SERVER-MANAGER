//! System tray abstraction powered by `tray-icon` and `muda`.
//! Full window hide/restore event-loop wiring is scheduled for Phase 4.

use muda::{Menu, MenuItem};
use psm_core::error::{AppError, AppResult};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

pub const MENU_ID_SHOW: &str = "show";
pub const MENU_ID_QUIT: &str = "quit";

/// Owns the native tray icon and its context menu items.
pub struct SystemTray {
    _tray: TrayIcon,
}

impl SystemTray {
    /// Creates a tray icon from raw RGBA image pixels.
    pub fn build(tooltip: &str, rgba: Vec<u8>, width: u32, height: u32) -> AppResult<Self> {
        let icon = Icon::from_rgba(rgba, width, height)
            .map_err(|e| AppError::Platform(format!("Invalid tray icon RGBA data: {}", e)))?;
        let menu = Menu::new();
        let show_item = MenuItem::with_id(MENU_ID_SHOW, "Show Manager", true, None);
        let quit_item = MenuItem::with_id(MENU_ID_QUIT, "Quit", true, None);
        menu.append(&show_item)
            .map_err(|e| AppError::Platform(format!("Tray menu error: {}", e)))?;
        menu.append(&quit_item)
            .map_err(|e| AppError::Platform(format!("Tray menu error: {}", e)))?;

        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip(tooltip)
            .with_icon(icon)
            .build()
            .map_err(|e| AppError::Platform(format!("Failed to create tray icon: {}", e)))?;

        Ok(Self { _tray: tray })
    }
}
