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

/// Per-server key replacing legacy `rcon_autoconnect_${serverId}` in `localStorage`.
pub fn rcon_autoconnect_key(server_id: i64) -> String {
    format!("rcon_autoconnect_{}", server_id)
}
