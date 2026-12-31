//! Typed application routes and centralized route descriptor metadata.
//!
//! Single source of truth for sidebar groups, toolbar breadcrumbs, availability,
//! keyboard shortcut labels, and future server-detail contextual navigation.

use psm_ui::Icon;

/// Navigation section grouping inside the global sidebar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavGroup {
    Workspace,
    Management,
    Community,
    System,
    Bottom,
    Contextual,
}

impl NavGroup {
    pub const fn label(self) -> &'static str {
        match self {
            NavGroup::Workspace => "WORKSPACE",
            NavGroup::Management => "MANAGEMENT",
            NavGroup::Community => "COMMUNITY",
            NavGroup::System => "SYSTEM",
            NavGroup::Bottom => "APPLICATION",
            NavGroup::Contextual => "SERVER",
        }
    }
}

/// Honest feature availability exposed to navigation chrome, command palette, and views.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteAvailability {
    Available,
    Partial {
        summary: &'static str,
    },
    Unavailable {
        target_phase: u8,
        summary: &'static str,
    },
}

impl RouteAvailability {
    pub const fn is_unavailable(self) -> bool {
        matches!(self, RouteAvailability::Unavailable { .. })
    }

    #[allow(dead_code)]
    pub const fn target_phase(self) -> Option<u8> {
        match self {
            RouteAvailability::Unavailable { target_phase, .. } => Some(target_phase),
            _ => None,
        }
    }
}

/// Contextual toolbar actions declared per route (no duplicate global action clutter).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolbarActionId {
    DashboardRefresh,
    DashboardPreferences,
    CreateServer,
    InstallRefresh,
    InstallSteamCmdSetup,
    InstallRunDiagnostics,
    CycleAppearance,
    OpenBackgroundMenu,
    OpenDataFolder,
    BackToServers,
}

/// Contextual sub-sections scoped to a selected server (`Route::ServerDetail`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ServerSection {
    #[default]
    Overview,
    Configuration,
    Rcon,
    Players,
    Backups,
    Mods,
    Logs,
    Scheduler,
    Firewall,
    Discord,
}

impl ServerSection {
    pub const ALL: &'static [ServerSection] = &[
        ServerSection::Overview,
        ServerSection::Configuration,
        ServerSection::Rcon,
        ServerSection::Players,
        ServerSection::Backups,
        ServerSection::Mods,
        ServerSection::Logs,
        ServerSection::Scheduler,
        ServerSection::Firewall,
        ServerSection::Discord,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            ServerSection::Overview => "Overview",
            ServerSection::Configuration => "Configuration",
            ServerSection::Rcon => "RCON",
            ServerSection::Players => "Players",
            ServerSection::Backups => "Backups",
            ServerSection::Mods => "Mod Manager",
            ServerSection::Logs => "Logs",
            ServerSection::Scheduler => "Scheduler",
            ServerSection::Firewall => "Firewall",
            ServerSection::Discord => "Discord Bot",
        }
    }

    pub const fn icon(self) -> Icon {
        match self {
            ServerSection::Overview => Icon::Server,
            ServerSection::Configuration => Icon::FileCog,
            ServerSection::Rcon => Icon::Terminal,
            ServerSection::Players => Icon::Users,
            ServerSection::Backups => Icon::Archive,
            ServerSection::Mods => Icon::Puzzle,
            ServerSection::Logs => Icon::FileText,
            ServerSection::Scheduler => Icon::CalendarClock,
            ServerSection::Firewall => Icon::Shield,
            ServerSection::Discord => Icon::Bot,
        }
    }

    pub const fn availability(self) -> RouteAvailability {
        match self {
            ServerSection::Overview => RouteAvailability::Partial {
                summary: "Read-only server details are available. Start, stop, restart, and live telemetry controls are being prepared for a future release.",
            },
            ServerSection::Configuration => RouteAvailability::Unavailable {
                target_phase: 9,
                summary: "Structured PalWorldSettings.ini editing and presets are being prepared for a future release.",
            },
            ServerSection::Rcon => RouteAvailability::Unavailable {
                target_phase: 10,
                summary: "The native RCON console and command history are being prepared for a future release.",
            },
            ServerSection::Players => RouteAvailability::Unavailable {
                target_phase: 11,
                summary: "Live player moderation, ban lists, and whitelists are being prepared for a future release.",
            },
            ServerSection::Backups => RouteAvailability::Unavailable {
                target_phase: 12,
                summary: "Backup creation, restore, and migration workflows are being prepared for a future release.",
            },
            ServerSection::Mods => RouteAvailability::Unavailable {
                target_phase: 14,
                summary: "Local mod curation, Workshop sync, and UE4SS controls are being prepared for a future release.",
            },
            ServerSection::Logs => RouteAvailability::Unavailable {
                target_phase: 10,
                summary: "Streaming server logs and pop-out log windows are being prepared for a future release.",
            },
            ServerSection::Scheduler => RouteAvailability::Unavailable {
                target_phase: 13,
                summary: "Per-server scheduled restart and maintenance tasks are being prepared for a future release.",
            },
            ServerSection::Firewall => RouteAvailability::Unavailable {
                target_phase: 15,
                summary: "Port diagnostics and Windows Firewall rule controls are being prepared for a future release.",
            },
            ServerSection::Discord => RouteAvailability::Unavailable {
                target_phase: 16,
                summary: "Per-server Discord bot and webhook integration is being prepared for a future release.",
            },
        }
    }
}

