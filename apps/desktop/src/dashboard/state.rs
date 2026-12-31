//! Centralized Dashboard state, overview statistic computation, operation summaries,
//! and bounded single-in-flight monitoring guards.

use std::collections::{BTreeMap, HashMap};
use std::time::{Duration, Instant};

use psm_core::models::{InstallState, Server, ServerStatus};

use crate::dashboard::actions::{ConfirmServerDialog, PendingActionTracker};
use crate::dashboard::activity::ActivityTimeline;
use crate::dashboard::config::{DISK_POLL_INTERVAL, RECONCILE_INTERVAL};
use crate::dashboard::filters::{filter_and_sort_ids, DashboardLayout, ServerFilter, ServerSort};
use crate::dashboard::health::HealthTracker;
use crate::dashboard::metrics::{
    freshness_for, HostMetricsSnapshot, MetricFreshness, MetricsHistory, ServerMetrics,
};
use crate::dashboard::preferences::DashboardPreferences;

/// Active background job summary displayed in the Dashboard operations panel.
#[derive(Debug, Clone)]
pub struct ActiveOperationSummary {
    #[allow(dead_code)]
    pub id: String,
    #[allow(dead_code)]
    pub server_id: i64,
    pub server_name: String,
    pub op_type: &'static str,
    pub stage: String,
    pub progress_fraction: Option<f32>,
    pub elapsed_seconds: u64,
    pub cancellable: bool,
}

/// Real overview statistics for the four primary top metric cards.
#[derive(Debug, Clone, Default)]
pub struct OverviewStats {
    pub total_servers: usize,
    pub local_servers: usize,
    pub remote_servers: usize,
    pub running_servers: usize,
    pub stopped_servers: usize,
    pub transitional_servers: usize,
    pub crashed_servers: usize,
    pub known_players: Option<u32>,
    pub known_capacity: Option<u32>,
    pub reporting_online_servers: usize,
    pub active_operations: usize,
    pub active_installs: usize,
    pub active_backups: usize,
}

/// Computes strictly honest statistics from real inventory, metrics, and operations.
/// Never turns unreported player counts into `0`, and never counts `Starting` as `Online`.
pub fn compute_overview_stats(
    servers: &[Server],
    metrics: &HashMap<i64, ServerMetrics>,
    installs: &BTreeMap<i64, InstallState>,
    backups_active: usize,
    pending_lifecycle: usize,
) -> OverviewStats {
    let mut stats = OverviewStats {
        total_servers: servers.len(),
        active_installs: installs.values().filter(|s| s.is_installing).count(),
        active_backups: backups_active,
        ..OverviewStats::default()
    };

    let mut player_sum = 0u32;
    let mut cap_sum = 0u32;
    let mut any_reported = false;

    for srv in servers {
        if srv.is_remote {
            stats.remote_servers += 1;
        } else {
            stats.local_servers += 1;
        }
        match srv.status {
            ServerStatus::Running | ServerStatus::Online => {
                stats.running_servers += 1;
                if let Some(m) = metrics.get(&srv.id) {
                    if let Some(p) = m.players_online {
                        any_reported = true;
                        player_sum = player_sum.saturating_add(p);
                        cap_sum =
                            cap_sum.saturating_add(m.players_capacity.unwrap_or(srv.max_players));
                        stats.reporting_online_servers += 1;
                    }
                }
            }
            ServerStatus::Stopped => stats.stopped_servers += 1,
            ServerStatus::Starting
            | ServerStatus::Stopping
            | ServerStatus::Restarting
            | ServerStatus::Updating => stats.transitional_servers += 1,
            ServerStatus::Crashed => stats.crashed_servers += 1,
        }
    }

    if any_reported {
        stats.known_players = Some(player_sum);
        stats.known_capacity = Some(cap_sum);
    }
    stats.active_operations = stats.active_installs + stats.active_backups + pending_lifecycle;
    stats
}

/// Guards each monitoring source so at most one request runs in flight at a time.
#[derive(Debug, Default)]
pub struct RefreshGuard {
    pub next_request_id: u64,
    pub host_in_flight: Option<u64>,
    pub reconcile_in_flight: Option<u64>,
    pub disk_in_flight: Option<u64>,
    pub last_reconcile_at: Option<Instant>,
    pub last_disk_at: Option<Instant>,
}

impl RefreshGuard {
    pub fn begin_host(&mut self) -> Option<u64> {
        if self.host_in_flight.is_some() {
            return None;
        }
        self.next_request_id += 1;
        let id = self.next_request_id;
        self.host_in_flight = Some(id);
        Some(id)
    }

