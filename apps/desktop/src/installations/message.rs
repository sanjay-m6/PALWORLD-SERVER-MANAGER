//! Typed messages for the Phase 7 Installation Manager workspace.

use std::path::PathBuf;

use psm_core::models::{
    DiagnosticsResult, InstallationHistoryEntry, InstallationReadiness, UpdateCheckResult,
};
use psm_services::installation_engine::{
    BoundedConsoleBuffer, InstallationJobSnapshot, OperationKind, PreflightReport, QueuedJobSummary,
};
use psm_services::installation_manager::RecoveryRecordSummary;
use psm_services::steamcmd_engine::SteamCmdDiscovery;

use crate::installations::state::{ConsoleSeverityFilter, InstallTab};

#[derive(Debug, Clone)]
pub struct InstallSyncSnapshot {
    pub steamcmd: SteamCmdDiscovery,
    pub custom_steamcmd_path: String,
    pub active_jobs: Vec<InstallationJobSnapshot>,
    pub queued: Vec<QueuedJobSummary>,
    pub recovery: Vec<RecoveryRecordSummary>,
    pub history: Vec<InstallationHistoryEntry>,
    pub readiness_map: Vec<(i64, InstallationReadiness)>,
    pub active_consoles: Vec<(i64, BoundedConsoleBuffer)>,
}

#[derive(Debug, Clone)]
pub enum InstallationsMessage {
    SelectTab(InstallTab),
    SelectServer(i64),
    OpenForServer(i64),
    SyncLoaded(InstallSyncSnapshot),
    PollTick,

    // SteamCMD management
    DetectSteamCmd,
    SteamCmdDetected(SteamCmdDiscovery),
    BrowseSteamCmd,
    SteamCmdBrowsed(Option<PathBuf>),
    InstallSteamCmd,
    SteamCmdInstalled(Result<PathBuf, String>),
    VerifySteamCmd,
    OpenSteamCmdFolder,

    // Preflight & diagnostics
    RunPreflight(OperationKind),
    PreflightFinished(PreflightReport),
    RunDiagnostics(i64),
    DiagnosticsFinished(Result<DiagnosticsResult, String>),

    // Operations & confirmations
    RequestInstall(i64),
    RequestUpdate(i64),
    RequestValidateRepair(i64),
    RequestCancel(i64),
    RequestDismissRecovery(i64),
    ConfirmModal,
    CancelModal,
    OperationQueued(Result<String, String>),
    OperationCancelled(Result<(), String>),
    RetryServer(i64),

    // Queue management
    RemoveQueued(String),
    MoveQueued {
        task_id: String,
        up: bool,
    },

    // Update check
    CheckForUpdates(i64),
    UpdateCheckFinished {
        server_id: i64,
        result: Result<UpdateCheckResult, String>,
    },

    // Console controls
    ToggleConsoleExpanded,
    ToggleConsoleTall,
    ToggleConsoleAutoScroll,
    ReturnToLatestConsole,
    ConsoleSearchChanged(String),
    ConsoleFilterChanged(ConsoleSeverityFilter),
    ClearConsoleUi,
    CopyConsole,
    ExportDiagnostics,
    OpenServerFolder(i64),
    CopiedNotice(String),

    // History filters
    HistorySearchChanged(String),
    HistoryStatusFilter(Option<String>),

    // Exit confirmation when active jobs exist
    DismissExitModal,
    KeepRunningInTray,
    CancelAllAndExit,

    DismissNotice,
}