/// Complete typed route identifier across the entire desktop application.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Route {
    #[default]
    Dashboard,
    Servers,
    CreateServer,
    Installations,
    Backups,
    Scheduler,
    Mods,
    Discord,
    ActivityLogs,
    NetworkAndFirewall,
    Settings,
    Help,
    About,
    ServerDetail {
        server_id: i64,
        section: ServerSection,
    },
}

/// Centralized metadata descriptor driving sidebar, toolbar, breadcrumbs, and search.
#[derive(Debug, Clone, Copy)]
pub struct RouteDescriptor {
    #[allow(dead_code)]
    pub route: Route,
    pub label: &'static str,
    pub page_title: &'static str,
    pub icon: Icon,
    #[allow(dead_code)]
    pub group: NavGroup,
    pub availability: RouteAvailability,
    pub shortcut: Option<&'static str>,
    pub breadcrumb_root: &'static str,
    #[allow(dead_code)]
    pub requires_server: bool,
    pub toolbar_actions: &'static [ToolbarActionId],
}

const DASHBOARD_ACTIONS: &[ToolbarActionId] = &[
    ToolbarActionId::DashboardRefresh,
    ToolbarActionId::DashboardPreferences,
    ToolbarActionId::CreateServer,
];
const SETTINGS_ACTIONS: &[ToolbarActionId] = &[
    ToolbarActionId::CycleAppearance,
    ToolbarActionId::OpenBackgroundMenu,
];
const SERVERS_ACTIONS: &[ToolbarActionId] = &[
    ToolbarActionId::CreateServer,
    ToolbarActionId::OpenDataFolder,
];
const HELP_ACTIONS: &[ToolbarActionId] = &[ToolbarActionId::OpenDataFolder];
const INSTALL_ACTIONS: &[ToolbarActionId] = &[
    ToolbarActionId::InstallRefresh,
    ToolbarActionId::InstallSteamCmdSetup,
    ToolbarActionId::InstallRunDiagnostics,
];
const SERVER_DETAIL_ACTIONS: &[ToolbarActionId] = &[ToolbarActionId::BackToServers];
const NO_ACTIONS: &[ToolbarActionId] = &[];

impl Route {
    pub const WORKSPACE: &'static [Route] = &[Route::Dashboard, Route::Servers];
    pub const MANAGEMENT: &'static [Route] =
        &[Route::Installations, Route::Backups, Route::Scheduler];
    pub const COMMUNITY: &'static [Route] = &[Route::Mods, Route::Discord];
    pub const SYSTEM: &'static [Route] = &[Route::ActivityLogs, Route::NetworkAndFirewall];
    pub const BOTTOM: &'static [Route] = &[Route::Settings, Route::Help, Route::About];