    pub fn accept_host(&mut self, request_id: u64) -> bool {
        if self.host_in_flight == Some(request_id) {
            self.host_in_flight = None;
            true
        } else {
            false
        }
    }

    pub fn begin_reconcile(&mut self, now: Instant, force: bool) -> Option<u64> {
        if self.reconcile_in_flight.is_some() {
            return None;
        }
        if !force {
            if let Some(last) = self.last_reconcile_at {
                if now.saturating_duration_since(last) < RECONCILE_INTERVAL {
                    return None;
                }
            }
        }
        self.next_request_id += 1;
        let id = self.next_request_id;
        self.reconcile_in_flight = Some(id);
        self.last_reconcile_at = Some(now);
        Some(id)
    }

    pub fn accept_reconcile(&mut self, request_id: u64) -> bool {
        if self.reconcile_in_flight == Some(request_id) {
            self.reconcile_in_flight = None;
            true
        } else {
            false
        }
    }

    pub fn begin_disk(&mut self, now: Instant, force: bool) -> Option<u64> {
        if self.disk_in_flight.is_some() {
            return None;
        }
        if !force {
            if let Some(last) = self.last_disk_at {
                if now.saturating_duration_since(last) < DISK_POLL_INTERVAL {
                    return None;
                }
            }
        }
        self.next_request_id += 1;
        let id = self.next_request_id;
        self.disk_in_flight = Some(id);
        self.last_disk_at = Some(now);
        Some(id)
    }

    pub fn accept_disk(&mut self, request_id: u64) -> bool {
        if self.disk_in_flight == Some(request_id) {
            self.disk_in_flight = None;
            true
        } else {
            false
        }
    }
}

/// Complete state owned by the Phase 5 Dashboard module.
#[derive(Debug, Default)]
pub struct DashboardState {
    pub prefs: DashboardPreferences,
    pub search_query: String,
    pub filter: ServerFilter,
    pub sort: ServerSort,
    pub sort_desc: bool,
    pub list_page: usize,
    pub preferences_open: bool,
    pub context_menu_server_id: Option<i64>,
    pub confirm_dialog: Option<ConfirmServerDialog>,
    pub banner: Option<(String, bool)>,
    pub copied_address: Option<String>,
    pub host_snapshot: Option<HostMetricsSnapshot>,
    pub host_failed: Option<String>,
    pub server_metrics: HashMap<i64, ServerMetrics>,
    pub history: MetricsHistory,
    pub health: HealthTracker,
    pub activity: ActivityTimeline,
    pub active_installs: BTreeMap<i64, InstallState>,
    pub active_backups: BTreeMap<i64, String>,
    pub pending_actions: PendingActionTracker,
    pub refresh: RefreshGuard,
    pub prefs_dirty_since: Option<Instant>,
    pub artwork_requested: bool,
    pub artwork_ready: bool,
}

impl DashboardState {
    pub fn apply_preferences(&mut self, prefs: DashboardPreferences, valid_server_ids: &[i64]) {
        self.prefs = prefs;
        self.prefs.prune_removed_servers(valid_server_ids);
        self.sort = self.prefs.default_sort;
    }

    pub fn host_freshness(&self, now: Instant) -> MetricFreshness {
        freshness_for(
            self.host_snapshot.as_ref().map(|s| s.sampled_at),
            self.host_failed.is_some(),
            now,
        )
    }

    pub fn layout(&self) -> DashboardLayout {
        self.prefs.layout
    }

    pub fn visible_server_ids(&self, servers: &[Server]) -> Vec<i64> {
        filter_and_sort_ids(
            servers,
            &self.server_metrics,
            &self.prefs.favorites,
            &self.search_query,
            self.filter,
            self.sort,
            self.sort_desc,
        )
    }

    pub fn overview_stats(&self, servers: &[Server]) -> OverviewStats {
        compute_overview_stats(
            servers,
            &self.server_metrics,
            &self.active_installs,
            self.active_backups.len(),
            self.pending_actions.len(),
        )
    }

