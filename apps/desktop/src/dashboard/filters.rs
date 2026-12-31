//! Case-insensitive, Unicode-safe search, filtering, stable sorting, and layout modes.

use std::collections::{BTreeSet, HashMap};

use psm_core::models::{Server, ServerStatus};

use crate::dashboard::health::{evaluate_server_health, HealthState};
use crate::dashboard::metrics::ServerMetrics;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DashboardLayout {
    #[default]
    Grid,
    List,
}

impl DashboardLayout {
    pub const fn storage_key(self) -> &'static str {
        match self {
            DashboardLayout::Grid => "grid",
            DashboardLayout::List => "list",
        }
    }

    pub fn from_storage_key(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "list" => DashboardLayout::List,
            _ => DashboardLayout::Grid,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ServerFilter {
    #[default]
    All,
    Online,
    Offline,
    Transitional,
    Attention,
    Local,
    Remote,
    Favorite,
}

impl ServerFilter {
    pub const ALL: &'static [ServerFilter] = &[
        ServerFilter::All,
        ServerFilter::Online,
        ServerFilter::Offline,
        ServerFilter::Transitional,
        ServerFilter::Attention,
        ServerFilter::Local,
        ServerFilter::Remote,
        ServerFilter::Favorite,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            ServerFilter::All => "All",
            ServerFilter::Online => "Online",
            ServerFilter::Offline => "Offline",
            ServerFilter::Transitional => "Transitional",
            ServerFilter::Attention => "Attention",
            ServerFilter::Local => "Local",
            ServerFilter::Remote => "Remote",
            ServerFilter::Favorite => "Favorites",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ServerSort {
    #[default]
    Name,
    Status,
    Players,
    Cpu,
    Memory,
    Uptime,
    RecentlyAdded,
}

impl ServerSort {
    #[allow(dead_code)]
    pub const ALL: &'static [ServerSort] = &[
        ServerSort::Name,
        ServerSort::Status,
        ServerSort::Players,
        ServerSort::Cpu,
        ServerSort::Memory,
        ServerSort::Uptime,
        ServerSort::RecentlyAdded,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            ServerSort::Name => "Name",
            ServerSort::Status => "Status",
            ServerSort::Players => "Players",
            ServerSort::Cpu => "CPU",
            ServerSort::Memory => "Memory",
            ServerSort::Uptime => "Uptime",
            ServerSort::RecentlyAdded => "Recent",
        }
    }

    pub const fn storage_key(self) -> &'static str {
        match self {
            ServerSort::Name => "name",
            ServerSort::Status => "status",
            ServerSort::Players => "players",
            ServerSort::Cpu => "cpu",
            ServerSort::Memory => "memory",
            ServerSort::Uptime => "uptime",
            ServerSort::RecentlyAdded => "recent",
        }
    }

    pub fn from_storage_key(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "status" => ServerSort::Status,
            "players" => ServerSort::Players,
            "cpu" => ServerSort::Cpu,
            "memory" => ServerSort::Memory,
            "uptime" => ServerSort::Uptime,
            "recent" => ServerSort::RecentlyAdded,
            _ => ServerSort::Name,
        }
    }
}

/// Filters and stably sorts servers using only non-sensitive metadata (`name`, `id`, `host`, `branch`).
/// Unknown numeric metrics always sort after known values.
pub fn filter_and_sort_ids(
    servers: &[Server],
    metrics: &HashMap<i64, ServerMetrics>,
    favorites: &BTreeSet<i64>,
    query: &str,
    filter: ServerFilter,
    sort: ServerSort,
    sort_desc: bool,
) -> Vec<i64> {
    let q = query.trim().to_lowercase();
    let mut matched: Vec<&Server> = servers
        .iter()
        .filter(|s| matches_filter(s, metrics.get(&s.id), favorites, filter))
        .filter(|s| matches_query(s, &q))
        .collect();

    matched.sort_by(|a, b| {
        let ord = match sort {
            ServerSort::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            ServerSort::Status => status_rank(&a.status).cmp(&status_rank(&b.status)),
            ServerSort::Players => cmp_opt_desc_unknown_last(
                metrics.get(&a.id).and_then(|m| m.players_online),
                metrics.get(&b.id).and_then(|m| m.players_online),
            ),
            ServerSort::Cpu => cmp_opt_f32_unknown_last(
                metrics.get(&a.id).and_then(|m| m.cpu_usage_pct),
                metrics.get(&b.id).and_then(|m| m.cpu_usage_pct),
            ),
            ServerSort::Memory => cmp_opt_desc_unknown_last(
                metrics.get(&a.id).and_then(|m| m.memory_mib),
                metrics.get(&b.id).and_then(|m| m.memory_mib),
            ),
            ServerSort::Uptime => cmp_opt_desc_unknown_last(
                metrics.get(&a.id).and_then(|m| m.uptime_seconds),
                metrics.get(&b.id).and_then(|m| m.uptime_seconds),
            ),
            ServerSort::RecentlyAdded => b.created_at.cmp(&a.created_at),
        };
        let ordered = if sort_desc && matches!(sort, ServerSort::Name | ServerSort::Status) {
            ord.reverse()
        } else {
            ord
        };
        ordered
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.id.cmp(&b.id))
    });

    matched.into_iter().map(|s| s.id).collect()
}

