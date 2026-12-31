//! Evidence-based server and host health evaluation with threshold duration,
//! recovery hysteresis, deduplication, and stale-metric suppression.

use std::time::{Duration, Instant};

use psm_core::models::{Server, ServerStatus};

use crate::dashboard::config::{
    HEALTH_DISK_RECOVERY_BYTES, HEALTH_HIGH_CPU_PCT, HEALTH_HIGH_RAM_PCT, HEALTH_LOW_DISK_BYTES,
    HEALTH_RECOVERY_CPU_PCT, HEALTH_RECOVERY_RAM_PCT, HEALTH_SUSTAINED_SECS,
};
use crate::dashboard::metrics::{
    format_bytes_iec, HostMetricsSnapshot, MetricFreshness, ServerMetrics,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HealthState {
    #[default]
    Unknown,
    Healthy,
    Attention,
    Critical,
}

impl HealthState {
    #[allow(dead_code)]
    pub const fn label(self) -> &'static str {
        match self {
            HealthState::Healthy => "Healthy",
            HealthState::Attention => "Attention",
            HealthState::Critical => "Critical",
            HealthState::Unknown => "Unknown",
        }
    }
}

#[derive(Debug, Clone)]
pub struct HealthWarning {
    #[allow(dead_code)]
    pub key: String,
    pub state: HealthState,
    pub title: String,
    pub reason: String,
    #[allow(dead_code)]
    pub server_id: Option<i64>,
}

/// Evaluates an individual server's health strictly from verified state and metrics.
/// Never diagnoses a server as crashed from a single failed/stale metric read.
pub fn evaluate_server_health(
    server: &Server,
    metrics: Option<&ServerMetrics>,
) -> (HealthState, Option<String>) {
    if server.status == ServerStatus::Crashed {
        return (
            HealthState::Critical,
            Some("Server exited unexpectedly.".to_string()),
        );
    }

    if let Some(m) = metrics {
        if let (Some(free), Some(_total)) = (m.disk_available_bytes, m.disk_total_bytes) {
            if free < HEALTH_LOW_DISK_BYTES {
                return (
                    HealthState::Attention,
                    Some(format!(
                        "Low installation storage ({} free).",
                        format_bytes_iec(free)
                    )),
                );
            }
        }
        if m.freshness == MetricFreshness::Stale {
            return (
                HealthState::Attention,
                Some("Server status or metrics have not refreshed recently.".to_string()),
            );
        }
    }

    match server.status {
        ServerStatus::Running | ServerStatus::Online | ServerStatus::Stopped => {
            if server.is_remote
                && metrics.is_some_and(|m| m.freshness == MetricFreshness::Unsupported)
            {
                (HealthState::Unknown, None)
            } else {
                (HealthState::Healthy, None)
            }
        }
        ServerStatus::Starting
        | ServerStatus::Stopping
        | ServerStatus::Restarting
        | ServerStatus::Updating => (HealthState::Healthy, None),
        ServerStatus::Crashed => (HealthState::Critical, None),
    }
}

/// Stateful alert tracker enforcing sustained-duration thresholds and recovery hysteresis.
#[derive(Debug, Default)]
pub struct HealthTracker {
    high_cpu_since: Option<Instant>,
    cpu_alert_active: bool,
    high_ram_since: Option<Instant>,
    ram_alert_active: bool,
    low_disk_active: bool,
    pub active_warnings: Vec<HealthWarning>,
}

