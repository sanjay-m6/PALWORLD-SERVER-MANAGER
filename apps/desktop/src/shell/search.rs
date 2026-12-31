//! In-memory global search and ranked command palette provider.
//!
//! Never performs SQL queries, scans logs, calls the network, exposes secrets,
//! or triggers unimplemented destructive commands.

use psm_core::models::Server;
use psm_ui::Icon;

use crate::navigation::{Route, ServerSection};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchCategory {
    Navigation,
    Server,
    Action,
    Help,
}

impl SearchCategory {
    pub const fn label(self) -> &'static str {
        match self {
            SearchCategory::Navigation => "Navigation",
            SearchCategory::Server => "Server",
            SearchCategory::Action => "Action",
            SearchCategory::Help => "Help",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaletteAction {
    Navigate(Route),
    ToggleSidebar,
    CycleAppearance,
    OpenNotifications,
    OpenDataFolder,
}

#[derive(Debug, Clone)]
pub struct SearchResult {
    #[allow(dead_code)]
    pub id: String,
    pub label: String,
    pub description: Option<String>,
    pub category: SearchCategory,
    pub icon: Icon,
    pub shortcut: Option<&'static str>,
    pub action: PaletteAction,
    score: u32,
}

#[derive(Debug, Clone)]
struct Candidate {
    id: String,
    label: String,
    description: Option<String>,
    keywords: String,
    category: SearchCategory,
    icon: Icon,
    shortcut: Option<&'static str>,
    action: PaletteAction,
}

/// Builds ranked command palette results from real routes, server summaries, and safe actions.
pub fn search_commands(query: &str, servers: &[Server], limit: usize) -> Vec<SearchResult> {
    let candidates = build_candidates(servers);
    let q = query.trim().to_lowercase();

    let mut ranked: Vec<SearchResult> = if q.is_empty() {
        candidates
            .into_iter()
            .enumerate()
            .map(|(idx, c)| SearchResult {
                id: c.id,
                label: c.label,
                description: c.description,
                category: c.category,
                icon: c.icon,
                shortcut: c.shortcut,
                action: c.action,
                score: 1000u32.saturating_sub(idx as u32),
            })
            .collect()
    } else {
        candidates
            .into_iter()
            .filter_map(|c| {
                let score = rank_match(&q, &c.label, &c.keywords)?;
                Some(SearchResult {
                    id: c.id,
                    label: c.label,
                    description: c.description,
                    category: c.category,
                    icon: c.icon,
                    shortcut: c.shortcut,
                    action: c.action,
                    score,
                })
            })
            .collect()
    };

    ranked.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| a.label.cmp(&b.label)));
    ranked.truncate(limit.max(1));
    ranked
}

fn build_candidates(servers: &[Server]) -> Vec<Candidate> {
    let mut out = Vec::with_capacity(Route::ALL_TOP_LEVEL.len() + servers.len() + 6);

    for &route in Route::ALL_TOP_LEVEL {
        let desc = route.descriptor();
        let (category, description) = match route {
            Route::Help | Route::About => (SearchCategory::Help, Some(desc.page_title.to_string())),
            _ if desc.availability.is_unavailable() => (
                SearchCategory::Navigation,
                Some("View availability details".to_string()),
            ),
            _ => (
                SearchCategory::Navigation,
                Some(desc.breadcrumb_root.to_string()),
            ),
        };
        out.push(Candidate {
            id: format!("route-{}", desc.label),
            label: desc.label.to_string(),
            description,
            keywords: format!("{} {}", desc.page_title, desc.breadcrumb_root),
            category,
            icon: desc.icon,
            shortcut: desc.shortcut,
            action: PaletteAction::Navigate(route),
        });
    }

    // Existing in-memory server records (never exposes passwords, tokens, or notes that may hold secrets).
    for srv in servers {
        out.push(Candidate {
            id: format!("server-{}", srv.id),
            label: srv.name.clone(),
            description: Some(format!("ID {} · Game port {}", srv.id, srv.ports.game_port)),
            keywords: format!("server {} overview", srv.id),
            category: SearchCategory::Server,
            icon: Icon::Server,
            shortcut: None,
            action: PaletteAction::Navigate(Route::ServerDetail {
                server_id: srv.id,
                section: ServerSection::Overview,
            }),
        });
    }

    out.push(Candidate {
        id: "action-toggle-sidebar".to_string(),
        label: "Toggle Sidebar".to_string(),
        description: Some("Expand or collapse navigation rail".to_string()),
        keywords: "collapse expand rail menu navigation".to_string(),
        category: SearchCategory::Action,
        icon: Icon::PanelLeft,
        shortcut: Some("Ctrl+B"),
        action: PaletteAction::ToggleSidebar,
    });
    out.push(Candidate {
        id: "action-notifications".to_string(),
        label: "Open Notification Center".to_string(),
        description: Some("Inspect session notifications and errors".to_string()),
        keywords: "alerts bell errors warnings".to_string(),
        category: SearchCategory::Action,
        icon: Icon::Bell,
        shortcut: Some("Ctrl+Shift+N"),
        action: PaletteAction::OpenNotifications,
    });
    out.push(Candidate {
        id: "action-appearance".to_string(),
        label: "Cycle Appearance Mode".to_string(),
        description: Some(
            "Switch between glass, opaque, light, and high-contrast modes".to_string(),
        ),
        keywords: "theme dark light contrast appearance".to_string(),
        category: SearchCategory::Action,
        icon: Icon::Palette,
        shortcut: None,
        action: PaletteAction::CycleAppearance,
    });
    out.push(Candidate {
        id: "action-data-folder".to_string(),
        label: "Open Application Data Folder".to_string(),
        description: Some("Open the local database and log directory".to_string()),
        keywords: "directory files logs database explorer".to_string(),
        category: SearchCategory::Action,
        icon: Icon::FolderOpen,
        shortcut: None,
        action: PaletteAction::OpenDataFolder,
    });

    out
}

