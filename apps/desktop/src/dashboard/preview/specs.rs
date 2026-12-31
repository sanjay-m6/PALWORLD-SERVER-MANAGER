//! Synthetic isolated fixture specs and 30 screenshot capture definitions for Phase 5.
//!
//! Strictly compiled behind `#[cfg(feature = "dashboard-preview")]`. Zero database,
//! zero `ServiceHub`, zero live PalServer access.

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use psm_core::models::{
    InstallStage, InstallState, RconConfig, RestApiConfig, Server, ServerPorts, ServerStatus,
};
use psm_theme::AppearanceMode;

use crate::dashboard::actions::ConfirmServerDialog;
use crate::dashboard::filters::{DashboardLayout, ServerFilter, ServerSort};
use crate::dashboard::metrics::{
    ChartTimeRange, HostMetricsSnapshot, MetricFreshness, ServerMetrics,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DashboardScenario {
    Empty,
    OneOffline,
    OneOnline,
    #[default]
    Mixed,
    Five,
    TwentyFive,
    Hundred,
    TwoFifty,
    LocalRemote,
    HighResource,
    MissingMetrics,
    PartialPlayers,
    ActiveInstall,
    ActiveBackup,
    Starting,
    Stopping,
    FailedLifecycle,
    StaleMonitoring,
    UnavailableServer,
    LongNames,
    Grid,
    List,
    Compact,
    Light,
    Dark,
    HighContrast,
    SafeMode,
    MissingArtwork,
}

impl DashboardScenario {
    pub fn from_name(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "empty" => Self::Empty,
            "one-offline" | "single-offline" => Self::OneOffline,
            "one-online" | "single-online" => Self::OneOnline,
            "five" | "5" => Self::Five,
            "25" | "twenty-five" => Self::TwentyFive,
            "100" | "hundred" => Self::Hundred,
            "250" => Self::TwoFifty,
            "local-remote" => Self::LocalRemote,
            "high-resource" => Self::HighResource,
            "missing-metrics" => Self::MissingMetrics,
            "partial-players" => Self::PartialPlayers,
            "active-install" => Self::ActiveInstall,
            "active-backup" => Self::ActiveBackup,
            "starting" => Self::Starting,
            "stopping" => Self::Stopping,
            "failed-lifecycle" => Self::FailedLifecycle,
            "stale-monitoring" | "stale" => Self::StaleMonitoring,
            "unavailable-server" => Self::UnavailableServer,
            "long-names" => Self::LongNames,
            "grid" => Self::Grid,
            "list" => Self::List,
            "compact" => Self::Compact,
            "light" => Self::Light,
            "dark" => Self::Dark,
            "high-contrast" => Self::HighContrast,
            "safe-mode" => Self::SafeMode,
            "missing-artwork" => Self::MissingArtwork,
            _ => Self::Mixed,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CaptureSpec {
    pub filename: &'static str,
    pub width: f32,
    pub height: f32,
    pub mode: AppearanceMode,
    pub safe_mode: bool,
    pub high_contrast: bool,
    pub reduced_transparency: bool,
    pub show_backdrop: bool,
    pub show_charts: bool,
    pub show_operations: bool,
    pub show_activity: bool,
    pub layout: DashboardLayout,
    pub filter: ServerFilter,
    pub sort: ServerSort,
    pub search_query: &'static str,
    pub chart_range: ChartTimeRange,
    pub servers_preset: ServersPreset,
    pub overlay: PreviewOverlay,
    pub stale: bool,
    pub high_health_warning: bool,
    pub with_gap_in_history: bool,
    pub with_operations: bool,
    pub with_activity: bool,
    pub init_error: bool,
    pub failed_banner: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServersPreset {
    Empty,
    SingleOnline,
    SingleOffline,
    SingleStarting,
    SingleUpdating,
    SingleRemote,
    MixedFour,
    SixRich,
    ListTwentyEight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreviewOverlay {
    None,
    ContextMenu(i64),
    StopConfirm(i64),
    RestartConfirm(i64),
    Preferences,
}

fn base_spec(filename: &'static str) -> CaptureSpec {
    CaptureSpec {
        filename,
        width: 1400.0,
        height: 900.0,
        mode: AppearanceMode::DarkGlass,
        safe_mode: false,
        high_contrast: false,
        reduced_transparency: false,
        show_backdrop: true,
        show_charts: true,
        show_operations: true,
        show_activity: true,
        layout: DashboardLayout::Grid,
        filter: ServerFilter::All,
        sort: ServerSort::Name,
        search_query: "",
        chart_range: ChartTimeRange::OneMin,
        servers_preset: ServersPreset::MixedFour,
        overlay: PreviewOverlay::None,
        stale: false,
        high_health_warning: false,
        with_gap_in_history: false,
        with_operations: false,
        with_activity: true,
        init_error: false,
        failed_banner: false,
    }
}

/// Exact 30 required native WGPU screenshot specifications under `docs/screenshots/phase-05/`.
pub fn capture_specs() -> Vec<CaptureSpec> {
    vec![
        base_spec("01-dashboard-overview.png"),
        CaptureSpec {
            servers_preset: ServersPreset::Empty,
            show_charts: false,
            show_operations: false,
            with_activity: false,
            ..base_spec("02-dashboard-empty.png")
        },
        CaptureSpec {
            servers_preset: ServersPreset::SingleOnline,
            show_charts: false,
            ..base_spec("03-dashboard-single-server.png")
        },
        CaptureSpec {
            servers_preset: ServersPreset::SixRich,
            show_charts: false,
            show_activity: false,
            ..base_spec("04-dashboard-multiple-servers.png")
        },
        CaptureSpec {
            servers_preset: ServersPreset::SixRich,
            with_operations: true,
            ..base_spec("05-overview-statistics.png")
        },
        CaptureSpec {
            chart_range: ChartTimeRange::FiveMin,
            servers_preset: ServersPreset::MixedFour,
            ..base_spec("06-cpu-chart.png")
        },
        CaptureSpec {
            chart_range: ChartTimeRange::FifteenMin,
            with_gap_in_history: true,
            servers_preset: ServersPreset::MixedFour,
            ..base_spec("07-memory-chart.png")
        },
        CaptureSpec {
            servers_preset: ServersPreset::SingleOnline,
            show_charts: false,
            show_activity: false,
            ..base_spec("08-server-card-online.png")
        },
        CaptureSpec {
            servers_preset: ServersPreset::SingleOffline,
            show_charts: false,
            show_activity: false,
            ..base_spec("09-server-card-offline.png")
        },
        CaptureSpec {
            servers_preset: ServersPreset::SingleStarting,
            show_charts: false,
            show_activity: false,
            ..base_spec("10-server-card-starting.png")
        },
        CaptureSpec {
            servers_preset: ServersPreset::SingleUpdating,
            show_charts: false,
            show_activity: false,
            with_operations: true,
            ..base_spec("11-server-card-updating.png")
        },
        CaptureSpec {
            servers_preset: ServersPreset::SixRich,
            show_charts: false,
            show_activity: false,
            layout: DashboardLayout::Grid,
            ..base_spec("12-server-grid.png")
        },
        CaptureSpec {
            servers_preset: ServersPreset::ListTwentyEight,
            show_charts: false,
            show_activity: false,
            layout: DashboardLayout::List,
            ..base_spec("13-server-list.png")
        },
        CaptureSpec {
            servers_preset: ServersPreset::SixRich,
            show_charts: false,
            show_activity: false,
            search_query: "atlas",
            ..base_spec("14-server-search.png")
        },
        CaptureSpec {
            servers_preset: ServersPreset::SixRich,
            show_charts: false,
            show_activity: false,
            filter: ServerFilter::Online,
            sort: ServerSort::Players,
            ..base_spec("15-server-filters.png")
        },
        CaptureSpec {
            servers_preset: ServersPreset::MixedFour,
            show_charts: false,
            overlay: PreviewOverlay::ContextMenu(1),
            ..base_spec("16-server-context-menu.png")
        },
        CaptureSpec {
            servers_preset: ServersPreset::MixedFour,
            show_charts: false,
            overlay: PreviewOverlay::StopConfirm(1),
            ..base_spec("17-stop-confirmation.png")
        },
        CaptureSpec {
            servers_preset: ServersPreset::MixedFour,
            show_charts: false,
            overlay: PreviewOverlay::RestartConfirm(1),
            ..base_spec("18-restart-confirmation.png")
        },
        CaptureSpec {
            servers_preset: ServersPreset::MixedFour,
            show_charts: false,
            show_activity: false,
            with_operations: true,
            ..base_spec("19-active-operations.png")
        },
        CaptureSpec {
            servers_preset: ServersPreset::SingleOnline,
            show_charts: false,
            with_activity: true,
            ..base_spec("20-recent-activity.png")
        },
        CaptureSpec {
            servers_preset: ServersPreset::MixedFour,
            high_health_warning: true,
            show_charts: true,
            ..base_spec("21-health-warning.png")
        },
        CaptureSpec {
            servers_preset: ServersPreset::MixedFour,
            stale: true,
            failed_banner: true,
            ..base_spec("22-stale-monitoring.png")
        },
        CaptureSpec {
            servers_preset: ServersPreset::SingleRemote,
            show_charts: false,
            show_activity: false,
            ..base_spec("23-remote-server.png")
        },
        CaptureSpec {
            servers_preset: ServersPreset::MixedFour,
            overlay: PreviewOverlay::Preferences,
            ..base_spec("24-dashboard-preferences.png")
        },
        CaptureSpec {
            width: 1024.0,
            height: 640.0,
            servers_preset: ServersPreset::MixedFour,
            ..base_spec("25-compact-1024x640.png")
        },
        CaptureSpec {
            width: 1400.0,
            height: 900.0,
            servers_preset: ServersPreset::MixedFour,
            ..base_spec("26-standard-1400x900.png")
        },
        CaptureSpec {
            width: 1920.0,
            height: 1080.0,
            servers_preset: ServersPreset::SixRich,
            ..base_spec("27-wide-1920x1080.png")
        },
        CaptureSpec {
            mode: AppearanceMode::LightGlass,
            servers_preset: ServersPreset::MixedFour,
            ..base_spec("28-light-theme.png")
        },
        CaptureSpec {
            mode: AppearanceMode::HighContrast,
            high_contrast: true,
            show_backdrop: false,
            servers_preset: ServersPreset::MixedFour,
            ..base_spec("29-high-contrast.png")
        },
        CaptureSpec {
            mode: AppearanceMode::DarkOpaqueFallback,
            safe_mode: true,
            reduced_transparency: true,
            show_backdrop: false,
            servers_preset: ServersPreset::MixedFour,
            ..base_spec("30-safe-mode.png")
        },
    ]
}

#[allow(clippy::too_many_arguments)]
pub fn make_server(
    id: i64,
    name: &str,
    status: ServerStatus,
    is_remote: bool,
    host: &str,
    branch: &str,
    game_port: u16,
    max_players: u32,
) -> Server {
    Server {
        id,
        name: name.to_string(),
        description: "Preview fixture server (isolated in-memory)".to_string(),
        install_path: PathBuf::from(format!("C:\\PreviewServers\\srv-{id}")),
        save_path: String::new(),
        status,
        ports: ServerPorts {
            game_port,
            query_port: game_port + 100,
            rcon_port: 25575 + (id as u16 % 50),
            rest_api_port: 8212 + (id as u16 % 50),
        },
        rcon_config: RconConfig {
            enabled: false,
            password: String::new(),
        },
        rest_api_config: RestApiConfig {
            enabled: false,
            port: 8212 + (id as u16 % 50),
        },
        max_players,
        admin_password: String::new(),
        server_password: None,
        is_public: false,
        preset: "Balanced".to_string(),
        startup_args: None,
        crossplay_platforms: String::new(),
        auto_start: false,
        auto_restart_schedule: None,
        created_at: "2026-12-01T10:00:00Z".to_string(),
        last_started: Some("2026-12-30T08:15:00Z".to_string()),
        config_json: "{}".to_string(),
        branch: branch.to_string(),
        host: host.to_string(),
        is_remote,
        auto_restart: false,
        run_as_admin: false,
        optimize_ram: false,
    }
}

pub fn servers_for_preset(preset: ServersPreset) -> Vec<Server> {
    match preset {
        ServersPreset::Empty => Vec::new(),
        ServersPreset::SingleOnline => vec![make_server(
            1,
            "Atlas Survival",
            ServerStatus::Online,
            false,
            "192.168.1.42",
            "public",
            8211,
            32,
        )],
        ServersPreset::SingleOffline => vec![make_server(
            2,
            "Boreal Outpost",
            ServerStatus::Stopped,
            false,
            "0.0.0.0",
            "public",
            8212,
            16,
        )],
        ServersPreset::SingleStarting => vec![make_server(
            3,
            "Cascade Frontier",
            ServerStatus::Starting,
            false,
            "192.168.1.42",
            "public",
            8213,
            24,
        )],
        ServersPreset::SingleUpdating => vec![make_server(
            4,
            "Dawn Citadel",
            ServerStatus::Updating,
            false,
            "192.168.1.42",
            "staging",
            8214,
            32,
        )],
        ServersPreset::SingleRemote => vec![make_server(
            5,
            "EU-Central Guild Node",
            ServerStatus::Online,
            true,
            "pal-eu.example.net",
            "public",
            8211,
            64,
        )],
        ServersPreset::MixedFour => vec![
            make_server(
                1,
                "Atlas Survival",
                ServerStatus::Online,
                false,
                "192.168.1.42",
                "public",
                8211,
                32,
            ),
            make_server(
                2,
                "Boreal Outpost",
                ServerStatus::Stopped,
                false,
                "0.0.0.0",
                "public",
                8212,
                16,
            ),
            make_server(
                3,
                "Cascade Frontier",
                ServerStatus::Starting,
                false,
                "192.168.1.42",
                "public",
                8213,
                24,
            ),
            make_server(
                5,
                "EU-Central Guild Node",
                ServerStatus::Online,
                true,
                "pal-eu.example.net",
                "public",
                8211,
                64,
            ),
        ],
        ServersPreset::SixRich => vec![
            make_server(
                1,
                "Atlas Survival",
                ServerStatus::Online,
                false,
                "192.168.1.42",
                "public",
                8211,
                32,
            ),
            make_server(
                2,
                "Boreal Outpost",
                ServerStatus::Stopped,
                false,
                "0.0.0.0",
                "public",
                8212,
                16,
            ),
            make_server(
                3,
                "Cascade Frontier",
                ServerStatus::Starting,
                false,
                "192.168.1.42",
                "public",
                8213,
                24,
            ),
            make_server(
                4,
                "Dawn Citadel",
                ServerStatus::Updating,
                false,
                "192.168.1.42",
                "staging",
                8214,
                32,
            ),
            make_server(
                5,
                "EU-Central Guild Node",
                ServerStatus::Online,
                true,
                "pal-eu.example.net",
                "public",
                8211,
                64,
            ),
            make_server(
                6,
                "Atlas Hardcore PvP",
                ServerStatus::Crashed,
                false,
                "192.168.1.42",
                "public",
                8215,
                20,
            ),
        ],
        ServersPreset::ListTwentyEight => (1..=28)
            .map(|i| {
                let st = match i % 6 {
                    0 => ServerStatus::Stopped,
                    1 | 2 => ServerStatus::Online,
                    3 => ServerStatus::Starting,
                    4 => ServerStatus::Updating,
                    _ => ServerStatus::Crashed,
                };
                let remote = i % 5 == 0;
                make_server(
                    i,
                    &format!("Palworld Shard #{i:02}"),
                    st,
                    remote,
                    if remote {
                        "remote.example.net"
                    } else {
                        "192.168.1.42"
                    },
                    if i % 3 == 0 { "staging" } else { "public" },
                    8200 + i as u16,
                    32,
                )
            })
            .collect(),
    }
}

pub fn make_host_snapshot(now: Instant, high: bool, stale: bool) -> HostMetricsSnapshot {
    HostMetricsSnapshot {
        cpu_name: "Preview Fixture Host CPU".to_string(),
        cpu_cores: 16,
        cpu_usage_pct: if high { 94.2 } else { 31.6 },
        total_memory_mib: 32768,
        used_memory_mib: if high { 30140 } else { 14280 },
        available_memory_mib: if high { 2628 } else { 18488 },
        host_uptime_seconds: 184_320,
        sampled_at: if stale {
            now.checked_sub(Duration::from_secs(24)).unwrap_or(now)
        } else {
            now
        },
    }
}

pub fn make_server_metrics(
    servers: &[Server],
    now: Instant,
    high: bool,
    stale: bool,
) -> HashMap<i64, ServerMetrics> {
    let mut map = HashMap::new();
    for s in servers {
        if s.is_remote {
            map.insert(
                s.id,
                ServerMetrics {
                    freshness: MetricFreshness::Unsupported,
                    ..ServerMetrics::default()
                },
            );
            continue;
        }
        let online = matches!(s.status, ServerStatus::Online | ServerStatus::Running);
        map.insert(
            s.id,
            ServerMetrics {
                pid: online.then_some(4120 + s.id as u32),
                cpu_usage_pct: online.then_some(if high {
                    46.5
                } else {
                    12.4 + (s.id as f32 % 8.0)
                }),
                memory_mib: online.then_some(if high {
                    13840
                } else {
                    6120 + (s.id as u64 * 240)
                }),
                uptime_seconds: online.then_some(42_900 + s.id as u64 * 900),
                players_online: online.then_some((8 + (s.id as u32 * 3)) % s.max_players.max(1)),
                players_capacity: online.then_some(s.max_players),
                disk_available_bytes: Some(if high && s.id == 1 {
                    5 * 1024 * 1024 * 1024
                } else {
                    142 * 1024 * 1024 * 1024
                }),
                disk_total_bytes: Some(500 * 1024 * 1024 * 1024),
                freshness: if stale {
                    MetricFreshness::Stale
                } else {
                    MetricFreshness::Fresh
                },
                last_sampled: Some(if stale {
                    now.checked_sub(Duration::from_secs(24)).unwrap_or(now)
                } else {
                    now
                }),
            },
        );
    }
    map
}

pub fn make_install_state(server_id: i64) -> InstallState {
    InstallState {
        server_id,
        is_installing: true,
        stage: InstallStage::Downloading,
        progress: 64.0,
        status: "Downloading PalServer depot (preview fixture)".to_string(),
        bytes_downloaded: 3_200_000_000,
        bytes_total: 5_000_000_000,
        speed_bps: 18_400_000.0,
        avg_speed_bps: 16_200_000.0,
        peak_speed_bps: 24_000_000.0,
        disk_write_speed_bps: 14_000_000.0,
        disk_read_speed_bps: 2_500_000.0,
        eta_seconds: Some(98),
        cdn_server: "preview-cdn".to_string(),
        log: String::new(),
        elapsed_seconds: 174,
    }
}

pub fn make_confirm(overlay: PreviewOverlay, servers: &[Server]) -> Option<ConfirmServerDialog> {
    match overlay {
        PreviewOverlay::StopConfirm(id) => {
            servers
                .iter()
                .find(|s| s.id == id)
                .map(|s| ConfirmServerDialog::Stop {
                    server_id: id,
                    server_name: s.name.clone(),
                    known_players: Some(11),
                })
        }
        PreviewOverlay::RestartConfirm(id) => {
            servers
                .iter()
                .find(|s| s.id == id)
                .map(|s| ConfirmServerDialog::Restart {
                    server_id: id,
                    server_name: s.name.clone(),
                    known_players: Some(11),
                })
        }
        _ => None,
    }
}
