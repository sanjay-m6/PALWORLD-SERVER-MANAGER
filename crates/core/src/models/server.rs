use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ServerStatus {
    Stopped,
    Starting,
    Running,
    Online,
    Stopping,
    Crashed,
    Updating,
    Restarting,
}

impl std::fmt::Display for ServerStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ServerStatus::Stopped => write!(f, "stopped"),
            ServerStatus::Starting => write!(f, "starting"),
            ServerStatus::Running => write!(f, "running"),
            ServerStatus::Online => write!(f, "online"),
            ServerStatus::Stopping => write!(f, "stopping"),
            ServerStatus::Crashed => write!(f, "crashed"),
            ServerStatus::Updating => write!(f, "updating"),
            ServerStatus::Restarting => write!(f, "restarting"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Server {
    pub id: i64,
    pub name: String,
    pub description: String,
    pub install_path: PathBuf,
    pub save_path: String,
    pub status: ServerStatus,
    pub ports: ServerPorts,
    pub rcon_config: RconConfig,
    pub rest_api_config: RestApiConfig,
    pub max_players: u32,
    pub admin_password: String,
    pub server_password: Option<String>,
    pub is_public: bool,
    pub preset: String,
    pub startup_args: Option<String>,
    pub crossplay_platforms: String,
    pub auto_start: bool,
    pub auto_restart_schedule: Option<String>,
    pub created_at: String,
    pub last_started: Option<String>,
    pub config_json: String,
    pub branch: String,
    pub host: String,
    pub is_remote: bool,
    pub auto_restart: bool,
    pub run_as_admin: bool,
    pub optimize_ram: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerPorts {
    pub game_port: u16,
    pub query_port: u16,
    pub rcon_port: u16,
    pub rest_api_port: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RconConfig {
    pub enabled: bool,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestApiConfig {
    pub enabled: bool,
    pub port: u16,
}

fn default_query_port() -> u16 {
    27015
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateServerRequest {
    pub name: String,
    pub description: Option<String>,
    pub install_path: String,
    pub preset: String,
    pub game_port: u16,
    #[serde(default = "default_query_port")]
    pub query_port: u16,
    pub rcon_port: u16,
    pub rest_api_port: u16,
    pub max_players: u32,
    pub admin_password: String,
    pub server_password: Option<String>,
    pub is_public: bool,
    pub auto_start: bool,
    pub host: Option<String>,
    pub is_remote: Option<bool>,
    pub is_import: Option<bool>,
    pub auto_restart: Option<bool>,
    pub run_as_admin: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtendedServerDetails {
    pub server_id: i64,
    pub is_installed: bool,
    pub build_id: String,
    pub branch: String,
    pub install_size_bytes: u64,
    pub save_size_bytes: u64,
    pub mod_count: u32,
    pub rcon_status: String,
    pub rest_api_status: String,
    pub disk_free_bytes: u64,
    pub disk_total_bytes: u64,
    pub game_version: String,
    pub server_version: String,
}

/// Installation readiness recorded at registration time (Phase 6 → Phase 7 handoff).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum InstallationReadiness {
    #[default]
    InstallationRequired,
    ExistingDetected,
    InstallationIncomplete,
    InstallationVerified,
    RemoteRegistration,
    Unknown,
}

impl InstallationReadiness {
    pub const fn as_str(self) -> &'static str {
        match self {
            InstallationReadiness::InstallationRequired => "installation_required",
            InstallationReadiness::ExistingDetected => "existing_detected",
            InstallationReadiness::InstallationIncomplete => "installation_incomplete",
            InstallationReadiness::InstallationVerified => "installation_verified",
            InstallationReadiness::RemoteRegistration => "remote_registration",
            InstallationReadiness::Unknown => "unknown",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            InstallationReadiness::InstallationRequired => "Installation required",
            InstallationReadiness::ExistingDetected => "Existing installation detected",
            InstallationReadiness::InstallationIncomplete => "Installation incomplete",
            InstallationReadiness::InstallationVerified => "Installation verified",
            InstallationReadiness::RemoteRegistration => "Remote registration",
            InstallationReadiness::Unknown => "Unknown installation state",
        }
    }
}

/// Typed, DB-only server registration specification used by the Phase 6 wizard.
/// Preserves compatibility with legacy `CreateServerRequest` callers while capturing
/// `branch`, `rcon_enabled`, `rest_api_enabled`, `save_path`, `startup_args`, and `optimize_ram`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerRegistrationSpec {
    pub name: String,
    pub description: String,
    pub install_path: String,
    pub save_path: String,
    pub branch: String,
    pub preset: String,
    pub game_port: u16,
    pub query_port: u16,
    pub rcon_port: u16,
    pub rcon_enabled: bool,
    pub rest_api_port: u16,
    pub rest_api_enabled: bool,
    pub max_players: u32,
    pub admin_password: String,
    pub server_password: Option<String>,
    pub is_public: bool,
    pub auto_start: bool,
    pub auto_restart: bool,
    pub run_as_admin: bool,
    pub optimize_ram: bool,
    pub startup_args: Option<String>,
    pub host: String,
    pub is_remote: bool,
    pub is_import: bool,
    pub artwork_index: Option<u8>,
    pub readiness: InstallationReadiness,
}
