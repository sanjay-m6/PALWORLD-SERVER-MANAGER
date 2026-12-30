//! Preserved updater endpoint and public key metadata from v1.11.0 `tauri.conf.json`.
//! Native signed updater execution is scheduled for Phase 17 / Phase 19.

pub const LEGACY_UPDATER_ENDPOINT: &str =
    "https://github.com/sanjay-m6/PALWORLD-SERVER-MANAGER/releases/latest/download/latest.json";

pub const LEGACY_UPDATER_PUBKEY_BASE64: &str =
    "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IEYwMEFGOEE3RUY0RTgxMDYKUldRR2dVN3ZwL2dLOFBkOFBNaERWMDNjQ3BRa0tlUXVqSDVYMXFRQkxrKzZGZC94NkFYeEJoRkgK";

#[derive(Debug, Clone)]
pub struct UpdaterMetadata {
    pub endpoint: &'static str,
    pub pubkey_base64: &'static str,
}

impl Default for UpdaterMetadata {
    fn default() -> Self {
        Self {
            endpoint: LEGACY_UPDATER_ENDPOINT,
            pubkey_base64: LEGACY_UPDATER_PUBKEY_BASE64,
        }
    }
}
