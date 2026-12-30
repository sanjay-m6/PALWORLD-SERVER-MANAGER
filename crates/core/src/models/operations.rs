use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Player {
    pub name: String,
    pub player_uid: String,
    pub steam_id: String,
    pub join_time: Option<String>,
    pub ping_ms: Option<u32>,
    pub is_admin: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RconResponse {
    pub success: bool,
    pub message: String,
    pub data: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Backup {
    pub id: i64,
    pub server_id: i64,
    pub backup_type: String,
    pub file_path: PathBuf,
    pub size: i64,
    pub includes_configs: bool,
    pub includes_saves: bool,
    pub verified: bool,
    pub created_at: String,
    pub label: Option<String>,
    pub notes: Option<String>,
    pub is_protected: bool,
    pub status: String,
    pub hash: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogLine {
    pub timestamp: String,
    pub level: String,
    pub message: String,
    pub source: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SchedulerTask {
    pub id: i64,
    pub server_id: i64,
    pub task_name: String,
    pub task_type: String,
    pub cron_expression: String,
    pub enabled: bool,
    pub last_run: Option<String>,
    pub next_run: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemInfo {
    pub cpu_name: String,
    pub cpu_cores: u32,
    pub cpu_usage: f32,
    pub total_memory_mb: u64,
    pub used_memory_mb: u64,
    pub available_memory_mb: u64,
    pub os_name: String,
    pub os_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessStats {
    pub pid: u32,
    pub cpu_usage: f32,
    pub memory_mb: u64,
    pub uptime_seconds: u64,
    pub thread_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallationHistoryEntry {
    pub id: i64,
    pub server_id: i64,
    pub version: String,
    pub branch: String,
    pub status: String,
    pub downloaded_size: u64,
    pub duration_seconds: u32,
    pub average_speed_bps: f64,
    pub peak_speed_bps: f64,
    pub validation_result: String,
    pub notes: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallationRecoveryState {
    pub server_id: i64,
    pub is_installing: bool,
    pub stage: String,
    pub progress: f32,
    pub status: String,
    pub bytes_downloaded: u64,
    pub bytes_total: u64,
    pub logs: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerEvent {
    pub id: i64,
    pub server_id: i64,
    pub event_type: String,
    pub message: String,
    pub details: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FirewallStatus {
    pub game_port_allowed: bool,
    pub query_port_allowed: bool,
    pub rcon_port_allowed: bool,
    pub rest_api_port_allowed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportConfigResponse {
    pub name: String,
    pub description: String,
    pub install_path: String,
    pub game_port: u16,
    pub query_port: u16,
    pub rcon_port: u16,
    pub rest_api_port: u16,
    pub max_players: u32,
    pub admin_password: String,
    pub server_password: Option<String>,
    pub public_ip: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum InstallStage {
    Preparing,
    CheckingUpdates,
    InitializingRuntime,
    Connecting,
    Authenticating,
    FetchingManifest,
    AllocatingDiskSpace,
    Downloading,
    Verifying,
    Installing,
    Finalizing,
    Completed,
    Failed,
}

impl std::fmt::Display for InstallStage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InstallStage::Preparing => write!(f, "Preparing SteamCMD"),
            InstallStage::CheckingUpdates => write!(f, "Checking SteamCMD Updates"),
            InstallStage::InitializingRuntime => write!(f, "Initializing Runtime"),
            InstallStage::Connecting => write!(f, "Connecting to Steam"),
            InstallStage::Authenticating => write!(f, "Authenticating"),
            InstallStage::FetchingManifest => write!(f, "Fetching Depot Manifest"),
            InstallStage::AllocatingDiskSpace => write!(f, "Allocating Disk Space"),
            InstallStage::Downloading => write!(f, "Downloading Files"),
            InstallStage::Verifying => write!(f, "Verifying Files"),
            InstallStage::Installing => write!(f, "Installing Files"),
            InstallStage::Finalizing => write!(f, "Finalizing Installation"),
            InstallStage::Completed => write!(f, "Completed"),
            InstallStage::Failed => write!(f, "Failed"),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct InstallState {
    pub server_id: i64,
    pub is_installing: bool,
    pub stage: InstallStage,
    pub progress: f32,
    pub status: String,
    pub bytes_downloaded: u64,
    pub bytes_total: u64,
    pub speed_bps: f64,
    pub avg_speed_bps: f64,
    pub peak_speed_bps: f64,
    pub disk_write_speed_bps: f64,
    pub disk_read_speed_bps: f64,
    pub eta_seconds: Option<u64>,
    pub cdn_server: String,
    pub log: String,
    pub elapsed_seconds: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct InstallLogPayload {
    pub server_id: i64,
    pub line: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct InstallProgressPayload {
    pub progress: Option<f32>,
    pub status: String,
    pub bytes_downloaded: u64,
    pub bytes_total: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticsResult {
    pub steam_status: String,
    pub internet_ping: String,
    pub disk_space: String,
    pub write_permissions: String,
    pub firewall_status: String,
    pub steamcmd_status: String,
    pub issues: Vec<DiagnosticIssue>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticIssue {
    pub category: String,
    pub cause: String,
    pub description: String,
    pub recommended_fix: String,
    pub one_click_repair_id: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDetectedPayload {
    pub server_id: i64,
    pub server_name: String,
    pub current_version: String,
    pub latest_version: String,
    pub release_time: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheckResult {
    pub update_available: bool,
    pub installed_build: String,
    pub latest_build: String,
    pub game_version: String,
    pub server_version: String,
}
