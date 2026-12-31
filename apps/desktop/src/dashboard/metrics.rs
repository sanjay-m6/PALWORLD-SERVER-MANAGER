//! Typed monitoring snapshots, freshness model, bounded time-series history, and formatters.

use std::collections::VecDeque;
use std::time::Instant;

use crate::dashboard::config::{MAX_HISTORY_SAMPLES, SLEEP_GAP_THRESHOLD, STALE_AFTER};

/// Honest freshness classification for any monitored data source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MetricFreshness {
    #[default]
    Loading,
    Fresh,
    Stale,
    #[allow(dead_code)]
    Unavailable,
    Failed,
    Unsupported,
}

impl MetricFreshness {
    pub const fn label(self) -> &'static str {
        match self {
            MetricFreshness::Loading => "Loading",
            MetricFreshness::Fresh => "Live",
            MetricFreshness::Stale => "Stale",
            MetricFreshness::Unavailable => "Unavailable",
            MetricFreshness::Failed => "Failed",
            MetricFreshness::Unsupported => "Unsupported",
        }
    }
}

/// Supported chart display windows backed by the single bounded 15-minute ring buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[allow(clippy::enum_variant_names)]
pub enum ChartTimeRange {
    #[default]
    OneMin,
    FiveMin,
    FifteenMin,
}

impl ChartTimeRange {
    pub const ALL: &'static [ChartTimeRange] = &[
        ChartTimeRange::OneMin,
        ChartTimeRange::FiveMin,
        ChartTimeRange::FifteenMin,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            ChartTimeRange::OneMin => "1m",
            ChartTimeRange::FiveMin => "5m",
            ChartTimeRange::FifteenMin => "15m",
        }
    }

    pub const fn max_samples(self) -> usize {
        match self {
            ChartTimeRange::OneMin => 30,
            ChartTimeRange::FiveMin => 150,
            ChartTimeRange::FifteenMin => MAX_HISTORY_SAMPLES,
        }
    }

    pub const fn storage_key(self) -> &'static str {
        match self {
            ChartTimeRange::OneMin => "1m",
            ChartTimeRange::FiveMin => "5m",
            ChartTimeRange::FifteenMin => "15m",
        }
    }

    pub fn from_storage_key(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "5m" => ChartTimeRange::FiveMin,
            "15m" => ChartTimeRange::FifteenMin,
            _ => ChartTimeRange::OneMin,
        }
    }
}

/// Single validated host metrics sample (memory stored in MiB matching `sysinfo` output).
#[derive(Debug, Clone)]
pub struct HostMetricsSnapshot {
    pub cpu_name: String,
    pub cpu_cores: u32,
    pub cpu_usage_pct: f32,
    pub total_memory_mib: u64,
    pub used_memory_mib: u64,
    pub available_memory_mib: u64,
    pub host_uptime_seconds: u64,
    pub sampled_at: Instant,
}

impl HostMetricsSnapshot {
    pub fn memory_used_pct(&self) -> Option<f32> {
        if self.total_memory_mib == 0 {
            return None;
        }
        let pct = (self.used_memory_mib as f64 / self.total_memory_mib as f64) * 100.0;
        pct.is_finite().then_some((pct as f32).clamp(0.0, 100.0))
    }
}

/// Verified per-server resource metrics (never fabricated for remote or unverified PIDs).
#[derive(Debug, Clone, Default)]
pub struct ServerMetrics {
    pub pid: Option<u32>,
    /// Normalized share of total host CPU capacity (`0..=100%`).
    pub cpu_usage_pct: Option<f32>,
    /// Resident set size in MiB.
    pub memory_mib: Option<u64>,
    pub uptime_seconds: Option<u64>,
    pub players_online: Option<u32>,
    pub players_capacity: Option<u32>,
    pub disk_available_bytes: Option<u64>,
    pub disk_total_bytes: Option<u64>,
    pub freshness: MetricFreshness,
    pub last_sampled: Option<Instant>,
}

/// Timestamped entry inside the bounded chart ring buffer.
/// `value: None` explicitly marks a sleep/resume or missed-sample gap.
#[derive(Debug, Clone, Copy)]
pub struct TimedSample {
    #[allow(dead_code)]
    pub at: Instant,
    pub value: Option<f32>,
}

/// Bounded in-memory series storing real samples only (never backfills fabricated history).
#[derive(Debug, Clone)]
pub struct MetricsHistory {
    cpu: VecDeque<TimedSample>,
    memory_pct: VecDeque<TimedSample>,
    last_sample_at: Option<Instant>,
}

impl Default for MetricsHistory {
    fn default() -> Self {
        Self::new()
    }
}

