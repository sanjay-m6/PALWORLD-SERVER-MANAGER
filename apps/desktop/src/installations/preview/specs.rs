//! Synthetic in-memory fixture specs for all 35 Phase 7 native WGPU screenshots.
//! Never accesses real SteamCMD, real server files, network, or production SQLite.

use std::collections::VecDeque;
use std::path::PathBuf;

use psm_core::models::{
    DiagnosticIssue, DiagnosticsResult, InstallationHistoryEntry, InstallationReadiness,
    RconConfig, RestApiConfig, Server, ServerPorts, ServerStatus,
};
use psm_services::installation_engine::{
    BoundedConsoleBuffer, InstallationJobSnapshot, LogSeverity, OperationKind, PreflightCheckItem,
    PreflightReport, PreflightStatus, QueuedJobSummary, TaskLifecycle,
};
use psm_services::installation_manager::RecoveryRecordSummary;
use psm_services::steamcmd_engine::{SteamCmdDiscovery, SteamCmdSource, SteamCmdStatus};
use psm_theme::AppearanceMode;

use crate::installations::state::{
    ConfirmInstallAction, InstallTab, InstallationsState, UpdateStatusBadge,
};
use crate::navigation::Route;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InstallScenario {
    #[default]
    Overview,
    Downloading,
    HighVolumeConsole,
    InterruptedRecovery,
    Queue,
    SteamCmdMissing,
    Compact,
    Light,
    HighContrast,
    SafeMode,
}

