//! Shared domain models and DTOs preserved from Palworld Server Manager v1.11.0.

pub mod config;
pub mod discord;
pub mod mods;
pub mod operations;
pub mod server;

pub use config::{ConfigPreset, PalworldConfig};
pub use discord::ServerDiscordConfig;
pub use mods::{
    ModCompatibilityResult, ModConflict, ModItem, ModPerformanceReport, ModSnapshot, SearchResult,
    WorkshopDownloadResult,
};
pub use operations::{
    Backup, DiagnosticIssue, DiagnosticsResult, FirewallStatus, ImportConfigResponse,
    InstallLogPayload, InstallProgressPayload, InstallStage, InstallState,
    InstallationHistoryEntry, InstallationRecoveryState, LogLine, Player, ProcessStats,
    RconResponse, SchedulerTask, ServerEvent, SystemInfo, UpdateCheckResult, UpdateDetectedPayload,
};
pub use server::{
    CreateServerRequest, ExtendedServerDetails, InstallationReadiness, RconConfig, RestApiConfig,
    Server, ServerPorts, ServerRegistrationSpec, ServerStatus,
};
