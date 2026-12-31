//! Typed state model for the shared Phase 6 creation, import, and remote registration wizard.
//!
//! Sensitive passwords (`admin_password`, `server_password`) are strictly excluded from
//! `SanitizedDraftSnapshot`, logs, events, and review summaries.

use psm_core::models::{InstallationReadiness, Server, ServerPorts, ServerRegistrationSpec};
use psm_services::directory_validation::DirectoryAssessment;
use psm_services::server_import::ImportedConfiguration;
use psm_services::server_registration::{PortAssessment, RemoteTestStatus};

use crate::navigation::Route;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WizardMode {
    #[default]
    CreateLocal,
    ImportExisting,
    RegisterRemote,
}

impl WizardMode {
    pub const fn label(self) -> &'static str {
        match self {
            WizardMode::CreateLocal => "Create New Server",
            WizardMode::ImportExisting => "Import Existing Server",
            WizardMode::RegisterRemote => "Connect Remote Server",
        }
    }

    pub const fn final_action_label(self) -> &'static str {
        match self {
            WizardMode::CreateLocal => "Register Server",
            WizardMode::ImportExisting => "Import Server",
            WizardMode::RegisterRemote => "Register Remote Server",
        }
    }

    pub const fn steps(self) -> &'static [WizardStep] {
        match self {
            WizardMode::CreateLocal => &[
                WizardStep::SelectMethod,
                WizardStep::Identity,
                WizardStep::Directory,
                WizardStep::Branch,
                WizardStep::Network,
                WizardStep::Gameplay,
                WizardStep::Security,
                WizardStep::FinalReview,
            ],
            WizardMode::ImportExisting => &[
                WizardStep::SelectMethod,
                WizardStep::DetectExisting,
                WizardStep::ImportReview,
                WizardStep::Branch,
                WizardStep::Network,
                WizardStep::Security,
                WizardStep::FinalReview,
            ],
            WizardMode::RegisterRemote => &[
                WizardStep::SelectMethod,
                WizardStep::RemoteConnection,
                WizardStep::Security,
                WizardStep::FinalReview,
            ],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WizardStep {
    #[default]
    SelectMethod,
    Identity,
    Directory,
    DetectExisting,
    ImportReview,
    Branch,
    Network,
    Gameplay,
    Security,
    RemoteConnection,
    FinalReview,
    Registering,
    Completed,
}

impl WizardStep {
    pub const fn label(self) -> &'static str {
        match self {
            WizardStep::SelectMethod => "Setup Method",
            WizardStep::Identity => "Server Identity",
            WizardStep::Directory => "Install Folder",
            WizardStep::DetectExisting => "Detect Server",
            WizardStep::ImportReview => "Import Review",
            WizardStep::Branch => "Server Branch",
            WizardStep::Network => "Network & Ports",
            WizardStep::Gameplay => "Gameplay Preset",
            WizardStep::Security => "Security & Startup",
            WizardStep::RemoteConnection => "Remote Endpoint",
            WizardStep::FinalReview => "Final Review",
            WizardStep::Registering => "Registering",
            WizardStep::Completed => "Complete",
        }
    }

    pub const fn subtitle(self) -> &'static str {
        match self {
            WizardStep::SelectMethod => "Choose how to add a server",
            WizardStep::Identity => "Name, notes & artwork",
            WizardStep::Directory => "Select target folder",
            WizardStep::DetectExisting => "Find PalServer root",
            WizardStep::ImportReview => "Read-only INI summary",
            WizardStep::Branch => "Deployment channel",
            WizardStep::Network => "Ports & conflicts",
            WizardStep::Gameplay => "Preset & rates",
            WizardStep::Security => "Access & startup",
            WizardStep::RemoteConnection => "Host & connectivity",
            WizardStep::FinalReview => "Confirm registration",
            WizardStep::Registering => "Saving to database",
            WizardStep::Completed => "Ready for next step",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GameplayPreset {
    Casual,
    #[default]
    Balanced,
    Performance,
    PvP,
    Hardcore,
    Custom,
}

impl GameplayPreset {
    pub const ALL: &'static [GameplayPreset] = &[
        GameplayPreset::Casual,
        GameplayPreset::Balanced,
        GameplayPreset::Performance,
        GameplayPreset::PvP,
        GameplayPreset::Hardcore,
        GameplayPreset::Custom,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            GameplayPreset::Casual => "Casual",
            GameplayPreset::Balanced => "Balanced",
            GameplayPreset::Performance => "Performance",
            GameplayPreset::PvP => "PvP",
            GameplayPreset::Hardcore => "Hardcore",
            GameplayPreset::Custom => "Custom",
        }
    }

    pub const fn description(self) -> &'static str {
        match self {
            GameplayPreset::Casual => "2× XP, higher capture rate, zero death penalty, no raids.",
            GameplayPreset::Balanced => "Standard official dedicated server gameplay rates.",
            GameplayPreset::Performance => {
                "Conservative spawns, lower drop limits, and 16-player default cap."
            }
            GameplayPreset::PvP => "Competitive player-vs-player with item and gear drops.",
            GameplayPreset::Hardcore => {
                "0.5× XP, harsher survival rates, raids, and full death penalty."
            }
            GameplayPreset::Custom => "Manually tune basic gameplay parameters.",
        }
    }
}

