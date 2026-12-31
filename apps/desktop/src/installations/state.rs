//! Typed state model for the Phase 7 Installation Manager workspace.

use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;

use psm_core::models::{
    DiagnosticsResult, InstallationHistoryEntry, InstallationReadiness, Server,
};
use psm_core::AppEvent;
use psm_services::installation_engine::{
    BoundedConsoleBuffer, InstallationJobSnapshot, LogSeverity, PreflightReport, QueuedJobSummary,
    TaskLifecycle,
};
use psm_services::installation_manager::RecoveryRecordSummary;
use psm_services::steamcmd_engine::SteamCmdDiscovery;

use crate::installations::config::MAX_CHART_SAMPLES;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InstallTab {
    #[default]
    Active,
    Queue,
    History,
    SteamCmd,
}

impl InstallTab {
    pub const ALL: &'static [InstallTab] = &[
        InstallTab::Active,
        InstallTab::Queue,
        InstallTab::History,
        InstallTab::SteamCmd,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            InstallTab::Active => "Active",
            InstallTab::Queue => "Queue",
            InstallTab::History => "History",
            InstallTab::SteamCmd => "SteamCMD",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConsoleSeverityFilter {
    #[default]
    All,
    Warnings,
    Errors,
    Stderr,
}

impl ConsoleSeverityFilter {
    pub const ALL: &'static [ConsoleSeverityFilter] = &[
        ConsoleSeverityFilter::All,
        ConsoleSeverityFilter::Warnings,
        ConsoleSeverityFilter::Errors,
        ConsoleSeverityFilter::Stderr,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            ConsoleSeverityFilter::All => "All",
            ConsoleSeverityFilter::Warnings => "Warnings",
            ConsoleSeverityFilter::Errors => "Errors",
            ConsoleSeverityFilter::Stderr => "Stderr",
        }
    }

    pub const fn to_log_severity(self) -> Option<LogSeverity> {
        match self {
            ConsoleSeverityFilter::All => None,
            ConsoleSeverityFilter::Warnings => Some(LogSeverity::Warning),
            ConsoleSeverityFilter::Errors => Some(LogSeverity::Error),
            ConsoleSeverityFilter::Stderr => Some(LogSeverity::Stderr),
        }
    }
}

#[derive(Debug, Clone)]
pub enum UpdateStatusBadge {
    Unknown,
    Checking,
    UpToDate {
        installed_build: String,
    },
    UpdateAvailable {
        installed_build: String,
        latest_build: String,
    },
    Failed(String),
}

impl UpdateStatusBadge {
    pub fn label(&self) -> String {
        match self {
            UpdateStatusBadge::Unknown => "Update status unknown".to_string(),
            UpdateStatusBadge::Checking => "Checking for updates…".to_string(),
            UpdateStatusBadge::UpToDate { installed_build } => {
                if installed_build.is_empty() {
                    "Up to date".to_string()
                } else {
                    format!("Up to date (build {installed_build})")
                }
            }
            UpdateStatusBadge::UpdateAvailable {
                installed_build,
                latest_build,
            } => format!("Update available ({installed_build} → {latest_build})"),
            UpdateStatusBadge::Failed(err) => {
                if err.trim().is_empty() {
                    "Update check failed".to_string()
                } else {
                    format!("Update check failed: {err}")
                }
            }
        }
    }
}

#[derive(Debug, Clone)]
pub enum ConfirmInstallAction {
    CancelJob {
        server_id: i64,
        name: String,
    },
    UpdateServer {
        server_id: i64,
        name: String,
        branch: String,
        install_path: PathBuf,
        existing_data_detected: bool,
    },
    ValidateRepair {
        server_id: i64,
        name: String,
        branch: String,
        install_path: PathBuf,
    },
    DismissRecovery {
        server_id: i64,
        name: String,
    },
}

#[derive(Debug, Default)]
pub struct InstallationsState {
    pub tab: InstallTab,
    pub selected_server_id: Option<i64>,

    // SteamCMD management
    pub steamcmd: SteamCmdDiscovery,
    pub steamcmd_custom_path: String,
    pub steamcmd_preparing: bool,
    pub steamcmd_progress: Option<f32>,
    pub steamcmd_status_text: Option<String>,

    // Authoritative snapshots synced from InstallationManager
    pub active_jobs: Vec<InstallationJobSnapshot>,
    pub queued: Vec<QueuedJobSummary>,
    pub recovery: Vec<RecoveryRecordSummary>,
    pub history: Vec<InstallationHistoryEntry>,
    pub readiness_map: HashMap<i64, InstallationReadiness>,
    pub update_statuses: HashMap<i64, UpdateStatusBadge>,

    // Preflight & diagnostics
    pub preflight: Option<PreflightReport>,
    pub diagnostics: Option<DiagnosticsResult>,
    pub diagnostics_loading: bool,

    // Per-server bounded console buffers & transfer charts (never mixed across servers)
    pub consoles: HashMap<i64, BoundedConsoleBuffer>,
    pub transfer_series: HashMap<i64, VecDeque<f32>>,

    // Console presentation state
    pub console_expanded: bool,
    pub console_tall: bool,
    pub console_auto_scroll: bool,
    pub console_search: String,
    pub console_filter: ConsoleSeverityFilter,
    pub console_unread_count: u32,

    // History filters
    pub history_status_filter: Option<String>,
    pub history_search: String,

    // Transient feedback & modals
    pub pending_confirm: Option<ConfirmInstallAction>,
    pub active_exit_modal: bool,
    pub notice: Option<(bool, String)>, // (is_error, message)
    pub last_selected_detail_id: Option<i64>,

    // Counts hydrated from history
    pub completed_history_count: usize,
    pub failed_history_count: usize,
}

