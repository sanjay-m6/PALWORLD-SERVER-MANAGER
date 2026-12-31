//! Isolated synthetic fixture specs for all 30 Phase 6 native WGPU screenshots.
//!
//! Strictly compiled behind `#[cfg(feature = "wizard-preview")]`. Zero real DBs,
//! zero real server files, zero passwords, zero network or SteamCMD access.

use std::collections::HashMap;
use std::path::PathBuf;

use psm_core::models::{
    InstallationReadiness, RconConfig, RestApiConfig, Server, ServerPorts, ServerStatus,
};
use psm_services::directory_validation::{DirectoryAssessment, DirectoryStatus};
use psm_services::server_import::{FieldOrigin, ImportedConfiguration, InstallationDetectionKind};
use psm_services::server_registration::{
    PortAssessment, PortCheckStatus, PortRoleAssessment, RemoteTestStatus,
};
use psm_theme::AppearanceMode;

use crate::navigation::Route;
use crate::server_wizard::state::{
    GameplayPreset, RegistrationOutcome, WizardDraft, WizardMode, WizardState, WizardStep,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WizardScenario {
    #[default]
    Method,
    ImportExisting,
    PortConflict,
    Remote,
    FinalReview,
    Compact,
    Light,
    HighContrast,
}

impl WizardScenario {
    pub fn from_name(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "import" | "import-existing" => Self::ImportExisting,
            "port-conflict" => Self::PortConflict,
            "remote" => Self::Remote,
            "review" | "final-review" => Self::FinalReview,
            "compact" => Self::Compact,
            "light" => Self::Light,
            "high-contrast" => Self::HighContrast,
            _ => Self::Method,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct WizardCaptureSpec {
    pub filename: &'static str,
    pub width: f32,
    pub height: f32,
    pub mode: AppearanceMode,
    pub high_contrast: bool,
    pub text_scale: f32,
    pub route: Route,
    pub fixture: FixtureKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixtureKind {
    MethodSelect,
    NewIdentity,
    DirectorySelection,
    DirectoryValid,
    InstallDetected,
    ImportExistingForm,
    ImportConfig,
    ImportMissingConfig,
    DuplicateRegistration,
    BranchSelection,
    NetworkSettings,
    PortConflict,
    AutoAllocatedPorts,
    GameplayPresets,
    CustomGameplay,
    AdminSettings,
    RemoteServer,
    RemoteConnectionStatus,
    FinalReview,
    RegistrationProgress,
    RegistrationSuccess,
    ImportSuccess,
    RegistrationError,
    UnsavedChanges,
    DashboardAfterRegistration,
    CompactLayout,
    StandardLayout,
    LightTheme,
    HighContrastTheme,
    UnicodeAndLongPaths,
}

pub fn capture_specs() -> Vec<WizardCaptureSpec> {
    let base = |filename: &'static str, fixture: FixtureKind| WizardCaptureSpec {
        filename,
        width: 1400.0,
        height: 900.0,
        mode: AppearanceMode::DarkGlass,
        high_contrast: false,
        text_scale: 1.0,
        route: Route::CreateServer,
        fixture,
    };

    vec![
        base("01-setup-method.png", FixtureKind::MethodSelect),
        base("02-new-server-identity.png", FixtureKind::NewIdentity),
        base(
            "03-directory-selection.png",
            FixtureKind::DirectorySelection,
        ),
        base("04-directory-validation.png", FixtureKind::DirectoryValid),
        base("05-installation-detected.png", FixtureKind::InstallDetected),
        base(
            "06-import-existing-server.png",
            FixtureKind::ImportExistingForm,
        ),
        base("07-import-configuration.png", FixtureKind::ImportConfig),
        base(
            "08-import-missing-configuration.png",
            FixtureKind::ImportMissingConfig,
        ),
        base(
            "09-duplicate-registration.png",
            FixtureKind::DuplicateRegistration,
        ),
        base("10-branch-selection.png", FixtureKind::BranchSelection),
        base("11-network-settings.png", FixtureKind::NetworkSettings),
        base("12-port-conflict.png", FixtureKind::PortConflict),
        base(
            "13-automatic-port-allocation.png",
            FixtureKind::AutoAllocatedPorts,
        ),
        base("14-gameplay-presets.png", FixtureKind::GameplayPresets),
        base("15-custom-gameplay.png", FixtureKind::CustomGameplay),
        base("16-administrator-settings.png", FixtureKind::AdminSettings),
        base("17-remote-server.png", FixtureKind::RemoteServer),
        base(
            "18-remote-connection-status.png",
            FixtureKind::RemoteConnectionStatus,
        ),
        base("19-final-review.png", FixtureKind::FinalReview),
        base(
            "20-registration-progress.png",
            FixtureKind::RegistrationProgress,
        ),
        base(
            "21-registration-success.png",
            FixtureKind::RegistrationSuccess,
        ),
        base("22-import-success.png", FixtureKind::ImportSuccess),
        base("23-registration-error.png", FixtureKind::RegistrationError),
        base("24-unsaved-changes.png", FixtureKind::UnsavedChanges),
        WizardCaptureSpec {
            route: Route::Dashboard,
            ..base(
                "25-dashboard-after-registration.png",
                FixtureKind::DashboardAfterRegistration,
            )
        },
        WizardCaptureSpec {
            width: 1024.0,
            height: 640.0,
            ..base("26-compact-1024x640.png", FixtureKind::CompactLayout)
        },
        base("27-standard-1400x900.png", FixtureKind::StandardLayout),
        WizardCaptureSpec {
            mode: AppearanceMode::LightGlass,
            ..base("28-light-theme.png", FixtureKind::LightTheme)
        },
        WizardCaptureSpec {
            mode: AppearanceMode::HighContrast,
            high_contrast: true,
            ..base("29-high-contrast.png", FixtureKind::HighContrastTheme)
        },
        WizardCaptureSpec {
            text_scale: 1.05,
            ..base(
                "30-unicode-and-long-paths.png",
                FixtureKind::UnicodeAndLongPaths,
            )
        },
    ]
}

pub fn sample_existing_server() -> Server {
    Server {
        id: 1,
        name: "Atlas Survival".to_string(),
        description: "Primary preview fixture server".to_string(),
        install_path: PathBuf::from(r"D:\PreviewServers\AtlasSurvival"),
        save_path: String::new(),
        status: ServerStatus::Stopped,
        ports: ServerPorts {
            game_port: 8211,
            query_port: 27015,
            rcon_port: 25575,
            rest_api_port: 8212,
        },
        rcon_config: RconConfig {
            enabled: false,
            password: String::new(),
        },
        rest_api_config: RestApiConfig {
            enabled: false,
            port: 8212,
        },
        max_players: 32,
        admin_password: String::new(),
        server_password: None,
        is_public: false,
        preset: "Balanced".to_string(),
        startup_args: None,
        crossplay_platforms: String::new(),
        auto_start: false,
        auto_restart_schedule: None,
        created_at: "2026-12-01T10:00:00Z".to_string(),
        last_started: None,
        config_json: "{}".to_string(),
        branch: "public".to_string(),
        host: "127.0.0.1".to_string(),
        is_remote: false,
        auto_restart: false,
        run_as_admin: false,
        optimize_ram: false,
    }
}

pub fn build_wizard_fixture(fixture: FixtureKind) -> (WizardState, Vec<Server>) {
    let mut servers = vec![sample_existing_server()];
    let mut w = WizardState::default();
    let mut draft = WizardDraft {
        display_name: "Boreal Outpost".to_string(),
        description: "Weekend co-op community world (synthetic fixture)".to_string(),
        install_path: r"D:\PreviewServers\Boreal_Outpost".to_string(),
        artwork_index: Some(1),
        game_port_raw: "8213".to_string(),
        query_port_raw: "27017".to_string(),
        rcon_port_raw: "25576".to_string(),
        rest_api_port_raw: "8214".to_string(),
        ..WizardDraft::default()
    };

    match fixture {
        FixtureKind::MethodSelect => {
            w.step = WizardStep::SelectMethod;
        }
        FixtureKind::NewIdentity => {
            w.step = WizardStep::Identity;
        }
        FixtureKind::DirectorySelection => {
            w.step = WizardStep::Directory;
        }
        FixtureKind::DirectoryValid => {
            w.step = WizardStep::Directory;
            w.dir_assessment = Some(DirectoryAssessment {
                raw_input: draft.install_path.clone(),
                normalized: PathBuf::from(&draft.install_path),
                status: DirectoryStatus::AbsentReady,
                exists: false,
                is_dir: false,
                is_empty: None,
                has_palworld_indicators: false,
                overlapping_server: None,
                disk_available_bytes: Some(284 * 1024 * 1024 * 1024),
                message: "Folder will be created during installation (not during registration). Write permission not tested.".to_string(),
                permission_uncertain: true,
            });
        }
        FixtureKind::InstallDetected | FixtureKind::ImportExistingForm => {
            draft.mode = WizardMode::ImportExisting;
            draft.install_path = r"D:\PreviewServers\LegacyGuild".to_string();
            w.step = WizardStep::DetectExisting;
            w.import_result = Some(sample_import(
                InstallationDetectionKind::ValidWithConfig,
                true,
            ));
        }
        FixtureKind::ImportConfig => {
            draft.mode = WizardMode::ImportExisting;
            draft.display_name = "Legacy Guild West".to_string();
            draft.install_path = r"D:\PreviewServers\LegacyGuild".to_string();
            w.step = WizardStep::ImportReview;
            w.import_result = Some(sample_import(
                InstallationDetectionKind::ValidWithConfig,
                true,
            ));
        }
        FixtureKind::ImportMissingConfig => {
            draft.mode = WizardMode::ImportExisting;
            draft.install_path = r"D:\PreviewServers\NoConfigSrv".to_string();
            w.step = WizardStep::DetectExisting;
            let mut imp = sample_import(InstallationDetectionKind::ValidWithoutConfig, false);
            imp.install_root = PathBuf::from(r"D:\PreviewServers\NoConfigSrv");
            imp.executable_found = Some(PathBuf::from(
                r"D:\PreviewServers\NoConfigSrv\PalServer.exe",
            ));
            w.import_result = Some(imp);
        }
        FixtureKind::DuplicateRegistration => {
            draft.mode = WizardMode::ImportExisting;
            draft.install_path = r"D:\PreviewServers\AtlasSurvival".to_string();
            w.step = WizardStep::DetectExisting;
            let mut imp = sample_import(InstallationDetectionKind::AlreadyRegistered, true);
            imp.install_root = PathBuf::from(r"D:\PreviewServers\AtlasSurvival");
            imp.existing_registration = Some((1, "Atlas Survival".to_string()));
            w.import_result = Some(imp);
        }
        FixtureKind::BranchSelection => {
            draft.mode = WizardMode::ImportExisting;
            draft.branch_detected_unknown = true;
            w.step = WizardStep::Branch;
        }
        FixtureKind::NetworkSettings | FixtureKind::StandardLayout => {
            w.step = WizardStep::Network;
            w.port_assessment = Some(PortAssessment {
                game: ok_port("Game Port", "UDP", 8213),
                query: ok_port("Query Port", "UDP", 27017),
                rcon: not_checked_port("RCON Port", "TCP", 25576),
                rest_api: not_checked_port("REST API Port", "TCP", 8214),
            });
        }
        FixtureKind::PortConflict => {
            draft.game_port_raw = "8211".to_string();
            draft.rcon_enabled = true;
            draft.rcon_port_raw = "25575".to_string();
            w.step = WizardStep::Network;
            w.port_assessment = Some(PortAssessment {
                game: PortRoleAssessment {
                    role: "Game Port",
                    protocol: "UDP",
                    port: 8211,
                    status: PortCheckStatus::ReservedByServer("Atlas Survival".to_string()),
                    suggested: Some(8213),
                },
                query: ok_port("Query Port", "UDP", 27017),
                rcon: PortRoleAssessment {
                    role: "RCON Port",
                    protocol: "TCP",
                    port: 25575,
                    status: PortCheckStatus::InUseByProcess,
                    suggested: Some(25576),
                },
                rest_api: not_checked_port("REST API Port", "TCP", 8214),
            });
        }
        FixtureKind::AutoAllocatedPorts => {
            w.step = WizardStep::Network;
            w.status_notice = Some("Suggested available ports applied.".to_string());
            w.port_assessment = Some(PortAssessment {
                game: ok_port("Game Port", "UDP", 8213),
                query: ok_port("Query Port", "UDP", 27017),
                rcon: ok_port("RCON Port", "TCP", 25576),
                rest_api: ok_port("REST API Port", "TCP", 8214),
            });
        }
        FixtureKind::GameplayPresets | FixtureKind::LightTheme | FixtureKind::HighContrastTheme => {
            draft.preset = GameplayPreset::Casual;
            draft.custom_exp_rate = "2.0".to_string();
            draft.custom_capture_rate = "1.5".to_string();
            draft.custom_gather_rate = "2.0".to_string();
            w.step = WizardStep::Gameplay;
        }
        FixtureKind::CustomGameplay => {
            draft.preset = GameplayPreset::Custom;
            draft.custom_modified = true;
            draft.custom_exp_rate = "3.0".to_string();
            draft.custom_capture_rate = "1.8".to_string();
            draft.custom_gather_rate = "2.5".to_string();
            draft.custom_difficulty = "Hard".to_string();
            draft.max_players_raw = "24".to_string();
            w.step = WizardStep::Gameplay;
        }
        FixtureKind::AdminSettings => {
            draft.rcon_enabled = true;
            draft.rest_api_enabled = true;
            draft.admin_password = "placeholder-masked-only".to_string();
            draft.admin_password_revealed = false;
            draft.server_password = "join-masked-only".to_string();
            draft.server_password_revealed = false;
            w.step = WizardStep::Security;
        }
        FixtureKind::RemoteServer => {
            draft.mode = WizardMode::RegisterRemote;
            draft.display_name = "EU-Central Guild Node".to_string();
            draft.host = "pal-eu.example.net".to_string();
            draft.game_port_raw = "8211".to_string();
            draft.rest_api_enabled = true;
            w.step = WizardStep::RemoteConnection;
        }
        FixtureKind::RemoteConnectionStatus => {
            draft.mode = WizardMode::RegisterRemote;
            draft.display_name = "EU-Central Guild Node".to_string();
            draft.host = "pal-eu.example.net".to_string();
            draft.rest_api_enabled = true;
            w.step = WizardStep::RemoteConnection;
            w.remote_test_status = RemoteTestStatus::TimedOut;
        }
        FixtureKind::FinalReview | FixtureKind::CompactLayout => {
            draft.rcon_enabled = true;
            draft.admin_password = "placeholder-masked-only".to_string();
            w.step = WizardStep::FinalReview;
            w.dir_assessment = Some(DirectoryAssessment {
                raw_input: draft.install_path.clone(),
                normalized: PathBuf::from(&draft.install_path),
                status: DirectoryStatus::AbsentReady,
                exists: false,
                is_dir: false,
                is_empty: None,
                has_palworld_indicators: false,
                overlapping_server: None,
                disk_available_bytes: Some(284 * 1024 * 1024 * 1024),
                message: "Directory ready.".to_string(),
                permission_uncertain: true,
            });
            w.port_assessment = Some(PortAssessment {
                game: ok_port("Game Port", "UDP", 8213),
                query: ok_port("Query Port", "UDP", 27017),
                rcon: ok_port("RCON Port", "TCP", 25576),
                rest_api: not_checked_port("REST API Port", "TCP", 8214),
            });
        }
        FixtureKind::RegistrationProgress => {
            w.step = WizardStep::Registering;
            w.submitting = true;
        }
        FixtureKind::RegistrationSuccess => {
            let mut srv = sample_existing_server();
            srv.id = 2;
            srv.name = "Boreal Outpost".to_string();
            srv.install_path = PathBuf::from(r"D:\PreviewServers\Boreal_Outpost");
            w.outcome = Some(RegistrationOutcome {
                server: srv,
                mode: WizardMode::CreateLocal,
                readiness: InstallationReadiness::InstallationRequired,
                remote_verified: false,
                sync_warning: None,
            });
            w.step = WizardStep::Completed;
        }
        FixtureKind::ImportSuccess => {
            let mut srv = sample_existing_server();
            srv.id = 3;
            srv.name = "Legacy Guild West".to_string();
            srv.install_path = PathBuf::from(r"D:\PreviewServers\LegacyGuild");
            w.outcome = Some(RegistrationOutcome {
                server: srv,
                mode: WizardMode::ImportExisting,
                readiness: InstallationReadiness::ExistingDetected,
                remote_verified: false,
                sync_warning: None,
            });
            w.step = WizardStep::Completed;
        }
        FixtureKind::RegistrationError => {
            w.step = WizardStep::FinalReview;
            w.registration_error = Some(
                "SQLite transaction rolled back: database is locked by another process (preview fixture)."
                    .to_string(),
            );
        }
        FixtureKind::UnsavedChanges => {
            w.step = WizardStep::Identity;
            w.discard_target = Some(Route::Dashboard);
        }
        FixtureKind::DashboardAfterRegistration => {
            let mut added = sample_existing_server();
            added.id = 2;
            added.name = "Boreal Outpost".to_string();
            added.install_path = PathBuf::from(r"D:\PreviewServers\Boreal_Outpost");
            added.ports = ServerPorts {
                game_port: 8213,
                query_port: 27017,
                rcon_port: 25576,
                rest_api_port: 8214,
            };
            servers.push(added);
        }
        FixtureKind::UnicodeAndLongPaths => {
            draft.display_name =
                "தமிழ் Palworld Dedicated Survival Cluster — Guild Alpha".to_string();
            draft.install_path = r"D:\Games\Community Dedicated Servers\Palworld データ Folder\தமிழ்_Palworld_Guild_Alpha".to_string();
            w.step = WizardStep::Directory;
            w.dir_assessment = Some(DirectoryAssessment {
                raw_input: draft.install_path.clone(),
                normalized: PathBuf::from(&draft.install_path),
                status: DirectoryStatus::AbsentReady,
                exists: false,
                is_dir: false,
                is_empty: None,
                has_palworld_indicators: false,
                overlapping_server: None,
                disk_available_bytes: Some(512 * 1024 * 1024 * 1024),
                message: "Unicode path with spaces validated safely (read-only).".to_string(),
                permission_uncertain: true,
            });
        }
    }

    w.draft = draft;
    (w, servers)
}

fn ok_port(role: &'static str, protocol: &'static str, port: u16) -> PortRoleAssessment {
    PortRoleAssessment {
        role,
        protocol,
        port,
        status: PortCheckStatus::Available,
        suggested: None,
    }
}

fn not_checked_port(role: &'static str, protocol: &'static str, port: u16) -> PortRoleAssessment {
    PortRoleAssessment {
        role,
        protocol,
        port,
        status: PortCheckStatus::NotChecked,
        suggested: None,
    }
}

fn sample_import(detection: InstallationDetectionKind, with_cfg: bool) -> ImportedConfiguration {
    let mut origins = HashMap::new();
    if with_cfg {
        origins.insert("name", FieldOrigin::Imported);
        origins.insert("game_port", FieldOrigin::Imported);
        origins.insert("max_players", FieldOrigin::Imported);
        origins.insert("admin_password", FieldOrigin::Imported);
    }
    ImportedConfiguration {
        detection,
        install_root: PathBuf::from(r"D:\PreviewServers\LegacyGuild"),
        executable_found: Some(PathBuf::from(r"D:\PreviewServers\LegacyGuild\PalServer.exe")),
        config_path: with_cfg.then(|| {
            PathBuf::from(
                r"D:\PreviewServers\LegacyGuild\Pal\Saved\Config\WindowsServer\PalWorldSettings.ini",
            )
        }),
        saved_world_present: with_cfg,
        detected_platform: "Windows",
        branch: None,
        build_id: Some("24181105".to_string()),
        existing_registration: None,
        server_name: with_cfg.then(|| "Legacy Guild West".to_string()),
        description: with_cfg.then(|| "Preserved community world, nightly saves".to_string()),
        max_players: with_cfg.then_some(24),
        game_port: with_cfg.then_some(8221),
        query_port: with_cfg.then_some(27025),
        rcon_enabled: with_cfg.then_some(true),
        rcon_port: with_cfg.then_some(25585),
        rest_api_enabled: with_cfg.then_some(false),
        rest_api_port: with_cfg.then_some(8222),
        public_ip: None,
        admin_password: None,
        server_password: None,
        admin_password_configured: with_cfg,
        server_password_configured: false,
        unknown_keys_count: if with_cfg { 14 } else { 0 },
        malformed_warning: None,
        field_origins: origins,
        evidence: if with_cfg {
            vec![
                "PalServer dedicated executable found.".to_string(),
                "PalWorldSettings.ini found (read-only).".to_string(),
                "Existing saved world data detected (will be preserved).".to_string(),
                "Steam appmanifest build 24181105 detected.".to_string(),
            ]
        } else {
            vec![
                "PalServer dedicated executable found.".to_string(),
                "No PalWorldSettings.ini found yet.".to_string(),
            ]
        },
    }
}
