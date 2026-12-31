//! Phase 5 production Dashboard state, real-time monitoring, health alerts,
//! filtering/sorting, lifecycle action guards, activity timeline, and preferences.

pub mod actions;
pub mod activity;
pub mod filters;
pub mod health;
pub mod message;
pub mod metrics;
pub mod preferences;
#[cfg(feature = "dashboard-preview")]
pub mod preview;
pub mod state;
pub mod update;

pub use message::DashboardMessage;
pub use state::DashboardState;

/// Canonical monitoring & UI layout constants for Phase 5.
pub mod config {
    use std::time::Duration;

    pub const HOST_POLL_INTERVAL: Duration = Duration::from_secs(2);
    pub const RECONCILE_INTERVAL: Duration = Duration::from_secs(5);
    pub const DISK_POLL_INTERVAL: Duration = Duration::from_secs(45);
    pub const STALE_AFTER: Duration = Duration::from_secs(8);
    pub const SLEEP_GAP_THRESHOLD: Duration = Duration::from_secs(10);

    /// 15 minutes at a 2-second sampling cadence = 450 samples per series.
    pub const MAX_HISTORY_SAMPLES: usize = 450;
    pub const MAX_ACTIVITY_ENTRIES: usize = 10;

    pub const HEALTH_HIGH_CPU_PCT: f32 = 90.0;
    pub const HEALTH_RECOVERY_CPU_PCT: f32 = 80.0;
    pub const HEALTH_HIGH_RAM_PCT: f32 = 90.0;
    pub const HEALTH_RECOVERY_RAM_PCT: f32 = 80.0;
    pub const HEALTH_SUSTAINED_SECS: u64 = 30;
    pub const HEALTH_LOW_DISK_BYTES: u64 = 8 * 1024 * 1024 * 1024;
    pub const HEALTH_DISK_RECOVERY_BYTES: u64 = 10 * 1024 * 1024 * 1024;

    pub const STAT_CARD_MIN_HEIGHT: f32 = 112.0;
    pub const SERVER_CARD_MIN_WIDTH: f32 = 300.0;
    #[allow(dead_code)]
    pub const SERVER_CARD_MAX_WIDTH: f32 = 420.0;
    pub const SERVER_CARD_ART_HEIGHT: f32 = 104.0;
    pub const SERVER_CARD_RADIUS: f32 = 14.0;
    pub const CHART_HEIGHT: f32 = 196.0;
    pub const CARD_GAP: f32 = 16.0;
    pub const SECTION_GAP: f32 = 24.0;
}
