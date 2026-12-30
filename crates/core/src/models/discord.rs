use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ServerDiscordConfig {
    pub server_id: i64,
    pub enabled: bool,
    pub dashboard_channel_id: String,
    pub dashboard_message_id: String,
    pub console_channel_id: String,
    pub chat_channel_id: String,
    pub notifications_channel_id: String,
    pub role_owner_id: String,
    pub role_admin_id: String,
    pub role_moderator_id: String,
    pub role_developer_id: String,
}