impl InstallationsState {
    pub fn new() -> Self {
        Self {
            console_auto_scroll: true,
            console_expanded: true,
            ..Self::default()
        }
    }

    pub fn has_active_jobs(&self) -> bool {
        self.active_jobs.iter().any(|j| j.lifecycle.is_active()) || self.steamcmd_preparing
    }

    pub fn active_count(&self) -> usize {
        self.active_jobs
            .iter()
            .filter(|j| j.lifecycle.is_active())
            .count()
    }

    pub fn completed_count(&self) -> usize {
        self.completed_history_count
            + self
                .active_jobs
                .iter()
                .filter(|j| j.lifecycle == TaskLifecycle::Completed)
                .count()
    }

    pub fn failed_count(&self) -> usize {
        self.failed_history_count
            + self
                .active_jobs
                .iter()
                .filter(|j| j.lifecycle == TaskLifecycle::Failed)
                .count()
    }

    pub fn selected_server<'a>(&self, servers: &'a [Server]) -> Option<&'a Server> {
        self.selected_server_id
            .and_then(|id| servers.iter().find(|s| s.id == id))
            .or_else(|| servers.first())
    }

    pub fn readiness_of(&self, server_id: i64) -> InstallationReadiness {
        self.readiness_map
            .get(&server_id)
            .copied()
            .unwrap_or(InstallationReadiness::Unknown)
    }

    pub fn update_status_of(&self, server_id: i64) -> &UpdateStatusBadge {
        self.update_statuses
            .get(&server_id)
            .unwrap_or(&UpdateStatusBadge::Unknown)
    }

    pub fn ingest_event(&mut self, event: &AppEvent) {
        match event {
            AppEvent::InstallationProgress(inst) => {
                if inst.speed_bps.is_finite()
                    && inst.speed_bps >= 0.0
                    && inst.stage == psm_core::models::InstallStage::Downloading
                {
                    let mb_s = (inst.speed_bps / (1024.0 * 1024.0)) as f32;
                    let series = self
                        .transfer_series
                        .entry(inst.server_id)
                        .or_insert_with(|| VecDeque::with_capacity(MAX_CHART_SAMPLES));
                    if series.len() >= MAX_CHART_SAMPLES {
                        series.pop_front();
                    }
                    series.push_back(mb_s);
                }
            }
            AppEvent::InstallationLog { server_id, line } => {
                let buf = self.consoles.entry(*server_id).or_default();
                let ts = chrono::Local::now().format("%H:%M:%S").to_string();
                let sev = if line.to_ascii_lowercase().contains("error") {
                    LogSeverity::Error
                } else if line.to_ascii_lowercase().contains("warn") {
                    LogSeverity::Warning
                } else {
                    LogSeverity::Info
                };
                buf.push(ts, sev, "SteamCMD", line, false);
                if !self.console_auto_scroll && self.selected_server_id == Some(*server_id) {
                    self.console_unread_count = self.console_unread_count.saturating_add(1);
                }
            }
            AppEvent::ServerUpdateAvailable(payload) => {
                self.update_statuses.insert(
                    payload.server_id,
                    UpdateStatusBadge::UpdateAvailable {
                        installed_build: payload.current_version.clone(),
                        latest_build: payload.latest_version.clone(),
                    },
                );
            }
            AppEvent::InstallationCompleted { server_id } => {
                self.notice = Some((
                    false,
                    format!("Installation verified and completed for server #{server_id}."),
                ));
            }
            AppEvent::InstallationFailed { server_id, error } => {
                self.notice = Some((
                    true,
                    format!("Installation failed for server #{server_id}: {error}"),
                ));
            }
            AppEvent::InstallationCancelled { server_id } => {
                self.notice = Some((
                    false,
                    format!("Installation cancelled cleanly for server #{server_id}."),
                ));
            }
            _ => {}
        }
    }

    pub fn filtered_history(&self) -> Vec<&InstallationHistoryEntry> {
        let q = self.history_search.trim().to_ascii_lowercase();
        self.history
            .iter()
            .filter(|h| {
                if let Some(ref st) = self.history_status_filter {
                    if !h.status.eq_ignore_ascii_case(st) {
                        return false;
                    }
                }
                if !q.is_empty() {
                    let hay = format!("{} {} {} {}", h.version, h.branch, h.notes, h.status)
                        .to_ascii_lowercase();
                    if !hay.contains(&q) {
                        return false;
                    }
                }
                true
            })
            .take(crate::installations::config::MAX_HISTORY_DISPLAY)
            .collect()
    }
}

/// Formats bytes into crisp IEC strings (`—` if unknown).
pub fn format_opt_bytes(bytes: Option<u64>) -> String {
    match bytes {
        Some(b) => crate::dashboard::metrics::format_bytes_iec(b),
        None => "—".to_string(),
    }
}

/// Formats measured transfer speed (`—` when unknown or invalid).
pub fn format_opt_speed(bps: Option<f64>) -> String {
    match bps.filter(|v| v.is_finite() && *v >= 0.0) {
        Some(v) if v >= 1024.0 * 1024.0 => format!("{:.2} MiB/s", v / (1024.0 * 1024.0)),
        Some(v) if v >= 1024.0 => format!("{:.1} KiB/s", v / 1024.0),
        Some(v) => format!("{v:.0} B/s"),
        None => "—".to_string(),
    }
}

/// Formats ETA safely (`—` when unknown, negative, or implausible).
pub fn format_eta(eta_secs: Option<u64>) -> String {
    match eta_secs {
        Some(s) if s >= 3600 => format!("{}h {}m", s / 3600, (s % 3600) / 60),
        Some(s) if s >= 60 => format!("{}m {}s", s / 60, s % 60),
        Some(s) => format!("{s}s"),
        None => "—".to_string(),
    }
}