/// Non-sensitive draft snapshot safe for serialization or diagnostic inspection.
/// Strictly excludes passwords and private tokens.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct SanitizedDraftSnapshot {
    pub schema_version: u8,
    pub mode: &'static str,
    pub display_name: String,
    pub description: String,
    pub install_path: String,
    pub branch: String,
    pub preset: String,
    pub game_port: String,
    pub query_port: String,
    pub rcon_enabled: bool,
    pub rcon_port: String,
    pub rest_api_enabled: bool,
    pub rest_api_port: String,
    pub max_players: String,
    pub host: String,
    pub is_public: bool,
    pub auto_start: bool,
    pub auto_restart: bool,
}

#[derive(Debug, Clone)]
pub struct WizardDraft {
    pub mode: WizardMode,
    pub display_name: String,
    pub description: String,
    pub artwork_index: Option<u8>,
    pub install_path: String,
    pub path_manually_edited: bool,
    pub branch: String,
    pub branch_detected_unknown: bool,

    // Network (raw strings allow incomplete typing states cleanly)
    pub host: String,
    pub game_port_raw: String,
    pub query_port_raw: String,
    pub rcon_enabled: bool,
    pub rcon_port_raw: String,
    pub rest_api_enabled: bool,
    pub rest_api_port_raw: String,

    // Gameplay
    pub preset: GameplayPreset,
    pub custom_exp_rate: String,
    pub custom_capture_rate: String,
    pub custom_gather_rate: String,
    pub custom_difficulty: String,
    pub max_players_raw: String,
    pub custom_modified: bool,

    // Security & Startup (never serialized in plain drafts)
    pub admin_password: String,
    pub admin_password_revealed: bool,
    pub server_password: String,
    pub server_password_revealed: bool,
    pub is_public: bool,
    pub auto_start: bool,
    pub auto_restart: bool,
    pub run_as_admin: bool,
    pub optimize_ram: bool,
}

impl Default for WizardDraft {
    fn default() -> Self {
        Self {
            mode: WizardMode::CreateLocal,
            display_name: String::new(),
            description: String::new(),
            artwork_index: None,
            install_path: String::new(),
            path_manually_edited: false,
            branch: "public".to_string(),
            branch_detected_unknown: false,
            host: "127.0.0.1".to_string(),
            game_port_raw: "8211".to_string(),
            query_port_raw: "27015".to_string(),
            rcon_enabled: false,
            rcon_port_raw: "25575".to_string(),
            rest_api_enabled: false,
            rest_api_port_raw: "8212".to_string(),
            preset: GameplayPreset::Balanced,
            custom_exp_rate: "1.0".to_string(),
            custom_capture_rate: "1.0".to_string(),
            custom_gather_rate: "1.0".to_string(),
            custom_difficulty: "None".to_string(),
            max_players_raw: "32".to_string(),
            custom_modified: false,
            admin_password: String::new(),
            admin_password_revealed: false,
            server_password: String::new(),
            server_password_revealed: false,
            is_public: false,
            auto_start: false,
            auto_restart: false,
            run_as_admin: false,
            optimize_ram: false,
        }
    }
}