impl InstallScenario {
    pub fn from_name(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "downloading" => Self::Downloading,
            "high-volume-console" | "console" => Self::HighVolumeConsole,
            "interrupted-recovery" | "recovery" => Self::InterruptedRecovery,
            "queue" => Self::Queue,
            "steamcmd-missing" => Self::SteamCmdMissing,
            "compact" => Self::Compact,
            "light" => Self::Light,
            "high-contrast" => Self::HighContrast,
            "safe-mode" => Self::SafeMode,
            _ => Self::Overview,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct InstallCaptureSpec {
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
    Overview,
    SteamCmdMissing,
    SteamCmdDetected,
    SteamCmdPreparing,
    Preflight,
    ExistingProtected,
    InsufficientStorage,
    Preparing,
    Connecting,
    Downloading,
    DownloadStats,
    DownloadSpeedChart,
    LiveConsole,
    ConsoleExpanded,
    Queue,
    MultipleInstalls,
    VerifyingFiles,
    Success,
    Failure,
    CancelConfirm,
    Cancelled,
    InterruptedRecovery,
    Retry,
    UpdateAvailable,
    UpdateInProgress,
    ValidationConfirm,
    History,
    Diagnostics,
    DashboardProgress,
    RemoteRestriction,
    Compact,
    Standard,
    LightTheme,
    HighContrast,
    SafeMode,
}

pub fn capture_specs() -> Vec<InstallCaptureSpec> {
    let b = |filename: &'static str, fixture: FixtureKind| InstallCaptureSpec {
        filename,
        width: 1400.0,
        height: 900.0,
        mode: AppearanceMode::DarkGlass,
        high_contrast: false,
        text_scale: 1.0,
        route: Route::Installations,
        fixture,
    };

    vec![
        b("01-installations-overview.png", FixtureKind::Overview),
        b("02-steamcmd-missing.png", FixtureKind::SteamCmdMissing),
        b("03-steamcmd-detected.png", FixtureKind::SteamCmdDetected),
        b(
            "04-steamcmd-preparation.png",
            FixtureKind::SteamCmdPreparing,
        ),
        b("05-installation-preflight.png", FixtureKind::Preflight),
        b(
            "06-existing-installation-protected.png",
            FixtureKind::ExistingProtected,
        ),
        b(
            "07-insufficient-storage.png",
            FixtureKind::InsufficientStorage,
        ),
        b("08-installation-preparing.png", FixtureKind::Preparing),
        b("09-installation-connecting.png", FixtureKind::Connecting),
        b("10-installation-downloading.png", FixtureKind::Downloading),
        b("11-download-statistics.png", FixtureKind::DownloadStats),
        b(
            "12-download-speed-chart.png",
            FixtureKind::DownloadSpeedChart,
        ),
        b("13-live-steamcmd-console.png", FixtureKind::LiveConsole),
        b("14-console-expanded.png", FixtureKind::ConsoleExpanded),
        b("15-installation-queue.png", FixtureKind::Queue),
        b(
            "16-multiple-installations.png",
            FixtureKind::MultipleInstalls,
        ),
        b("17-verifying-files.png", FixtureKind::VerifyingFiles),
        b("18-installation-success.png", FixtureKind::Success),
        b("19-installation-failure.png", FixtureKind::Failure),
        b(
            "20-cancellation-confirmation.png",
            FixtureKind::CancelConfirm,
        ),
        b("21-installation-cancelled.png", FixtureKind::Cancelled),
        b(
            "22-interrupted-recovery.png",
            FixtureKind::InterruptedRecovery,
        ),
        b("23-retry-installation.png", FixtureKind::Retry),
        b("24-update-available.png", FixtureKind::UpdateAvailable),
        b("25-update-in-progress.png", FixtureKind::UpdateInProgress),
        b(
            "26-validation-confirmation.png",
            FixtureKind::ValidationConfirm,
        ),
        b("27-installation-history.png", FixtureKind::History),
        b("28-installation-diagnostics.png", FixtureKind::Diagnostics),
        InstallCaptureSpec {
            route: Route::Dashboard,
            ..b(
                "29-dashboard-installation-progress.png",
                FixtureKind::DashboardProgress,
            )
        },
        b(
            "30-remote-server-restriction.png",
            FixtureKind::RemoteRestriction,
        ),
        InstallCaptureSpec {
            width: 1024.0,
            height: 640.0,
            ..b("31-compact-1024x640.png", FixtureKind::Compact)
        },
        b("32-standard-1400x900.png", FixtureKind::Standard),
        InstallCaptureSpec {
            mode: AppearanceMode::LightGlass,
            ..b("33-light-theme.png", FixtureKind::LightTheme)
        },
        InstallCaptureSpec {
            mode: AppearanceMode::HighContrast,
            high_contrast: true,
            ..b("34-high-contrast.png", FixtureKind::HighContrast)
        },
        InstallCaptureSpec {
            mode: AppearanceMode::DarkOpaqueFallback,
            ..b("35-safe-mode.png", FixtureKind::SafeMode)
        },
    ]
}

fn srv(id: i64, name: &str, path: &str, branch: &str, is_remote: bool, host: &str) -> Server {
    Server {
        id,
        name: name.to_string(),
        description: "Synthetic preview server".to_string(),
        install_path: PathBuf::from(path),
        save_path: String::new(),
        status: ServerStatus::Stopped,
        ports: ServerPorts {
            game_port: 8211 + (id as u16) * 2,
            query_port: 27015 + (id as u16) * 2,
            rcon_port: 25575 + id as u16,
            rest_api_port: 8212 + (id as u16) * 2,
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
        created_at: "2026-12-20T09:00:00Z".to_string(),
        last_started: None,
        config_json: "{}".to_string(),
        branch: branch.to_string(),
        host: host.to_string(),
        is_remote,
        auto_restart: false,
        run_as_admin: false,
        optimize_ram: false,
    }
}

fn ready_steamcmd() -> SteamCmdDiscovery {
    SteamCmdDiscovery {
        status: SteamCmdStatus::Detected,
        executable_path: Some(PathBuf::from(r"D:\PreviewTools\steamcmd\steamcmd.exe")),
        working_dir: Some(PathBuf::from(r"D:\PreviewTools\steamcmd")),
        source: SteamCmdSource::AppManaged,
        platform: "Windows",
        message: "Executable located and structurally valid (synthetic preview).".to_string(),
        supports_auto_bootstrap: true,
    }
}

fn missing_steamcmd() -> SteamCmdDiscovery {
    SteamCmdDiscovery {
        status: SteamCmdStatus::NotFound,
        executable_path: None,
        working_dir: None,
        source: SteamCmdSource::None,
        platform: "Windows",
        message: "SteamCMD is required to download and update local Palworld dedicated servers."
            .to_string(),
        supports_auto_bootstrap: true,
    }
}

#[allow(clippy::too_many_arguments)]
fn sample_job(
    server_id: i64,
    name: &str,
    op: OperationKind,
    lc: TaskLifecycle,
    overall: Option<f32>,
    stage_pct: Option<f32>,
    dl: Option<u64>,
    tot: Option<u64>,
    speed: Option<f64>,
    eta: Option<u64>,
    status: &str,
) -> InstallationJobSnapshot {
    InstallationJobSnapshot {
        task_id: format!("preview-{server_id}"),
        attempt_id: 1,
        server_id,
        server_name: name.to_string(),
        operation: op,
        branch: "public".to_string(),
        install_path: PathBuf::from(r"D:\PreviewServers\Boreal Outpost"),
        lifecycle: lc,
        status_text: status.to_string(),
        stage_progress: stage_pct,
        overall_progress: overall,
        bytes_downloaded: dl,
        bytes_total: tot,
        speed_bps: speed,
        avg_speed_bps: speed.map(|v| v * 0.88),
        peak_speed_bps: speed.map(|v| v * 1.18),
        eta_seconds: eta,
        elapsed_seconds: 64,
        exit_code: None,
        verification_passed: (lc == TaskLifecycle::Completed).then_some(true),
        last_error: None,
        diagnostics_summary: None,
        log_dropped_count: 0,
        can_cancel: lc.is_active(),
    }
}

fn seed_console(buf: &mut BoundedConsoleBuffer, high_volume: bool) {
    let sample = [
        (
            "00:01:02",
            LogSeverity::Info,
            "Connecting",
            "Redirecting stderr to 'D:\\PreviewTools\\steamcmd\\logs\\stderr.txt'",
        ),
        (
            "00:01:03",
            LogSeverity::Info,
            "Connecting",
            "Connecting anonymously to Steam Public...OK",
        ),
        (
            "00:01:04",
            LogSeverity::Info,
            "Manifest",
            "Waiting for client config...OK",
        ),
        (
            "00:01:05",
            LogSeverity::Info,
            "Allocating",
            "Update state (0x11) preallocating, progress: 12.40 (534000000 / 4300000000)",
        ),
        (
            "00:01:09",
            LogSeverity::Info,
            "Downloading",
            "Update state (0x61) downloading, progress: 54.00 (2322000000 / 4300000000)",
        ),
        (
            "00:01:10",
            LogSeverity::Warning,
            "Downloading",
            "Retrying chunk download from alternate depot mirror",
        ),
    ];
    for (ts, sev, st, msg) in sample {
        buf.push(ts, sev, st, msg, false);
    }
    if high_volume {
        for i in 0..42 {
            buf.push(
                "00:01:12",
                LogSeverity::Info,
                "Downloading",
                &format!("Synthetic depot chunk #{i:03} verified cleanly (16 MiB)"),
                false,
            );
        }
    }
}

fn seed_speed_series() -> VecDeque<f32> {
    [
        12.4, 21.0, 29.5, 34.2, 31.8, 38.6, 44.1, 41.2, 46.8, 42.5, 48.0, 42.5,
    ]
    .into_iter()
    .collect()
}

pub fn build_fixture(kind: FixtureKind) -> (InstallationsState, Vec<Server>) {
    let servers = vec![
        srv(
            1,
            "Boreal Outpost",
            r"D:\PreviewServers\Boreal Outpost",
            "public",
            false,
            "127.0.0.1",
        ),
        srv(
            2,
            "Legacy Guild West",
            r"D:\PreviewServers\LegacyGuild",
            "public",
            false,
            "127.0.0.1",
        ),
        srv(
            3,
            "EU-Central Remote",
            "",
            "public",
            true,
            "pal-eu.example.net",
        ),
    ];

    let mut st = InstallationsState::new();
    st.selected_server_id = Some(1);
    st.steamcmd = ready_steamcmd();
    st.readiness_map
        .insert(1, InstallationReadiness::InstallationRequired);
    st.readiness_map
        .insert(2, InstallationReadiness::ExistingDetected);
    st.readiness_map
        .insert(3, InstallationReadiness::RemoteRegistration);
    st.completed_history_count = 2;
    st.failed_history_count = 1;
    st.history = vec![
        InstallationHistoryEntry {
            id: 1,
            server_id: 2,
            version: "24181105".into(),
            branch: "public".into(),
            status: "completed".into(),
            downloaded_size: 4_310_000_000,
            duration_seconds: 128,
            average_speed_bps: 33_600_000.0,
            peak_speed_bps: 52_000_000.0,
            validation_result: "passed".into(),
            notes: "Installation verified (synthetic fixture)".into(),
            created_at: "2026-12-28 19:40:00".into(),
        },
        InstallationHistoryEntry {
            id: 2,
            server_id: 1,
            version: "".into(),
            branch: "public".into(),
            status: "failed".into(),
            downloaded_size: 620_000_000,
            duration_seconds: 34,
            average_speed_bps: 18_200_000.0,
            peak_speed_bps: 24_000_000.0,
            validation_result: "failed".into(),
            notes: "Steam connection interrupted (synthetic fixture)".into(),
            created_at: "2026-12-29 11:15:00".into(),
        },
        InstallationHistoryEntry {
            id: 3,
            server_id: 2,
            version: "24181105".into(),
            branch: "public".into(),
            status: "cancelled".into(),
            downloaded_size: 1_100_000_000,
            duration_seconds: 48,
            average_speed_bps: 22_900_000.0,
            peak_speed_bps: 30_000_000.0,
            validation_result: "cancelled".into(),
            notes: "Cancelled by user; partial files preserved".into(),
            created_at: "2026-12-30 08:22:00".into(),
        },
    ];

    let mut console = BoundedConsoleBuffer::default();
    seed_console(&mut console, matches!(kind, FixtureKind::ConsoleExpanded));
    st.consoles.insert(1, console);

    match kind {
        FixtureKind::Overview | FixtureKind::DashboardProgress => {}
        FixtureKind::SteamCmdMissing => {
            st.tab = InstallTab::SteamCmd;
            st.steamcmd = missing_steamcmd();
        }
        FixtureKind::SteamCmdDetected => {
            st.tab = InstallTab::SteamCmd;
        }
        FixtureKind::SteamCmdPreparing => {
            st.tab = InstallTab::SteamCmd;
            st.steamcmd = missing_steamcmd();
            st.steamcmd_preparing = true;
            st.steamcmd_status_text = Some("Downloading official SteamCMD archive…".into());
        }
        FixtureKind::Preflight => {
            st.preflight = Some(PreflightReport {
                server_id: 1,
                server_name: "Boreal Outpost".into(),
                operation: OperationKind::InstallServer,
                branch: "public".into(),
                install_path: PathBuf::from(r"D:\PreviewServers\Boreal Outpost"),
                readiness: InstallationReadiness::InstallationRequired,
                status: PreflightStatus::Ready,
                free_bytes: Some(284 * 1024 * 1024 * 1024),
                existing_data_protected: false,
                blocking_reason: None,
                checks: vec![
                    PreflightCheckItem {
                        label: "Server Type",
                        passed: true,
                        warning: false,
                        detail: "Local server registration.".into(),
                    },
                    PreflightCheckItem {
                        label: "Branch",
                        passed: true,
                        warning: false,
                        detail: "Steam branch 'public' validated.".into(),
                    },
                    PreflightCheckItem {
                        label: "SteamCMD",
                        passed: true,
                        warning: false,
                        detail: "Detected via Application-managed.".into(),
                    },
                    PreflightCheckItem {
                        label: "Disk Space",
                        passed: true,
                        warning: false,
                        detail: "284.0 GiB available on target volume.".into(),
                    },
                ],
            });
        }
        FixtureKind::ExistingProtected => {
            st.selected_server_id = Some(2);
        }
        FixtureKind::InsufficientStorage => {
            st.preflight = Some(PreflightReport {
                server_id: 1,
                server_name: "Boreal Outpost".into(),
                operation: OperationKind::InstallServer,
                branch: "public".into(),
                install_path: PathBuf::from(r"D:\PreviewServers\Boreal Outpost"),
                readiness: InstallationReadiness::InstallationRequired,
                status: PreflightStatus::Blocked,
                free_bytes: Some(1_200_000_000),
                existing_data_protected: false,
                blocking_reason: Some(
                    "Insufficient storage (1.12 GiB free; minimum 2 GiB required).".into(),
                ),
                checks: vec![PreflightCheckItem {
                    label: "Disk Space",
                    passed: false,
                    warning: true,
                    detail: "Low storage: 1.12 GiB free. At least 8 GiB recommended.".into(),
                }],
            });
        }
        FixtureKind::Preparing => {
            st.active_jobs.push(sample_job(
                1,
                "Boreal Outpost",
                OperationKind::InstallServer,
                TaskLifecycle::Preparing,
                None,
                None,
                None,
                None,
                None,
                None,
                "Preparing installation directory…",
            ));
        }
        FixtureKind::Connecting => {
            st.active_jobs.push(sample_job(
                1,
                "Boreal Outpost",
                OperationKind::InstallServer,
                TaskLifecycle::Connecting,
                None,
                None,
                None,
                None,
                None,
                None,
                "Connecting anonymously to Steam…",
            ));
        }
        FixtureKind::Downloading
        | FixtureKind::DownloadStats
        | FixtureKind::DownloadSpeedChart
        | FixtureKind::LiveConsole
        | FixtureKind::Compact
        | FixtureKind::Standard
        | FixtureKind::LightTheme
        | FixtureKind::HighContrast
        | FixtureKind::SafeMode => {
            st.active_jobs.push(sample_job(
                1,
                "Boreal Outpost",
                OperationKind::InstallServer,
                TaskLifecycle::Downloading,
                Some(45.9),
                Some(54.0),
                Some(2_322_000_000),
                Some(4_300_000_000),
                Some(42_500_000.0),
                Some(46),
                "Downloading dedicated server files…",
            ));
            st.transfer_series.insert(1, seed_speed_series());
        }
        FixtureKind::ConsoleExpanded => {
            st.console_tall = true;
            st.active_jobs.push(sample_job(
                1,
                "Boreal Outpost",
                OperationKind::InstallServer,
                TaskLifecycle::Downloading,
                Some(45.9),
                Some(54.0),
                Some(2_322_000_000),
                Some(4_300_000_000),
                Some(42_500_000.0),
                Some(46),
                "Downloading dedicated server files…",
            ));
            st.transfer_series.insert(1, seed_speed_series());
        }
        FixtureKind::Queue => {
            st.tab = InstallTab::Queue;
            st.queued = vec![
                QueuedJobSummary {
                    task_id: "q-1".into(),
                    server_id: 1,
                    server_name: "Boreal Outpost".into(),
                    operation: OperationKind::InstallServer,
                    branch: "public".into(),
                    install_path: PathBuf::from(r"D:\PreviewServers\Boreal Outpost"),
                    waiting_reason: "Waiting for active SteamCMD writer".into(),
                },
                QueuedJobSummary {
                    task_id: "q-2".into(),
                    server_id: 2,
                    server_name: "Legacy Guild West".into(),
                    operation: OperationKind::UpdateServer,
                    branch: "public".into(),
                    install_path: PathBuf::from(r"D:\PreviewServers\LegacyGuild"),
                    waiting_reason: "Waiting in FIFO queue".into(),
                },
            ];
        }
        FixtureKind::MultipleInstalls => {
            st.active_jobs.push(sample_job(
                1,
                "Boreal Outpost",
                OperationKind::InstallServer,
                TaskLifecycle::Downloading,
                Some(45.9),
                Some(54.0),
                Some(2_322_000_000),
                Some(4_300_000_000),
                Some(42_500_000.0),
                Some(46),
                "Downloading dedicated server files…",
            ));
            st.queued = vec![QueuedJobSummary {
                task_id: "q-2".into(),
                server_id: 2,
                server_name: "Legacy Guild West".into(),
                operation: OperationKind::UpdateServer,
                branch: "public".into(),
                install_path: PathBuf::from(r"D:\PreviewServers\LegacyGuild"),
                waiting_reason: "Waiting for active SteamCMD writer".into(),
            }];
            st.transfer_series.insert(1, seed_speed_series());
        }
        FixtureKind::VerifyingFiles => {
            st.active_jobs.push(sample_job(
                1,
                "Boreal Outpost",
                OperationKind::InstallServer,
                TaskLifecycle::Verifying,
                Some(92.4),
                Some(62.0),
                Some(4_300_000_000),
                Some(4_300_000_000),
                None,
                None,
                "Verifying installation files…",
            ));
        }
        FixtureKind::Success => {
            st.active_jobs.push(sample_job(
                1,
                "Boreal Outpost",
                OperationKind::InstallServer,
                TaskLifecycle::Completed,
                Some(100.0),
                Some(100.0),
                Some(4_300_000_000),
                Some(4_300_000_000),
                None,
                None,
                "Installation verified (first-run config pending initial launch).",
            ));
        }
        FixtureKind::Failure => {
            let mut j = sample_job(
                1,
                "Boreal Outpost",
                OperationKind::InstallServer,
                TaskLifecycle::Failed,
                Some(14.0),
                Some(16.0),
                Some(620_000_000),
                Some(4_300_000_000),
                None,
                None,
                "SteamCMD exited with code 8.",
            );
            j.last_error = Some("Steam connection failure".into());
            j.diagnostics_summary = Some("Unable to reach Steam servers. Verify internet connectivity, DNS, proxy, or Steam status.".into());
            st.active_jobs.push(j);
        }
        FixtureKind::CancelConfirm => {
            st.active_jobs.push(sample_job(
                1,
                "Boreal Outpost",
                OperationKind::InstallServer,
                TaskLifecycle::Downloading,
                Some(45.9),
                Some(54.0),
                Some(2_322_000_000),
                Some(4_300_000_000),
                Some(42_500_000.0),
                Some(46),
                "Downloading dedicated server files…",
            ));
            st.pending_confirm = Some(ConfirmInstallAction::CancelJob {
                server_id: 1,
                name: "Boreal Outpost".into(),
            });
        }
        FixtureKind::Cancelled => {
            st.active_jobs.push(sample_job(
                1,
                "Boreal Outpost",
                OperationKind::InstallServer,
                TaskLifecycle::Cancelled,
                Some(26.5),
                Some(31.0),
                Some(1_100_000_000),
                Some(4_300_000_000),
                None,
                None,
                "Cancelled cleanly — partial files and worlds preserved.",
            ));
        }
        FixtureKind::InterruptedRecovery => {
            st.readiness_map
                .insert(1, InstallationReadiness::InstallationIncomplete);
            st.recovery = vec![RecoveryRecordSummary {
                server_id: 1,
                stage: "Downloading".into(),
                progress: 38.4,
                status: "Interrupted on prior exit".into(),
                bytes_downloaded: 1_650_000_000,
                bytes_total: 4_300_000_000,
                updated_at: "2026-12-30 14:12:00".into(),
            }];
        }
        FixtureKind::Retry => {
            st.readiness_map
                .insert(1, InstallationReadiness::InstallationIncomplete);
            st.active_jobs.push(sample_job(
                1,
                "Boreal Outpost",
                OperationKind::RetryInstallation,
                TaskLifecycle::StartingSteamCmd,
                None,
                None,
                None,
                None,
                None,
                None,
                "Starting fresh attempt #2 (partial files preserved)…",
            ));
        }
        FixtureKind::UpdateAvailable => {
            st.selected_server_id = Some(2);
            st.update_statuses.insert(
                2,
                UpdateStatusBadge::UpdateAvailable {
                    installed_build: "24181105".into(),
                    latest_build: "24219008".into(),
                },
            );
        }
        FixtureKind::UpdateInProgress => {
            st.selected_server_id = Some(2);
            let mut job = sample_job(
                2,
                "Legacy Guild West",
                OperationKind::UpdateServer,
                TaskLifecycle::Downloading,
                Some(61.2),
                Some(72.0),
                Some(480_000_000),
                Some(665_000_000),
                Some(31_400_000.0),
                Some(6),
                "Updating server files (validate omitted)…",
            );
            job.install_path = PathBuf::from(r"D:\PreviewServers\LegacyGuild");
            st.active_jobs.push(job);
            st.transfer_series.insert(2, seed_speed_series());
        }
        FixtureKind::ValidationConfirm => {
            st.selected_server_id = Some(2);
            st.pending_confirm = Some(ConfirmInstallAction::ValidateRepair {
                server_id: 2,
                name: "Legacy Guild West".into(),
                branch: "public".into(),
                install_path: PathBuf::from(r"D:\PreviewServers\LegacyGuild"),
            });
        }
        FixtureKind::History => {
            st.tab = InstallTab::History;
        }
        FixtureKind::Diagnostics => {
            st.diagnostics = Some(DiagnosticsResult {
                steam_status: "not probed (offline-safe)".into(),
                internet_ping: "not probed".into(),
                disk_space: "healthy".into(),
                write_permissions: "unverified (read-only check)".into(),
                firewall_status: "not checked".into(),
                steamcmd_status: "Detected".into(),
                issues: vec![DiagnosticIssue {
                    category: "Info".into(),
                    cause: "Read-only diagnostics complete".into(),
                    description: "Zero probe files were created inside your server directory."
                        .into(),
                    recommended_fix: "Click Preflight before starting an install.".into(),
                    one_click_repair_id: None,
                }],
            });
        }
        FixtureKind::RemoteRestriction => {
            st.selected_server_id = Some(3);
        }
    }

    (st, servers)
}