impl MetricsHistory {
    pub fn new() -> Self {
        Self {
            cpu: VecDeque::with_capacity(MAX_HISTORY_SAMPLES),
            memory_pct: VecDeque::with_capacity(MAX_HISTORY_SAMPLES),
            last_sample_at: None,
        }
    }

    /// Appends a validated host sample, inserting an explicit `None` gap after long sleep/resume pauses.
    pub fn push_host(&mut self, cpu_pct: f32, mem_pct: Option<f32>, at: Instant) {
        if let Some(prev) = self.last_sample_at {
            if at.saturating_duration_since(prev) > SLEEP_GAP_THRESHOLD {
                self.push_entry(true, None, at);
                self.push_entry(false, None, at);
            }
        }
        let valid_cpu =
            (cpu_pct.is_finite() && cpu_pct >= 0.0).then_some(cpu_pct.clamp(0.0, 100.0));
        let valid_mem = mem_pct
            .filter(|v| v.is_finite() && *v >= 0.0)
            .map(|v| v.clamp(0.0, 100.0));
        self.push_entry(true, valid_cpu, at);
        self.push_entry(false, valid_mem, at);
        self.last_sample_at = Some(at);
    }

    /// Records a missed/failed sample explicitly so charts never draw a fake continuous bridge.
    pub fn push_gap(&mut self, at: Instant) {
        self.push_entry(true, None, at);
        self.push_entry(false, None, at);
    }

    fn push_entry(&mut self, is_cpu: bool, value: Option<f32>, at: Instant) {
        let buf = if is_cpu {
            &mut self.cpu
        } else {
            &mut self.memory_pct
        };
        if buf.len() >= MAX_HISTORY_SAMPLES {
            buf.pop_front();
        }
        buf.push_back(TimedSample { at, value });
    }

    pub fn cpu_slice(&self, range: ChartTimeRange) -> Vec<Option<f32>> {
        slice_tail(&self.cpu, range.max_samples())
    }

    pub fn memory_slice(&self, range: ChartTimeRange) -> Vec<Option<f32>> {
        slice_tail(&self.memory_pct, range.max_samples())
    }

    pub fn cpu_summary(&self, range: ChartTimeRange) -> SeriesSummary {
        summarize(&self.cpu, range.max_samples())
    }