impl WizardDraft {
    pub fn has_meaningful_edits(&self) -> bool {
        !self.display_name.trim().is_empty()
            || !self.description.trim().is_empty()
            || !self.install_path.trim().is_empty()
            || !self.admin_password.is_empty()
            || !self.server_password.is_empty()
            || self.custom_modified
            || (self.mode == WizardMode::RegisterRemote
                && self.host.trim() != "127.0.0.1"
                && !self.host.trim().is_empty())
    }

    /// Exports strictly non-sensitive draft metadata (never includes passwords).
    #[allow(dead_code)]
    pub fn to_sanitized_snapshot(&self) -> SanitizedDraftSnapshot {
        SanitizedDraftSnapshot {
            schema_version: 1,
            mode: match self.mode {
                WizardMode::CreateLocal => "create_local",
                WizardMode::ImportExisting => "import_existing",
                WizardMode::RegisterRemote => "register_remote",
            },
            display_name: self.display_name.clone(),
            description: self.description.clone(),
            install_path: self.install_path.clone(),
            branch: self.branch.clone(),
            preset: self.preset.label().to_string(),
            game_port: self.game_port_raw.clone(),
            query_port: self.query_port_raw.clone(),
            rcon_enabled: self.rcon_enabled,
            rcon_port: self.rcon_port_raw.clone(),
            rest_api_enabled: self.rest_api_enabled,
            rest_api_port: self.rest_api_port_raw.clone(),
            max_players: self.max_players_raw.clone(),
            host: self.host.clone(),
            is_public: self.is_public,
            auto_start: self.auto_start,
            auto_restart: self.auto_restart,
        }
    }

    pub fn parsed_ports(&self) -> Option<ServerPorts> {
        let g = parse_port(&self.game_port_raw)?;
        let q = parse_port(&self.query_port_raw)?;
        let rc = if self.rcon_enabled {
            parse_port(&self.rcon_port_raw)?
        } else {
            parse_port(&self.rcon_port_raw).unwrap_or(25575)
        };
        let rs = if self.rest_api_enabled {
            parse_port(&self.rest_api_port_raw)?
        } else {
            parse_port(&self.rest_api_port_raw).unwrap_or(8212)
        };
        Some(ServerPorts {
            game_port: g,
            query_port: q,
            rcon_port: rc,
            rest_api_port: rs,
        })
    }

    pub fn build_registration_spec(
        &self,
        readiness: InstallationReadiness,
    ) -> ServerRegistrationSpec {
        let ports = self.parsed_ports().unwrap_or(ServerPorts {
            game_port: 8211,
            query_port: 27015,
            rcon_port: 25575,
            rest_api_port: 8212,
        });
        let max_players = self
            .max_players_raw
            .trim()
            .parse::<u32>()
            .unwrap_or(32)
            .clamp(1, 128);
        let is_remote = self.mode == WizardMode::RegisterRemote;
        let is_import = self.mode == WizardMode::ImportExisting;

        ServerRegistrationSpec {
            name: self.display_name.trim().to_string(),
            description: self.description.trim().to_string(),
            install_path: if is_remote {
                String::new()
            } else {
                self.install_path.trim().trim_matches('"').to_string()
            },
            save_path: String::new(),
            branch: if self.branch.trim().is_empty() {
                "public".to_string()
            } else {
                self.branch.trim().to_string()
            },
            preset: self.preset.label().to_string(),
            game_port: ports.game_port,
            query_port: ports.query_port,
            rcon_port: ports.rcon_port,
            rcon_enabled: self.rcon_enabled,
            rest_api_port: ports.rest_api_port,
            rest_api_enabled: self.rest_api_enabled,
            max_players,
            admin_password: self.admin_password.clone(),
            server_password: (!self.server_password.is_empty())
                .then(|| self.server_password.clone()),
            is_public: self.is_public,
            auto_start: !is_remote && self.auto_start,
            auto_restart: !is_remote && self.auto_restart,
            run_as_admin: !is_remote && self.run_as_admin,
            optimize_ram: !is_remote && self.optimize_ram,
            startup_args: None,
            host: if is_remote {
                self.host.trim().to_string()
            } else {
                "127.0.0.1".to_string()
            },
            is_remote,
            is_import,
            artwork_index: self.artwork_index,
            readiness,
        }
    }
}

