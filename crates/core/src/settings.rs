//! Canonical SQLite settings keys, including replacements for legacy `localStorage` keys.

pub const THEME: &str = "theme";
pub const LANGUAGE: &str = "language";
pub const START_MINIMIZED_TO_TRAY: &str = "start_minimized_to_tray";
pub const AUTO_CHECK_UPDATES: &str = "auto_check_updates";
pub const STEAMCMD_PATH: &str = "steamcmd_path";
pub const DEFAULT_INSTALL_DIR: &str = "default_install_dir";
pub const NOTIFICATION_SOUND: &str = "notification_sound";
pub const NEXUS_API_KEY: &str = "nexus_api_key";
pub const CURSEFORGE_API_KEY: &str = "curseforge_api_key";
pub const DISCORD_BOT_ENABLED: &str = "discord_bot_enabled";
pub const DISCORD_BOT_TOKEN: &str = "discord_bot_token";
pub const DISCORD_WEBHOOK_URL: &str = "discord_webhook_url";

// Native replacements for the 6 legacy browser localStorage keys.
pub const DEBUG_MODE: &str = "debug_mode";
pub const AUTO_UPDATE: &str = "auto_update";
pub const SUPPRESS_DONATION_ALERT: &str = "suppress_donation_alert";
pub const LAST_DONATION_ALERT_TIME: &str = "last_donation_alert_time";
/// Tracks whether the application has completed its first-launch initialization.
/// Distinguishes a brand-new installation from an existing installation with zero servers.
pub const FIRST_LAUNCH_COMPLETED: &str = "first_launch_completed";

// Phase 4 desktop shell & window state persistence keys.
pub const WINDOW_WIDTH: &str = "shell_window_width";
pub const WINDOW_HEIGHT: &str = "shell_window_height";
pub const WINDOW_X: &str = "shell_window_x";
pub const WINDOW_Y: &str = "shell_window_y";
pub const WINDOW_MAXIMIZED: &str = "shell_window_maximized";
pub const SIDEBAR_COLLAPSED: &str = "shell_sidebar_collapsed";
pub const LAST_ROUTE: &str = "shell_last_route";
pub const CLOSE_TO_TRAY: &str = "shell_close_to_tray";
pub const SHELL_BACKGROUND_POLICY: &str = "shell_background_policy";
pub const SHELL_DENSITY: &str = "shell_density";

// Phase 5 dashboard presentation & personalization keys.
pub const DASHBOARD_LAYOUT: &str = "dashboard_layout";
pub const DASHBOARD_DENSITY: &str = "dashboard_density";
pub const DASHBOARD_SORT: &str = "dashboard_sort";
pub const DASHBOARD_CHART_RANGE: &str = "dashboard_chart_range";
pub const DASHBOARD_SHOW_CHARTS: &str = "dashboard_show_charts";
pub const DASHBOARD_SHOW_ACTIVITY: &str = "dashboard_show_activity";
pub const DASHBOARD_SHOW_OPERATIONS: &str = "dashboard_show_operations";
pub const DASHBOARD_FAVORITES: &str = "dashboard_favorite_servers";

/// Per-server key replacing legacy `rcon_autoconnect_${serverId}` in `localStorage`.
pub fn rcon_autoconnect_key(server_id: i64) -> String {
    format!("rcon_autoconnect_{}", server_id)
}
