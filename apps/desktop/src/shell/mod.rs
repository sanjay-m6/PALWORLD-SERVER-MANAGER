//! Production application shell state, routing, command palette, notifications,
//! shortcuts, window commands, persistence, and demand-driven micro-interactions.

pub mod message;
pub mod notifications;
pub mod persistence;
#[cfg(feature = "shell-preview")]
pub mod preview;
pub mod routing;
pub mod search;
pub mod shortcuts;
pub mod state;
pub mod update;
pub mod window_commands;

pub use message::ShellMessage;
pub use state::{BackgroundPolicy, OverlayKind, ShellState};

/// Shell layout metrics matching the Phase 4 design specification (logical pixels).
pub mod metrics {
    pub const TITLE_BAR_HEIGHT: f32 = 44.0;
    pub const WINDOW_CONTROL_WIDTH: f32 = 46.0;
    pub const SIDEBAR_EXPANDED_WIDTH: f32 = 232.0;
    pub const SIDEBAR_COMPACT_EXPANDED_WIDTH: f32 = 208.0;
    pub const SIDEBAR_COLLAPSED_WIDTH: f32 = 64.0;
    pub const SIDEBAR_ITEM_HEIGHT: f32 = 40.0;
    pub const SIDEBAR_ICON_SIZE: f32 = 19.0;
    pub const TOOLBAR_HEIGHT: f32 = 52.0;
    pub const STATUS_BAR_HEIGHT: f32 = 30.0;
    pub const NOTIFICATION_DRAWER_WIDTH: f32 = 380.0;
    pub const COMMAND_PALETTE_MAX_WIDTH: f32 = 600.0;
    pub const RESIZE_EDGE_THICKNESS: f32 = 5.0;
    pub const MAX_CONTENT_WIDTH_EXTRAWIDE: f32 = 1480.0;
}