/// Ranks match quality: 1. Exact, 2. Prefix, 3. Word prefix, 4. Substring, 5. Fuzzy subsequence.
fn rank_match(query_lower: &str, label: &str, keywords: &str) -> Option<u32> {
    let label_lower = label.to_lowercase();
    let kw_lower = keywords.to_lowercase();

    if label_lower == query_lower {
        return Some(1000);
    }
    if label_lower.starts_with(query_lower) {
        return Some(850 - label_lower.len().min(100) as u32);
    }
    if label_lower
        .split(|c: char| !c.is_alphanumeric())
        .any(|w| w.starts_with(query_lower))
    {
        return Some(700 - label_lower.len().min(100) as u32);
    }
    if label_lower.contains(query_lower) {
        return Some(550 - label_lower.len().min(100) as u32);
    }
    if kw_lower
        .split(|c: char| !c.is_alphanumeric())
        .any(|w| w.starts_with(query_lower))
    {
        return Some(400);
    }
    if kw_lower.contains(query_lower) {
        return Some(300);
    }
    if is_subsequence(query_lower, &label_lower) {
        return Some(200);
    }
    None
}

fn is_subsequence(needle: &str, haystack: &str) -> bool {
    let mut n = needle.chars();
    let Some(mut cur) = n.next() else {
        return true;
    };
    for h in haystack.chars() {
        if h == cur {
            if let Some(next) = n.next() {
                cur = next;
            } else {
                return true;
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use psm_core::models::{RconConfig, RestApiConfig, ServerPorts, ServerStatus};
    use std::path::PathBuf;

    fn mk_server(id: i64, name: &str, admin_password: &str) -> Server {
        Server {
            id,
            name: name.to_string(),
            description: String::new(),
            install_path: PathBuf::from("C:/srv"),
            save_path: String::new(),
            status: ServerStatus::Stopped,
            ports: ServerPorts {
                game_port: 8211,
                query_port: 27015,
                rcon_port: 25575,
                rest_api_port: 8212,
            },
            rcon_config: RconConfig {
                enabled: false,
                password: admin_password.to_string(),
            },
            rest_api_config: RestApiConfig {
                enabled: false,
                port: 8212,
            },
            max_players: 32,
            admin_password: admin_password.to_string(),
            server_password: Some(admin_password.to_string()),
            is_public: false,
            preset: "balanced".to_string(),
            startup_args: None,
            crossplay_platforms: String::new(),
            auto_start: false,
            auto_restart_schedule: None,
            created_at: String::new(),
            last_started: None,
            config_json: "{}".to_string(),
            branch: "public".to_string(),
            host: "127.0.0.1".to_string(),
            is_remote: false,
            auto_restart: false,
            run_as_admin: false,
            optimize_ram: false,
        }
    }

    #[test]
    fn ranks_exact_then_prefix_then_word_then_fuzzy() {
        let servers = vec![
            mk_server(1, "Alpha", ""),
            mk_server(2, "Alpha Survival", ""),
            mk_server(3, "Community Alpha", ""),
            mk_server(4, "A_l_p_h_a_x", ""),
        ];
        let results = search_commands("alpha", &servers, 10);
        assert_eq!(results[0].label, "Alpha");
        assert_eq!(results[1].label, "Alpha Survival");
        assert_eq!(results[2].label, "Community Alpha");
        assert!(results[0].score > results[1].score);
        assert!(results[1].score > results[2].score);
        assert!(results[2].score > results[3].score);
    }

    #[test]
    fn handles_unicode_empty_and_never_exposes_secret_passwords() {
        let servers = vec![mk_server(1, "日本語サーバー", "TopSecretValue")];
        let uni = search_commands("日本", &servers, 10);
        assert_eq!(uni.len(), 1);
        assert_eq!(uni[0].label, "日本語サーバー");

        let leak = search_commands("TopSecretValue", &servers, 10);
        assert!(leak.is_empty());

        let none = search_commands("zzzzqqqxxx", &servers, 10);
        assert!(none.is_empty());
    }
}
