//! Typed installation job lifecycle, operation kinds, and authoritative UI snapshots.

use std::path::PathBuf;

use psm_core::models::InstallStage;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum OperationKind {
    #[default]
    InstallServer,
    UpdateServer,
    ValidateAndRepair,
    RetryInstallation,
    ReadOnlyInspection,
}

impl OperationKind {
    pub const fn label(self) -> &'static str {
        match self {
            OperationKind::InstallServer => "Install",
            OperationKind::UpdateServer => "Update",
            OperationKind::ValidateAndRepair => "Validate & Repair",
            OperationKind::RetryInstallation => "Retry Install",
            OperationKind::ReadOnlyInspection => "Inspect",
        }
    }

    pub const fn modifies_server_files(self) -> bool {
        !matches!(self, OperationKind::ReadOnlyInspection)
    }

    pub const fn includes_validate_flag(self) -> bool {
        matches!(
            self,
            OperationKind::InstallServer
                | OperationKind::ValidateAndRepair
                | OperationKind::RetryInstallation
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TaskLifecycle {
    #[default]
    Created,
    Queued,
    Preflight,
    Preparing,
    StartingSteamCmd,
    Connecting,
    RetrievingManifest,
    Allocating,
    Downloading,
    Verifying,
    Finalizing,
    Completed,
    Failed,
    Cancelling,
    Cancelled,
    Interrupted,
}

impl TaskLifecycle {
    pub const fn label(self) -> &'static str {
        match self {
            TaskLifecycle::Created => "Created",
            TaskLifecycle::Queued => "Queued",
            TaskLifecycle::Preflight => "Preflight Checks",
            TaskLifecycle::Preparing => "Preparing",
            TaskLifecycle::StartingSteamCmd => "Starting SteamCMD",
            TaskLifecycle::Connecting => "Connecting to Steam",
            TaskLifecycle::RetrievingManifest => "Retrieving Manifest",
            TaskLifecycle::Allocating => "Allocating Storage",
            TaskLifecycle::Downloading => "Downloading",
            TaskLifecycle::Verifying => "Verifying Files",
            TaskLifecycle::Finalizing => "Finalizing",
            TaskLifecycle::Completed => "Completed",
            TaskLifecycle::Failed => "Failed",
            TaskLifecycle::Cancelling => "Cancelling…",
            TaskLifecycle::Cancelled => "Cancelled",
            TaskLifecycle::Interrupted => "Interrupted",
        }
    }

    pub const fn is_terminal(self) -> bool {
        matches!(
            self,
            TaskLifecycle::Completed
                | TaskLifecycle::Failed
                | TaskLifecycle::Cancelled
                | TaskLifecycle::Interrupted
        )
    }

    pub const fn is_active(self) -> bool {
        matches!(
            self,
            TaskLifecycle::Preflight
                | TaskLifecycle::Preparing
                | TaskLifecycle::StartingSteamCmd
                | TaskLifecycle::Connecting
                | TaskLifecycle::RetrievingManifest
                | TaskLifecycle::Allocating
                | TaskLifecycle::Downloading
                | TaskLifecycle::Verifying
                | TaskLifecycle::Finalizing
                | TaskLifecycle::Cancelling
        )
    }

    /// Strict lifecycle guard rejecting invalid regressions such as `Completed -> Downloading`.
    pub const fn can_transition_to(self, next: TaskLifecycle) -> bool {
        if self.is_terminal() {
            return false;
        }
        if matches!(self, TaskLifecycle::Cancelling) {
            return matches!(
                next,
                TaskLifecycle::Cancelled | TaskLifecycle::Completed | TaskLifecycle::Failed
            );
        }
        true
    }

    pub const fn from_install_stage(stage: InstallStage) -> Self {
        match stage {
            InstallStage::Preparing | InstallStage::CheckingUpdates => TaskLifecycle::Preparing,
            InstallStage::InitializingRuntime => TaskLifecycle::StartingSteamCmd,
            InstallStage::Connecting | InstallStage::Authenticating => TaskLifecycle::Connecting,
            InstallStage::FetchingManifest => TaskLifecycle::RetrievingManifest,
            InstallStage::AllocatingDiskSpace => TaskLifecycle::Allocating,
            InstallStage::Downloading => TaskLifecycle::Downloading,
            InstallStage::Verifying => TaskLifecycle::Verifying,
            InstallStage::Installing | InstallStage::Finalizing => TaskLifecycle::Finalizing,
            InstallStage::Completed => TaskLifecycle::Completed,
            InstallStage::Failed => TaskLifecycle::Failed,
        }
    }

    pub const fn to_install_stage(self) -> InstallStage {
        match self {
            TaskLifecycle::Created
            | TaskLifecycle::Queued
            | TaskLifecycle::Preflight
            | TaskLifecycle::Preparing => InstallStage::Preparing,
            TaskLifecycle::StartingSteamCmd => InstallStage::InitializingRuntime,
            TaskLifecycle::Connecting => InstallStage::Connecting,
            TaskLifecycle::RetrievingManifest => InstallStage::FetchingManifest,
            TaskLifecycle::Allocating => InstallStage::AllocatingDiskSpace,
            TaskLifecycle::Downloading => InstallStage::Downloading,
            TaskLifecycle::Verifying => InstallStage::Verifying,
            TaskLifecycle::Finalizing | TaskLifecycle::Cancelling => InstallStage::Finalizing,
            TaskLifecycle::Completed => InstallStage::Completed,
            TaskLifecycle::Failed | TaskLifecycle::Cancelled | TaskLifecycle::Interrupted => {
                InstallStage::Failed
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct InstallationJobSnapshot {
    pub task_id: String,
    pub attempt_id: u64,
    pub server_id: i64,
    pub server_name: String,
    pub operation: OperationKind,
    pub branch: String,
    pub install_path: PathBuf,
    pub lifecycle: TaskLifecycle,
    pub status_text: String,
    /// Stage progress `0.0..=100.0` only when reported by SteamCMD; `None` = indeterminate.
    pub stage_progress: Option<f32>,
    /// Overall progress `0.0..=100.0`; reaches `100.0` ONLY after verification & DB finalization.
    pub overall_progress: Option<f32>,
    pub bytes_downloaded: Option<u64>,
    pub bytes_total: Option<u64>,
    pub speed_bps: Option<f64>,
    pub avg_speed_bps: Option<f64>,
    pub peak_speed_bps: Option<f64>,
    pub eta_seconds: Option<u64>,
    pub elapsed_seconds: u64,
    pub exit_code: Option<i32>,
    pub verification_passed: Option<bool>,
    pub last_error: Option<String>,
    pub diagnostics_summary: Option<String>,
    pub log_dropped_count: u64,
    pub can_cancel: bool,
}

#[derive(Debug, Clone)]
pub struct QueuedJobSummary {
    pub task_id: String,
    pub server_id: i64,
    pub server_name: String,
    pub operation: OperationKind,
    pub branch: String,
    pub install_path: PathBuf,
    pub waiting_reason: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lifecycle_prevents_terminal_regressions() {
        assert!(!TaskLifecycle::Completed.can_transition_to(TaskLifecycle::Downloading));
        assert!(!TaskLifecycle::Cancelled.can_transition_to(TaskLifecycle::Completed));
        assert!(!TaskLifecycle::Failed.can_transition_to(TaskLifecycle::Verifying));
        assert!(TaskLifecycle::Cancelling.can_transition_to(TaskLifecycle::Cancelled));
        assert!(TaskLifecycle::Cancelling.can_transition_to(TaskLifecycle::Completed));
        assert!(!TaskLifecycle::Cancelling.can_transition_to(TaskLifecycle::Downloading));
    }
}
