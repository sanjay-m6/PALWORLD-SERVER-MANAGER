//! Isolated synthetic preview scenarios and screenshot capture specs for Phase 4.
//!
//! Strictly isolated from production databases, servers, SteamCMD, Discord, and settings.

use std::path::PathBuf;

use psm_core::models::{RconConfig, RestApiConfig, Server, ServerPorts, ServerStatus};
use psm_platform::tray::TrayStatus;
use psm_platform::window_state::WindowPresentationState;
use psm_theme::AppearanceMode;

use crate::navigation::{Route, ServerSection};
use crate::shell::{BackgroundPolicy, OverlayKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ShellPreviewScenario {
    #[default]
    DefaultShell,
    ExpandedSidebar,
    CollapsedSidebar,
    CompactLayout,
    WideLayout,
    EmptyInventory,
    ExistingInventory,
    LongServerNames,
    SearchResults,
    EmptySearchResults,
    CommandPalette,
    NotificationCenter,
    CriticalNotification,
    SafeMode,
    HighContrast,
    LightTheme,
    OpaqueFallback,
    LargeText,
    ReducedMotion,
    DisconnectedDb,
    TrayUnavailable,
    MissingArtwork,
    UnsupportedFrameless,
}

impl ShellPreviewScenario {
    pub fn from_name(name: &str) -> Self {
        match name.trim().to_ascii_lowercase().as_str() {
            "expanded" | "expanded-sidebar" => Self::ExpandedSidebar,
            "collapsed" | "collapsed-sidebar" => Self::CollapsedSidebar,
            "compact" | "compact-layout" => Self::CompactLayout,
            "wide" | "wide-layout" => Self::WideLayout,
            "empty" | "empty-inventory" => Self::EmptyInventory,
            "existing" | "existing-inventory" => Self::ExistingInventory,
            "long-names" | "long-server-names" => Self::LongServerNames,
            "search-results" => Self::SearchResults,
            "empty-search" | "empty-search-results" => Self::EmptySearchResults,
            "palette" | "command-palette" => Self::CommandPalette,
            "notifications" | "notification-center" => Self::NotificationCenter,
            "critical" | "critical-notification" => Self::CriticalNotification,
            "safe-mode" => Self::SafeMode,
            "high-contrast" => Self::HighContrast,
            "light" | "light-theme" => Self::LightTheme,
            "opaque" | "opaque-fallback" => Self::OpaqueFallback,
            "large-text" => Self::LargeText,
            "reduced-motion" => Self::ReducedMotion,
            "disconnected-db" => Self::DisconnectedDb,
            "tray-unavailable" => Self::TrayUnavailable,
            "missing-artwork" => Self::MissingArtwork,
            "unsupported-frameless" => Self::UnsupportedFrameless,
            _ => Self::DefaultShell,
        }
    }
}

pub struct CaptureSpec {
    pub filename: &'static str,
    pub width: f32,
    pub height: f32,
    pub mode: AppearanceMode,
    pub safe_mode: bool,
    pub high_contrast: bool,
    pub reduced_motion: bool,
    pub reduced_transparency: bool,
    pub text_scale: f32,
    pub route: Route,
    pub sidebar_collapsed: bool,
    pub overlay: OverlayKind,
    pub query: &'static str,
    pub show_backdrop: bool,
    pub native_decorations_fallback: bool,
    pub maximized: bool,
    pub focused: bool,
    pub db_connected: bool,
    pub tray_status: TrayStatus,
    pub bg_policy: BackgroundPolicy,
    pub servers_mode: ServersFixture,
    pub notifications_mode: NotificationsFixture,
    pub show_toast: bool,
    pub show_active_job: bool,
    pub is_startup_preview_note: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServersFixture {
    Sample,
    Empty,
    LongNames,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationsFixture {
    None,
    Mixed,
    Critical,
}

pub fn sample_servers(fixture: ServersFixture) -> Vec<Server> {
    match fixture {
        ServersFixture::Empty => Vec::new(),
        ServersFixture::Sample => vec![
            mk_server(
                1,
                "Alpha Survival",
                "C:\\PalServers\\Alpha",
                ServerStatus::Running,
                8211,
            ),
            mk_server(
                2,
                "Friends Co-op",
                "C:\\PalServers\\Coop",
                ServerStatus::Stopped,
                8212,
            ),
            mk_server(
                3,
                "Testing Sandbox",
                "C:\\PalServers\\Test",
                ServerStatus::Starting,
                8213,
            ),
        ],
        ServersFixture::LongNames => vec![
            mk_server(
                10,
                "North America Community Dedicated Survival Cluster — Season 4 (Hardcore)",
                "D:\\DedicatedServers\\Palworld\\Clusters\\NA-Season4-Hardcore-PvE",
                ServerStatus::Running,
                8211,
            ),
            mk_server(
                11,
                "European Weekend Boss Rush & Modded Progression Instance",
                "D:\\DedicatedServers\\Palworld\\Clusters\\EU-Weekend-BossRush",
                ServerStatus::Stopped,
                8215,
            ),
        ],
    }
}

fn mk_server(id: i64, name: &str, path: &str, status: ServerStatus, game_port: u16) -> Server {
    Server {
        id,
        name: name.to_string(),
        description: String::new(),
        install_path: PathBuf::from(path),
        save_path: String::new(),
        status,
        ports: ServerPorts {
            game_port,
            query_port: game_port + 18804,
            rcon_port: game_port + 17364,
            rest_api_port: game_port + 1,
        },
        rcon_config: RconConfig {
            enabled: false,
            password: String::new(),
        },
        rest_api_config: RestApiConfig {
            enabled: false,
            port: game_port + 1,
        },
        max_players: 32,
        admin_password: String::new(),
        server_password: None,
        is_public: false,
        preset: "balanced".to_string(),
        startup_args: None,
        crossplay_platforms: String::new(),
        auto_start: id == 1,
        auto_restart_schedule: None,
        created_at: String::new(),
        last_started: None,
        config_json: "{}".to_string(),
        branch: "public".to_string(),
        host: "127.0.0.1".to_string(),
        is_remote: false,
        auto_restart: id == 1,
        run_as_admin: false,
        optimize_ram: false,
    }
}

fn base(filename: &'static str) -> CaptureSpec {
    CaptureSpec {
        filename,
        width: 1400.0,
        height: 900.0,
        mode: AppearanceMode::DarkGlass,
        safe_mode: false,
        high_contrast: false,
        reduced_motion: false,
        reduced_transparency: false,
        text_scale: 1.0,
        route: Route::Dashboard,
        sidebar_collapsed: false,
        overlay: OverlayKind::None,
        query: "",
        show_backdrop: true,
        native_decorations_fallback: false,
        maximized: false,
        focused: true,
        db_connected: true,
        tray_status: TrayStatus::Available,
        bg_policy: BackgroundPolicy::SubtleArtwork,
        servers_mode: ServersFixture::Sample,
        notifications_mode: NotificationsFixture::Mixed,
        show_toast: false,
        show_active_job: false,
        is_startup_preview_note: false,
    }
}

/// Generates all 24 Phase 4 preview capture specifications.
pub fn capture_specs() -> Vec<CaptureSpec> {
    vec![
        base("01-production-shell.png"),
        CaptureSpec {
            route: Route::Servers,
            ..base("02-expanded-sidebar.png")
        },
        CaptureSpec {
            sidebar_collapsed: true,
            ..base("03-collapsed-sidebar.png")
        },
        CaptureSpec {
            show_active_job: true,
            ..base("04-custom-title-bar.png")
        },
        CaptureSpec {
            maximized: true,
            focused: false,
            ..base("05-window-controls.png")
        },
        CaptureSpec {
            route: Route::Installations,
            ..base("06-navigation-selected.png")
        },
        CaptureSpec {
            route: Route::ServerDetail {
                server_id: 1,
                section: ServerSection::Overview,
            },
            ..base("07-global-toolbar.png")
        },
        CaptureSpec {
            overlay: OverlayKind::CommandPalette,
            ..base("08-command-palette.png")
        },
        CaptureSpec {
            overlay: OverlayKind::CommandPalette,
            query: "ser",
            ..base("09-search-results.png")
        },
        CaptureSpec {
            overlay: OverlayKind::NotificationCenter,
            notifications_mode: NotificationsFixture::Critical,
            ..base("10-notification-center.png")
        },
        CaptureSpec {
            show_toast: true,
            notifications_mode: NotificationsFixture::Mixed,
            ..base("11-notification-toast.png")
        },
        CaptureSpec {
            show_active_job: true,
            tray_status: TrayStatus::Unavailable("No tray host".to_string()),
            ..base("12-bottom-status-bar.png")
        },
        CaptureSpec {
            width: 1024.0,
            height: 640.0,
            sidebar_collapsed: true,
            ..base("13-compact-1024x640.png")
        },
        CaptureSpec {
            route: Route::Help,
            ..base("14-standard-1400x900.png")
        },
        CaptureSpec {
            width: 1600.0,
            height: 900.0,
            route: Route::About,
            ..base("15-wide-1920x1080.png")
        },
        CaptureSpec {
            mode: AppearanceMode::LightGlass,
            ..base("16-light-theme.png")
        },
        CaptureSpec {
            mode: AppearanceMode::HighContrast,
            high_contrast: true,
            show_backdrop: false,
            ..base("17-high-contrast.png")
        },
        CaptureSpec {
            mode: AppearanceMode::DarkOpaqueFallback,
            reduced_transparency: true,
            show_backdrop: false,
            bg_policy: BackgroundPolicy::SafeFallback,
            ..base("18-opaque-fallback.png")
        },
        CaptureSpec {
            safe_mode: true,
            mode: AppearanceMode::DarkOpaqueFallback,
            show_backdrop: false,
            tray_status: TrayStatus::DisabledSafeMode,
            bg_policy: BackgroundPolicy::SafeFallback,
            ..base("19-safe-mode.png")
        },
        CaptureSpec {
            text_scale: 1.3,
            route: Route::Settings,
            ..base("20-large-text.png")
        },
        CaptureSpec {
            servers_mode: ServersFixture::LongNames,
            route: Route::ServerDetail {
                server_id: 10,
                section: ServerSection::Configuration,
            },
            ..base("21-long-server-names.png")
        },
        CaptureSpec {
            route: Route::Settings,
            tray_status: TrayStatus::Available,
            native_decorations_fallback: false,
            ..base("22-tray-menu.png")
        },
        CaptureSpec {
            route: Route::Servers,
            servers_mode: ServersFixture::Empty,
            notifications_mode: NotificationsFixture::None,
            ..base("23-restored-window.png")
        },
        CaptureSpec {
            is_startup_preview_note: true,
            ..base("24-startup-to-shell.png")
        },
    ]
}

pub fn presentation_for(maximized: bool) -> WindowPresentationState {
    if maximized {
        WindowPresentationState::Maximized
    } else {
        WindowPresentationState::Normal
    }
}