pub fn parse_port(raw: &str) -> Option<u16> {
    let trimmed = raw.trim();
    let p = trimmed.parse::<u16>().ok()?;
    (p >= 1).then_some(p)
}

#[derive(Debug, Clone)]
pub struct RegistrationOutcome {
    pub server: Server,
    pub mode: WizardMode,
    pub readiness: InstallationReadiness,
    pub remote_verified: bool,
    pub sync_warning: Option<String>,
}

#[derive(Debug, Default)]
pub struct WizardState {
    pub draft: WizardDraft,
    pub step: WizardStep,
    pub step_error: Option<String>,
    pub dir_assessment: Option<DirectoryAssessment>,
    pub dir_checking: bool,
    pub dir_attempt_id: u64,
    pub import_result: Option<ImportedConfiguration>,
    pub import_scanning: bool,
    pub import_attempt_id: u64,
    pub port_assessment: Option<PortAssessment>,
    pub ports_checking: bool,
    pub port_attempt_id: u64,
    pub remote_test_status: RemoteTestStatus,
    pub remote_testing: bool,
    pub remote_attempt_id: u64,
    pub submitting: bool,
    pub registration_error: Option<String>,
    pub outcome: Option<RegistrationOutcome>,
    pub discard_target: Option<Route>,
    pub pending_preset_overwrite: Option<GameplayPreset>,
    pub pending_method_switch: Option<WizardMode>,
    pub status_notice: Option<String>,
}

impl WizardState {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn is_dirty(&self) -> bool {
        !matches!(self.step, WizardStep::Completed | WizardStep::Registering)
            && self.draft.has_meaningful_edits()
    }

    pub fn step_index_in_mode(&self) -> (usize, usize) {
        let seq = self.draft.mode.steps();
        let idx = seq
            .iter()
            .position(|&s| s == self.step)
            .unwrap_or(seq.len().saturating_sub(1));
        (idx, seq.len())
    }

    pub fn can_go_back(&self) -> bool {
        let (idx, _) = self.step_index_in_mode();
        idx > 0 && !matches!(self.step, WizardStep::Registering | WizardStep::Completed)
    }

    pub fn next_step(&self) -> Option<WizardStep> {
        let seq = self.draft.mode.steps();
        let idx = seq.iter().position(|&s| s == self.step)?;
        seq.get(idx + 1).copied()
    }

    pub fn prev_step(&self) -> Option<WizardStep> {
        let seq = self.draft.mode.steps();
        let idx = seq.iter().position(|&s| s == self.step)?;
        idx.checked_sub(1).and_then(|i| seq.get(i).copied())
    }

    pub fn resolved_readiness(&self) -> InstallationReadiness {
        match self.draft.mode {
            WizardMode::CreateLocal => InstallationReadiness::InstallationRequired,
            WizardMode::ImportExisting => match self.import_result.as_ref().map(|r| r.detection) {
                Some(psm_services::server_import::InstallationDetectionKind::ValidWithConfig)
                | Some(
                    psm_services::server_import::InstallationDetectionKind::ValidWithoutConfig,
                )
                | Some(psm_services::server_import::InstallationDetectionKind::ValidNoSavedWorld) => {
                    InstallationReadiness::ExistingDetected
                }
                Some(psm_services::server_import::InstallationDetectionKind::Partial) => {
                    InstallationReadiness::InstallationIncomplete
                }
                _ => InstallationReadiness::Unknown,
            },
            WizardMode::RegisterRemote => InstallationReadiness::RemoteRegistration,
        }
    }
}