impl HealthTracker {
    /// Evaluates a fresh host snapshot. Skips threshold checks completely if `freshness != Fresh`.
    /// Returns newly triggered or recovered alert messages for `EventBus` publishing.
    pub fn evaluate_host(
        &mut self,
        snap: &HostMetricsSnapshot,
        freshness: MetricFreshness,
        min_disk_free: Option<(i64, u64)>,
        now: Instant,
    ) -> Vec<HealthWarning> {
        let mut emitted = Vec::new();
        if freshness != MetricFreshness::Fresh {
            return emitted;
        }

        let sustained = Duration::from_secs(HEALTH_SUSTAINED_SECS);

        // Host CPU hysteresis.
        if snap.cpu_usage_pct >= HEALTH_HIGH_CPU_PCT {
            let since = *self.high_cpu_since.get_or_insert(now);
            if !self.cpu_alert_active && now.saturating_duration_since(since) >= sustained {
                self.cpu_alert_active = true;
                let secs = now.saturating_duration_since(since).as_secs();
                emitted.push(HealthWarning {
                    key: "host-high-cpu".into(),
                    state: HealthState::Attention,
                    title: "High host CPU usage".into(),
                    reason: format!(
                        "Host CPU stayed at {:.0}% for {secs} seconds.",
                        snap.cpu_usage_pct
                    ),
                    server_id: None,
                });
            }
        } else if snap.cpu_usage_pct < HEALTH_RECOVERY_CPU_PCT {
            self.high_cpu_since = None;
            if self.cpu_alert_active {
                self.cpu_alert_active = false;
                emitted.push(HealthWarning {
                    key: "host-high-cpu-recovered".into(),
                    state: HealthState::Healthy,
                    title: "Host CPU normalized".into(),
                    reason: format!("Host CPU returned to {:.0}%.", snap.cpu_usage_pct),
                    server_id: None,
                });
            }
        }

        // Host RAM hysteresis.
        if let Some(mem_pct) = snap.memory_used_pct() {
            if mem_pct >= HEALTH_HIGH_RAM_PCT {
                let since = *self.high_ram_since.get_or_insert(now);
                if !self.ram_alert_active && now.saturating_duration_since(since) >= sustained {
                    self.ram_alert_active = true;
                    let secs = now.saturating_duration_since(since).as_secs();
                    emitted.push(HealthWarning {
                        key: "host-high-ram".into(),
                        state: HealthState::Attention,
                        title: "High host memory usage".into(),
                        reason: format!("Host memory stayed at {mem_pct:.0}% for {secs} seconds."),
                        server_id: None,
                    });
                }
            } else if mem_pct < HEALTH_RECOVERY_RAM_PCT {
                self.high_ram_since = None;
                if self.ram_alert_active {
                    self.ram_alert_active = false;
                    emitted.push(HealthWarning {
                        key: "host-high-ram-recovered".into(),
                        state: HealthState::Healthy,
                        title: "Host memory normalized".into(),
                        reason: format!("Host memory returned to {mem_pct:.0}%."),
                        server_id: None,
                    });
                }
            }
        }

        // Low disk hysteresis.
        if let Some((server_id, free_bytes)) = min_disk_free {
            if free_bytes < HEALTH_LOW_DISK_BYTES && !self.low_disk_active {
                self.low_disk_active = true;
                emitted.push(HealthWarning {
                    key: format!("disk-low-{server_id}"),
                    state: HealthState::Attention,
                    title: "Low installation storage".into(),
                    reason: format!(
                        "Only {} free on server volume.",
                        format_bytes_iec(free_bytes)
                    ),
                    server_id: Some(server_id),
                });
            } else if free_bytes >= HEALTH_DISK_RECOVERY_BYTES {
                self.low_disk_active = false;
            }
        }

        // Rebuild concise active warning snapshot (no unbounded accumulation).
        self.active_warnings.clear();
        if self.cpu_alert_active {
            self.active_warnings.push(HealthWarning {
                key: "host-high-cpu".into(),
                state: HealthState::Attention,
                title: "High host CPU usage".into(),
                reason: format!("Sustained CPU load ({:.0}%).", snap.cpu_usage_pct),
                server_id: None,
            });
        }
        if self.ram_alert_active {
            let pct = snap.memory_used_pct().unwrap_or(0.0);
            self.active_warnings.push(HealthWarning {
                key: "host-high-ram".into(),
                state: HealthState::Attention,
                title: "High host memory usage".into(),
                reason: format!("Sustained memory usage ({pct:.0}%)."),
                server_id: None,
            });
        }
        if self.low_disk_active {
            if let Some((sid, free)) = min_disk_free {
                self.active_warnings.push(HealthWarning {
                    key: format!("disk-low-{sid}"),
                    state: HealthState::Attention,
                    title: "Low installation storage".into(),
                    reason: format!("Only {} free on volume.", format_bytes_iec(free)),
                    server_id: Some(sid),
                });
            }
        }

        emitted
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_host(cpu: f32, used_mib: u64, total_mib: u64, at: Instant) -> HostMetricsSnapshot {
        HostMetricsSnapshot {
            cpu_name: "CPU".into(),
            cpu_cores: 8,
            cpu_usage_pct: cpu,
            total_memory_mib: total_mib,
            used_memory_mib: used_mib,
            available_memory_mib: total_mib.saturating_sub(used_mib),
            host_uptime_seconds: 1000,
            sampled_at: at,
        }
    }

    #[test]
    fn enforces_sustained_duration_dedup_hysteresis_and_stale_suppression() {
        let t0 = Instant::now();
        let mut tracker = HealthTracker::default();

        // Stale sample must never emit an alert.
        let s_stale = mk_host(98.0, 15_500, 16_000, t0);
        assert!(tracker
            .evaluate_host(&s_stale, MetricFreshness::Stale, None, t0)
            .is_empty());

        // Short spike (<30s) must not alert.
        let s_hi = mk_host(95.0, 8_000, 16_000, t0);
        assert!(tracker
            .evaluate_host(&s_hi, MetricFreshness::Fresh, None, t0)
            .is_empty());
        assert!(tracker
            .evaluate_host(
                &s_hi,
                MetricFreshness::Fresh,
                None,
                t0 + Duration::from_secs(20)
            )
            .is_empty());

        // Crosses 30s -> single deduplicated alert.
        let fired = tracker.evaluate_host(
            &s_hi,
            MetricFreshness::Fresh,
            None,
            t0 + Duration::from_secs(31),
        );
        assert_eq!(fired.len(), 1);
        assert_eq!(fired[0].state, HealthState::Attention);
        assert!(tracker
            .evaluate_host(
                &s_hi,
                MetricFreshness::Fresh,
                None,
                t0 + Duration::from_secs(35)
            )
            .is_empty());

        // Hysteresis: 85% stays in alert state; 70% recovers.
        let s_mid = mk_host(85.0, 8_000, 16_000, t0);
        assert!(tracker
            .evaluate_host(
                &s_mid,
                MetricFreshness::Fresh,
                None,
                t0 + Duration::from_secs(40)
            )
            .is_empty());
        assert_eq!(tracker.active_warnings.len(), 1);

        let s_ok = mk_host(70.0, 8_000, 16_000, t0);
        let rec = tracker.evaluate_host(
            &s_ok,
            MetricFreshness::Fresh,
            None,
            t0 + Duration::from_secs(45),
        );
        assert_eq!(rec.len(), 1);
        assert_eq!(rec[0].state, HealthState::Healthy);
        assert!(tracker.active_warnings.is_empty());
    }
}