    pub fn memory_summary(&self, range: ChartTimeRange) -> SeriesSummary {
        summarize(&self.memory_pct, range.max_samples())
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn len(&self) -> usize {
        self.cpu.len()
    }

    #[cfg(test)]
    pub fn last_sample_at(&self) -> Option<Instant> {
        self.last_sample_at
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SeriesSummary {
    #[allow(dead_code)]
    pub count: usize,
    #[allow(dead_code)]
    pub latest: Option<f32>,
    pub peak: Option<f32>,
    pub average: Option<f32>,
}

fn slice_tail(buf: &VecDeque<TimedSample>, max_n: usize) -> Vec<Option<f32>> {
    let skip = buf.len().saturating_sub(max_n);
    buf.iter().skip(skip).map(|s| s.value).collect()
}

fn summarize(buf: &VecDeque<TimedSample>, max_n: usize) -> SeriesSummary {
    let skip = buf.len().saturating_sub(max_n);
    let mut count = 0usize;
    let mut sum = 0.0_f64;
    let mut peak = f32::NEG_INFINITY;
    let mut latest = None;
    for s in buf.iter().skip(skip) {
        if let Some(v) = s.value.filter(|v| v.is_finite()) {
            count += 1;
            sum += v as f64;
            peak = peak.max(v);
            latest = Some(v);
        }
    }
    SeriesSummary {
        count,
        latest,
        peak: (count > 0).then_some(peak),
        average: (count > 0).then_some((sum / count as f64) as f32),
    }
}

/// Evaluates whether a sample timestamp has exceeded the freshness window.
pub fn freshness_for(last_sampled: Option<Instant>, failed: bool, now: Instant) -> MetricFreshness {
    if failed {
        return if last_sampled.is_some() {
            MetricFreshness::Stale
        } else {
            MetricFreshness::Failed
        };
    }
    match last_sampled {
        None => MetricFreshness::Loading,
        Some(t) if now.saturating_duration_since(t) > STALE_AFTER => MetricFreshness::Stale,
        Some(_) => MetricFreshness::Fresh,
    }
}

/// Formats MiB consistently as MiB or GiB (never conflates MB with MiB).
pub fn format_mib(mib: u64) -> String {
    if mib >= 1024 {
        format!("{:.1} GiB", mib as f64 / 1024.0)
    } else {
        format!("{mib} MiB")
    }
}

/// Formats bytes safely using IEC units (`GiB` / `MiB` / `TiB`).
pub fn format_bytes_iec(bytes: u64) -> String {
    const MIB: f64 = 1024.0 * 1024.0;
    const GIB: f64 = MIB * 1024.0;
    const TIB: f64 = GIB * 1024.0;
    let b = bytes as f64;
    if b >= TIB {
        format!("{:.2} TiB", b / TIB)
    } else if b >= GIB {
        format!("{:.1} GiB", b / GIB)
    } else {
        format!("{:.0} MiB", b / MIB)
    }
}

/// Formats uptime seconds compactly (`2d 4h`, `3h 12m`, `4m 08s`).
pub fn format_uptime(seconds: u64) -> String {
    let days = seconds / 86_400;
    let hours = (seconds % 86_400) / 3_600;
    let mins = (seconds % 3_600) / 60;
    let secs = seconds % 60;
    if days > 0 {
        format!("{days}d {hours}h")
    } else if hours > 0 {
        format!("{hours}h {mins:02}m")
    } else {
        format!("{mins}m {secs:02}s")
    }
}

/// Returns a display-safe game connection address and whether it is copyable.
///
/// Wildcard bind addresses (`0.0.0.0`, `::`) are never labeled as usable public endpoints.
pub fn format_connection_address(host: &str, game_port: u16, is_remote: bool) -> (String, bool) {
    let trimmed = host.trim();
    if trimmed.is_empty() || trimmed == "0.0.0.0" || trimmed == "::" || trimmed == "[::]" {
        if is_remote {
            return ("Address not set".to_string(), false);
        }
        return (format!("Local bind :{game_port}"), false);
    }
    (format!("{trimmed}:{game_port}"), true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn history_bounds_samples_rejects_invalid_and_inserts_sleep_gaps() {
        let t0 = Instant::now();
        let mut h = MetricsHistory::new();
        assert_eq!(h.len(), 0);
        assert!(h.cpu_summary(ChartTimeRange::OneMin).latest.is_none());

        h.push_host(f32::NAN, Some(f32::INFINITY), t0);
        assert!(h.cpu_summary(ChartTimeRange::OneMin).latest.is_none());
        assert!(h.memory_summary(ChartTimeRange::OneMin).latest.is_none());

        h.push_host(42.5, Some(60.0), t0 + Duration::from_secs(2));
        // Simulate sleep/resume gap > 10s.
        h.push_host(55.0, Some(65.0), t0 + Duration::from_secs(40));
        let slice = h.cpu_slice(ChartTimeRange::OneMin);
        assert!(slice.contains(&None), "sleep gap must be recorded as None");

        for i in 0..(MAX_HISTORY_SAMPLES + 100) {
            h.push_host(
                25.0,
                Some(50.0),
                t0 + Duration::from_secs(50 + i as u64 * 2),
            );
        }
        assert_eq!(h.len(), MAX_HISTORY_SAMPLES);
        assert!(h.last_sample_at().is_some());
    }

    #[test]
    fn zero_total_memory_and_freshness_behave_honestly() {
        let snap = HostMetricsSnapshot {
            cpu_name: "CPU".into(),
            cpu_cores: 8,
            cpu_usage_pct: 12.0,
            total_memory_mib: 0,
            used_memory_mib: 0,
            available_memory_mib: 0,
            host_uptime_seconds: 120,
            sampled_at: Instant::now(),
        };
        assert_eq!(snap.memory_used_pct(), None);

        let t0 = Instant::now();
        assert_eq!(freshness_for(None, false, t0), MetricFreshness::Loading);
        assert_eq!(freshness_for(None, true, t0), MetricFreshness::Failed);
        assert_eq!(
            freshness_for(Some(t0), false, t0 + Duration::from_secs(3)),
            MetricFreshness::Fresh
        );
        assert_eq!(
            freshness_for(Some(t0), false, t0 + Duration::from_secs(12)),
            MetricFreshness::Stale
        );
        assert_eq!(
            freshness_for(Some(t0), true, t0 + Duration::from_secs(1)),
            MetricFreshness::Stale
        );
    }

    #[test]
    fn connection_address_guards_wildcard_bind_and_formats_units() {
        assert!(!format_connection_address("0.0.0.0", 8211, false).1);
        assert!(!format_connection_address("::", 8211, true).1);
        assert_eq!(
            format_connection_address("192.168.1.10", 8211, false),
            ("192.168.1.10:8211".to_string(), true)
        );
        assert_eq!(format_mib(512), "512 MiB");
        assert_eq!(format_mib(2048), "2.0 GiB");
        assert_eq!(format_uptime(3665), "1h 01m");
        assert_eq!(format_uptime(90_000), "1d 1h");
    }
}