    pub const ALL_TOP_LEVEL: &'static [Route] = &[
        Route::Dashboard,
        Route::Servers,
        Route::CreateServer,
        Route::Installations,
        Route::Backups,
        Route::Scheduler,
        Route::Mods,
        Route::Discord,
        Route::ActivityLogs,
        Route::NetworkAndFirewall,
        Route::Settings,
        Route::Help,
        Route::About,
    ];

    /// Parses a persisted route key safely; falls back to `None` for invalid or server-scoped keys.
    pub fn from_storage_key(key: &str) -> Option<Self> {
        match key.trim() {
            "dashboard" => Some(Route::Dashboard),
            "servers" => Some(Route::Servers),
            "create_server" => Some(Route::CreateServer),
            "installations" => Some(Route::Installations),
            "backups" => Some(Route::Backups),
            "scheduler" => Some(Route::Scheduler),
            "mods" => Some(Route::Mods),
            "discord" => Some(Route::Discord),
            "activity_logs" => Some(Route::ActivityLogs),
            "network" => Some(Route::NetworkAndFirewall),
            "settings" => Some(Route::Settings),
            "help" => Some(Route::Help),
            "about" => Some(Route::About),
            _ => None,
        }
    }

    /// Returns a stable storage key for persistable top-level routes.
    pub const fn storage_key(self) -> Option<&'static str> {
        match self {
            Route::Dashboard => Some("dashboard"),
            Route::Servers => Some("servers"),
            Route::CreateServer => Some("create_server"),
            Route::Installations => Some("installations"),
            Route::Backups => Some("backups"),
            Route::Scheduler => Some("scheduler"),
            Route::Mods => Some("mods"),
            Route::Discord => Some("discord"),
            Route::ActivityLogs => Some("activity_logs"),
            Route::NetworkAndFirewall => Some("network"),
            Route::Settings => Some("settings"),
            Route::Help => Some("help"),
            Route::About => Some("about"),
            Route::ServerDetail { .. } => None,
        }
    }

    pub const fn descriptor(self) -> RouteDescriptor {
        match self {
            Route::Dashboard => RouteDescriptor {
                route: self,
                label: "Dashboard",
                page_title: "Dashboard",
                icon: Icon::Dashboard,
                group: NavGroup::Workspace,
                availability: RouteAvailability::Available,
                shortcut: Some("Ctrl+1"),
                breadcrumb_root: "Workspace",
                requires_server: false,
                toolbar_actions: DASHBOARD_ACTIONS,
            },
            Route::Servers => RouteDescriptor {
                route: self,
                label: "Servers",
                page_title: "Servers",
                icon: Icon::Server,
                group: NavGroup::Workspace,
                availability: RouteAvailability::Partial {
                    summary: "Read-only server inventory loaded from SQLite. Creation wizard and lifecycle controls are being prepared for a future release.",
                },
                shortcut: Some("Ctrl+2"),
                breadcrumb_root: "Workspace",
                requires_server: false,
                toolbar_actions: SERVERS_ACTIONS,
            },
            Route::CreateServer => RouteDescriptor {
                route: self,
                label: "Create Server",
                page_title: "Add Server",
                icon: Icon::Plus,
                group: NavGroup::Workspace,
                availability: RouteAvailability::Available,
                shortcut: None,
                breadcrumb_root: "Servers",
                requires_server: false,
                toolbar_actions: SERVER_DETAIL_ACTIONS,
            },
            Route::Installations => RouteDescriptor {
                route: self,
                label: "Installations",
                page_title: "Installations",
                icon: Icon::Download,
                group: NavGroup::Management,
                availability: RouteAvailability::Available,
                shortcut: Some("Ctrl+3"),
                breadcrumb_root: "Management",
                requires_server: false,
                toolbar_actions: INSTALL_ACTIONS,
            },
            Route::Backups => RouteDescriptor {
                route: self,
                label: "Backups",
                page_title: "Backups",
                icon: Icon::Archive,
                group: NavGroup::Management,
                availability: RouteAvailability::Unavailable {
                    target_phase: 12,
                    summary: "Backup archives, protection rules, restore, export, and server migration are being prepared for a future release.",
                },
                shortcut: None,
                breadcrumb_root: "Management",
                requires_server: false,
                toolbar_actions: NO_ACTIONS,
            },
            Route::Scheduler => RouteDescriptor {
                route: self,
                label: "Scheduler",
                page_title: "Scheduler",
                icon: Icon::CalendarClock,
                group: NavGroup::Management,
                availability: RouteAvailability::Unavailable {
                    target_phase: 13,
                    summary: "Automated restart and maintenance task scheduling is being prepared for a future release.",
                },
                shortcut: None,
                breadcrumb_root: "Management",
                requires_server: false,
                toolbar_actions: NO_ACTIONS,
            },
            Route::Mods => RouteDescriptor {
                route: self,
                label: "Mod Manager",
                page_title: "Mod Manager",
                icon: Icon::Puzzle,
                group: NavGroup::Community,
                availability: RouteAvailability::Unavailable {
                    target_phase: 14,
                    summary: "Local mod curation, Workshop sync, conflict checks, and UE4SS controls are being prepared for a future release.",
                },
                shortcut: None,
                breadcrumb_root: "Community",
                requires_server: false,
                toolbar_actions: NO_ACTIONS,
            },
            Route::Discord => RouteDescriptor {
                route: self,
                label: "Discord",
                page_title: "Discord",
                icon: Icon::Bot,
                group: NavGroup::Community,
                availability: RouteAvailability::Unavailable {
                    target_phase: 16,
                    summary: "Discord bot lifecycle, slash commands, and webhook configuration are being prepared for a future release.",
                },
                shortcut: None,
                breadcrumb_root: "Community",
                requires_server: false,
                toolbar_actions: NO_ACTIONS,
            },
            Route::ActivityLogs => RouteDescriptor {
                route: self,
                label: "Activity Logs",
                page_title: "Activity Logs",
                icon: Icon::Terminal,
                group: NavGroup::System,
                availability: RouteAvailability::Unavailable {
                    target_phase: 10,
                    summary: "Live RCON console, streaming server logs, and pop-out log windows are being prepared for a future release.",
                },
                shortcut: None,
                breadcrumb_root: "System",
                requires_server: false,
                toolbar_actions: NO_ACTIONS,
            },
            Route::NetworkAndFirewall => RouteDescriptor {
                route: self,
                label: "Network & Firewall",
                page_title: "Network & Firewall",
                icon: Icon::Network,
                group: NavGroup::System,
                availability: RouteAvailability::Unavailable {
                    target_phase: 15,
                    summary: "Port allocation, IP detection, and firewall rule management are being prepared for a future release.",
                },
                shortcut: None,
                breadcrumb_root: "System",
                requires_server: false,
                toolbar_actions: NO_ACTIONS,
            },
            Route::Settings => RouteDescriptor {
                route: self,
                label: "Settings",
                page_title: "Settings",
                icon: Icon::Settings,
                group: NavGroup::Bottom,
                availability: RouteAvailability::Partial {
                    summary: "Shell appearance, background, and window-close preferences are active. Full application settings, languages, and updater are being prepared for a future release.",
                },
                shortcut: Some("Ctrl+,"),
                breadcrumb_root: "Application",
                requires_server: false,
                toolbar_actions: SETTINGS_ACTIONS,
            },
            Route::Help => RouteDescriptor {
                route: self,
                label: "Help",
                page_title: "Help & Shortcuts",
                icon: Icon::HelpCircle,
                group: NavGroup::Bottom,
                availability: RouteAvailability::Available,
                shortcut: Some("F1"),
                breadcrumb_root: "Application",
                requires_server: false,
                toolbar_actions: HELP_ACTIONS,
            },
            Route::About => RouteDescriptor {
                route: self,
                label: "About",
                page_title: "About",
                icon: Icon::Info,
                group: NavGroup::Bottom,
                availability: RouteAvailability::Available,
                shortcut: None,
                breadcrumb_root: "Application",
                requires_server: false,
                toolbar_actions: NO_ACTIONS,
            },
            Route::ServerDetail { section, .. } => RouteDescriptor {
                route: self,
                label: section.label(),
                page_title: section.label(),
                icon: section.icon(),
                group: NavGroup::Contextual,
                availability: section.availability(),
                shortcut: None,
                breadcrumb_root: "Servers",
                requires_server: true,
                toolbar_actions: SERVER_DETAIL_ACTIONS,
            },
        }
    }

    #[allow(dead_code)]
    pub const fn label(self) -> &'static str {
        self.descriptor().label
    }

    #[allow(dead_code)]
    pub const fn icon(self) -> Icon {
        self.descriptor().icon
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub const fn target_phase(self) -> Option<u8> {
        self.descriptor().availability.target_phase()
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub const fn is_implemented(self) -> bool {
        !self.descriptor().availability.is_unavailable()
    }

    pub const fn server_id(self) -> Option<i64> {
        match self {
            Route::ServerDetail { server_id, .. } => Some(server_id),
            _ => None,
        }
    }
}
