//! Phase 7 — SteamCMD & Advanced Server Installation Manager desktop module.

pub mod message;
#[cfg(feature = "installation-preview")]
pub mod preview;
pub mod state;
pub mod update;

pub use message::InstallationsMessage;
pub use state::{ConfirmInstallAction, ConsoleSeverityFilter, InstallTab, InstallationsState};

/// Centralized layout & timing tokens for the Phase 7 installation workspace.
pub mod config {
    pub const CARD_RADIUS: f32 = 16.0;
    pub const CARD_PADDING: f32 = 20.0;
    pub const PRIMARY_BAR_H: f32 = 8.0;
    pub const SECONDARY_BAR_H: f32 = 4.0;
    pub const STAGE_ICON_SIZE: f32 = 28.0;
    pub const CONSOLE_MIN_H: f32 = 220.0;
    pub const CONSOLE_TALL_H: f32 = 420.0;
    pub const CONSOLE_FONT_SIZE: f32 = 13.0;
    pub const CHART_HEIGHT: f32 = 160.0;
    pub const MAX_CHART_SAMPLES: usize = 120;
    pub const MAX_HISTORY_DISPLAY: usize = 100;
}