    pub fn active_operations(&self, servers: &[Server]) -> Vec<ActiveOperationSummary> {
        let name_of = |id: i64| {
            servers
                .iter()
                .find(|s| s.id == id)
                .map(|s| s.name.clone())
                .unwrap_or_else(|| format!("Server #{id}"))
        };

        let mut ops = Vec::new();
        for inst in self.active_installs.values().filter(|s| s.is_installing) {
            let frac = if inst.bytes_total > 0 {
                Some((inst.bytes_downloaded as f32 / inst.bytes_total as f32).clamp(0.0, 1.0))
            } else if inst.progress.is_finite() && inst.progress > 0.0 {
                Some((inst.progress / 100.0).clamp(0.0, 1.0))
            } else {
                None
            };
            ops.push(ActiveOperationSummary {
                id: format!("inst-{}", inst.server_id),
                server_id: inst.server_id,
                server_name: name_of(inst.server_id),
                op_type: "Installation / Update",
                stage: inst.stage.to_string(),
                progress_fraction: frac,
                elapsed_seconds: inst.elapsed_seconds,
                cancellable: true,
            });
        }
        for (&sid, stage) in &self.active_backups {
            ops.push(ActiveOperationSummary {
                id: format!("bak-{sid}"),
                server_id: sid,
                server_name: name_of(sid),
                op_type: "Backup",
                stage: stage.clone(),
                progress_fraction: None,
                elapsed_seconds: 0,
                cancellable: false,
            });
        }
        for (sid, act) in self.pending_actions.iter() {
            ops.push(ActiveOperationSummary {
                id: format!("act-{sid}"),
                server_id: sid,
                server_name: name_of(sid),
                op_type: "Lifecycle",
                stage: act.label().to_string(),
                progress_fraction: None,
                elapsed_seconds: 0,
                cancellable: false,
            });
        }
        ops
    }

    pub fn needs_prefs_timer(&self) -> bool {
        self.prefs_dirty_since.is_some()
    }

    pub fn min_disk_free(&self) -> Option<(i64, u64)> {
        self.server_metrics
            .iter()
            .filter_map(|(&id, m)| m.disk_available_bytes.map(|b| (id, b)))
            .min_by_key(|&(_, b)| b)
    }

    pub fn prune_removed_servers(&mut self, servers: &[Server]) {
        let valid_ids: Vec<i64> = servers.iter().map(|s| s.id).collect();
        self.server_metrics.retain(|id, _| valid_ids.contains(id));
        self.prefs.prune_removed_servers(&valid_ids);
        if let Some(sel) = self.context_menu_server_id {
            if !valid_ids.contains(&sel) {
                self.context_menu_server_id = None;
            }
        }
    }

    pub fn prefs_debounce_ready(&self, now: Instant) -> bool {
        self.prefs_dirty_since
            .is_some_and(|t| now.saturating_duration_since(t) >= Duration::from_millis(600))
    }

    /// Returns true if any monitoring request is actively running.
    #[allow(dead_code)]
    pub fn is_refreshing(&self) -> bool {
        self.refresh.host_in_flight.is_some() || self.refresh.reconcile_in_flight.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dashboard::filters::tests::mk_srv;

    #[test]
    fn overview_stats_are_honest_about_unknown_players_and_transitional_states() {
        let servers = vec![
            mk_srv(1, "A", ServerStatus::Running, false, ""),
            mk_srv(2, "B", ServerStatus::Online, true, ""),
            mk_srv(3, "C", ServerStatus::Starting, false, ""),
            mk_srv(4, "D", ServerStatus::Stopped, false, ""),
        ];
        let mut metrics = HashMap::new();
        // Only server 1 reports players; server 2 does not.
        metrics.insert(
            1,
            ServerMetrics {
                players_online: Some(12),
                players_capacity: Some(32),
                ..ServerMetrics::default()
            },
        );
        let stats = compute_overview_stats(&servers, &metrics, &BTreeMap::new(), 1, 0);
        assert_eq!(stats.total_servers, 4);
        assert_eq!(stats.local_servers, 3);
        assert_eq!(stats.remote_servers, 1);
        assert_eq!(stats.running_servers, 2);
        assert_eq!(stats.transitional_servers, 1);
        assert_eq!(stats.stopped_servers, 1);
        assert_eq!(stats.known_players, Some(12));
        assert_eq!(stats.reporting_online_servers, 1);
        assert_eq!(stats.active_operations, 1);

        // When no online server reports players, known_players stays None (never fake 0).
        let empty_stats = compute_overview_stats(&servers, &HashMap::new(), &BTreeMap::new(), 0, 0);
        assert_eq!(empty_stats.known_players, None);
    }

    #[test]
    fn refresh_guard_prevents_overlap_and_rejects_stale_ids() {
        let mut g = RefreshGuard::default();
        let id1 = g.begin_host().expect("first request allowed");
        assert!(g.begin_host().is_none(), "overlapping host scan blocked");
        assert!(!g.accept_host(id1 + 99), "stale response rejected");
        assert!(g.accept_host(id1));
        assert!(g.begin_host().is_some());
    }
}