fn matches_filter(
    server: &Server,
    m: Option<&ServerMetrics>,
    favorites: &BTreeSet<i64>,
    filter: ServerFilter,
) -> bool {
    match filter {
        ServerFilter::All => true,
        ServerFilter::Online => {
            matches!(server.status, ServerStatus::Running | ServerStatus::Online)
        }
        ServerFilter::Offline => server.status == ServerStatus::Stopped,
        ServerFilter::Transitional => matches!(
            server.status,
            ServerStatus::Starting
                | ServerStatus::Stopping
                | ServerStatus::Restarting
                | ServerStatus::Updating
        ),
        ServerFilter::Attention => {
            let (health, _) = evaluate_server_health(server, m);
            matches!(health, HealthState::Attention | HealthState::Critical)
        }
        ServerFilter::Local => !server.is_remote,
        ServerFilter::Remote => server.is_remote,
        ServerFilter::Favorite => favorites.contains(&server.id),
    }
}

fn matches_query(server: &Server, query_lower: &str) -> bool {
    if query_lower.is_empty() {
        return true;
    }
    server.name.to_lowercase().contains(query_lower)
        || server.id.to_string().contains(query_lower)
        || server.host.to_lowercase().contains(query_lower)
        || server.branch.to_lowercase().contains(query_lower)
}

fn status_rank(status: &ServerStatus) -> u8 {
    match status {
        ServerStatus::Crashed => 0,
        ServerStatus::Running | ServerStatus::Online => 1,
        ServerStatus::Starting
        | ServerStatus::Restarting
        | ServerStatus::Updating
        | ServerStatus::Stopping => 2,
        ServerStatus::Stopped => 3,
    }
}

fn cmp_opt_desc_unknown_last<T: Ord>(a: Option<T>, b: Option<T>) -> std::cmp::Ordering {
    match (a, b) {
        (Some(va), Some(vb)) => vb.cmp(&va),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => std::cmp::Ordering::Equal,
    }
}

fn cmp_opt_f32_unknown_last(a: Option<f32>, b: Option<f32>) -> std::cmp::Ordering {
    match (a, b) {
        (Some(va), Some(vb)) => vb.total_cmp(&va),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => std::cmp::Ordering::Equal,
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use psm_core::models::{RconConfig, RestApiConfig, ServerPorts};
    use std::path::PathBuf;

    pub fn mk_srv(
        id: i64,
        name: &str,
        status: ServerStatus,
        is_remote: bool,
        secret: &str,
    ) -> Server {
        Server {
            id,
            name: name.to_string(),
            description: String::new(),
            install_path: PathBuf::from(format!("C:/srv/{id}")),
            save_path: String::new(),
            status,
            ports: ServerPorts {
                game_port: 8211 + id as u16,
                query_port: 27015,
                rcon_port: 25575,
                rest_api_port: 8212,
            },
            rcon_config: RconConfig {
                enabled: false,
                password: secret.to_string(),
            },
            rest_api_config: RestApiConfig {
                enabled: false,
                port: 8212,
            },
            max_players: 32,
            admin_password: secret.to_string(),
            server_password: Some(secret.to_string()),
            is_public: false,
            preset: "balanced".into(),
            startup_args: None,
            crossplay_platforms: String::new(),
            auto_start: false,
            auto_restart_schedule: None,
            created_at: format!("2026-01-0{id}"),
            last_started: None,
            config_json: "{}".into(),
            branch: "public".into(),
            host: "127.0.0.1".into(),
            is_remote,
            auto_restart: false,
            run_as_admin: false,
            optimize_ram: false,
        }
    }

    #[test]
    fn filters_unicode_never_matches_passwords_and_sorts_unknown_last() {
        let servers = vec![
            mk_srv(1, "Alpha", ServerStatus::Running, false, "TopSecretPwd"),
            mk_srv(2, "日本", ServerStatus::Stopped, true, "OtherPwd"),
            mk_srv(3, "Beta", ServerStatus::Running, false, "NoMatch"),
        ];
        let mut metrics = HashMap::new();
        metrics.insert(
            3,
            ServerMetrics {
                cpu_usage_pct: Some(42.0),
                ..ServerMetrics::default()
            },
        );
        let mut favs = BTreeSet::new();
        favs.insert(2);

        assert!(filter_and_sort_ids(
            &servers,
            &metrics,
            &favs,
            "TopSecretPwd",
            ServerFilter::All,
            ServerSort::Name,
            false
        )
        .is_empty());
        assert_eq!(
            filter_and_sort_ids(
                &servers,
                &metrics,
                &favs,
                "日",
                ServerFilter::Favorite,
                ServerSort::Name,
                false
            ),
            vec![2]
        );
        let by_cpu = filter_and_sort_ids(
            &servers,
            &metrics,
            &favs,
            "",
            ServerFilter::All,
            ServerSort::Cpu,
            false,
        );
        assert_eq!(by_cpu[0], 3, "known CPU metric must sort before unknown");
        assert_eq!(
            filter_and_sort_ids(
                &servers,
                &metrics,
                &favs,
                "",
                ServerFilter::Remote,
                ServerSort::Name,
                false
            ),
            vec![2]
        );
    }
}
