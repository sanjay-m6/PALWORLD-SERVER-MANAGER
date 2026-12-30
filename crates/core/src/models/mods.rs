use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModItem {
    pub name: String,
    pub path: String,
    pub is_logic_mod: bool,
    pub enabled: bool,
    pub size_bytes: u64,
    pub is_workshop_mod: Option<bool>,
    pub author: Option<String>,
    pub version: Option<String>,
    pub workshop_id: Option<String>,
    pub display_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModPerformanceReport {
    pub name: String,
    pub ram_usage_mb: f64,
    pub tick_overhead_ms: f64,
    pub load_time_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModConflict {
    pub file1: String,
    pub file2: String,
    pub conflict_type: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModSnapshot {
    pub id: String,
    pub created_at: String,
    pub description: String,
    pub mod_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub name: String,
    pub title: String,
    pub description: String,
    pub summary: String,
    pub author: String,
    pub downloads: String,
    pub rating: f64,
    pub category: String,
    pub compat: String,
    pub source: String,
    pub url: String,
    pub download_url: Option<String>,
    pub picture_url: Option<String>,
    pub workshop_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModCompatibilityResult {
    pub name: String,
    pub path: String,
    pub status: String,
    pub is_logic_mod: bool,
    pub is_workshop_mod: bool,
    pub mod_version: String,
    pub last_updated: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkshopDownloadResult {
    pub success: bool,
    pub message: String,
    pub mod_name: Option<String>,
}
