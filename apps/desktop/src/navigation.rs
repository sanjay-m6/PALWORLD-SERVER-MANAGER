//! Application route definitions mapping honestly to the 20-phase roadmap.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Route {
    #[default]
    Foundation,
    Dashboard,
    CreateServer,
    Installations,
    ServerOverview,
    ConfigEditor,
    ConsoleAndLogs,
    Players,
    Backups,
    Scheduler,
    Mods,
    NetworkAndFirewall,
    Discord,
    Settings,
}

impl Route {
    pub const ALL: &'static [Route] = &[
        Route::Foundation,
        Route::Dashboard,
        Route::CreateServer,
        Route::Installations,
        Route::ServerOverview,
        Route::ConfigEditor,
        Route::ConsoleAndLogs,
        Route::Players,
        Route::Backups,
        Route::Scheduler,
        Route::Mods,
        Route::NetworkAndFirewall,
        Route::Discord,
        Route::Settings,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Route::Foundation => "Foundation Status",
            Route::Dashboard => "Dashboard",
            Route::CreateServer => "Create / Import",
            Route::Installations => "Installations",
            Route::ServerOverview => "Server Overview",
            Route::ConfigEditor => "Config Editor",
            Route::ConsoleAndLogs => "RCON & Logs",
            Route::Players => "Players & Bans",
            Route::Backups => "Backups",
            Route::Scheduler => "Scheduler",
            Route::Mods => "Mods",
            Route::NetworkAndFirewall => "Network & Firewall",
            Route::Discord => "Discord",
            Route::Settings => "Settings",
        }
    }

    pub fn target_phase(self) -> Option<u8> {
        match self {
            Route::Foundation => None,
            Route::Dashboard => Some(5),
            Route::CreateServer => Some(6),
            Route::Installations => Some(7),
            Route::ServerOverview => Some(8),
            Route::ConfigEditor => Some(9),
            Route::ConsoleAndLogs => Some(10),
            Route::Players => Some(11),
            Route::Backups => Some(12),
            Route::Scheduler => Some(13),
            Route::Mods => Some(14),
            Route::NetworkAndFirewall => Some(15),
            Route::Discord => Some(16),
            Route::Settings => Some(17),
        }
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn is_implemented(self) -> bool {
        self.target_phase().is_none()
    }

    pub fn icon(self) -> psm_ui::Icon {
        match self {
            Route::Foundation => psm_ui::Icon::Layers,
            Route::Dashboard => psm_ui::Icon::Dashboard,
            Route::CreateServer => psm_ui::Icon::Plus,
            Route::Installations => psm_ui::Icon::Download,
            Route::ServerOverview => psm_ui::Icon::Server,
            Route::ConfigEditor => psm_ui::Icon::FileCog,
            Route::ConsoleAndLogs => psm_ui::Icon::Terminal,
            Route::Players => psm_ui::Icon::Users,
            Route::Backups => psm_ui::Icon::Archive,
            Route::Scheduler => psm_ui::Icon::CalendarClock,
            Route::Mods => psm_ui::Icon::Puzzle,
            Route::NetworkAndFirewall => psm_ui::Icon::Network,
            Route::Discord => psm_ui::Icon::Bot,
            Route::Settings => psm_ui::Icon::Settings,
        }
    }
}
