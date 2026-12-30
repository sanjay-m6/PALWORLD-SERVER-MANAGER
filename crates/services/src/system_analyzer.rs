use psm_core::models::{ProcessStats, SystemInfo};
/// System Analyzer — Hardware monitoring and performance stats
use sysinfo::System;

pub struct SystemAnalyzer;

impl SystemAnalyzer {
    pub fn get_system_info() -> SystemInfo {
        let mut sys = System::new_all();
        sys.refresh_all();
        Self::snapshot_from(&sys)
    }

    pub fn get_system_info_from(sys: &mut System) -> SystemInfo {
        sys.refresh_cpu_usage();
        sys.refresh_memory();
        Self::snapshot_from(sys)
    }

    fn snapshot_from(sys: &System) -> SystemInfo {
        SystemInfo {
            cpu_name: sys
                .cpus()
                .first()
                .map(|c| c.brand().to_string())
                .unwrap_or_default(),
            cpu_cores: sys.cpus().len() as u32,
            cpu_usage: sys.global_cpu_usage(),
            total_memory_mb: sys.total_memory() / 1024 / 1024,
            used_memory_mb: sys.used_memory() / 1024 / 1024,
            available_memory_mb: sys.available_memory() / 1024 / 1024,
            os_name: System::name().unwrap_or_else(|| "Unknown".to_string()),
            os_version: System::os_version().unwrap_or_else(|| "Unknown".to_string()),
        }
    }

    pub fn get_process_stats(sys: &mut System, pid: u32) -> Option<ProcessStats> {
        sys.refresh_processes(
            sysinfo::ProcessesToUpdate::Some(&[sysinfo::Pid::from_u32(pid)]),
            true,
        );

        let process = sys.process(sysinfo::Pid::from_u32(pid))?;
        let core_count = sys.cpus().len().max(1) as f32;

        Some(ProcessStats {
            pid,
            // sysinfo's Process::cpu_usage() is normalized per-core, i.e. a process
            // fully saturating 4 cores reports ~400% -- correct for something like
            // Linux `top`, but not what a "CPU load" percentage gauge should show
            // (Palworld is heavily multithreaded, so this was routinely reading
            // 200-600%+ on multi-core machines). Normalize to a share of total system
            // capacity instead, so this stays within 0-100% like every other
            // percentage in this app.
            cpu_usage: normalize_cpu_usage(process.cpu_usage(), core_count),
            memory_mb: process.memory() / 1024 / 1024,
            uptime_seconds: process.run_time(),
            thread_count: 0, // sysinfo doesn't expose thread count directly
        })
    }
}

/// Converts sysinfo's per-core-normalized process CPU usage (0..=100*core_count) into
/// a share of total system capacity (0..=100), the unit every other CPU percentage in
/// this app already uses (e.g. `SystemInfo::cpu_usage`, the dashboard/server-detail
/// charts). Extracted as a pure function so the conversion itself is directly
/// testable without needing a real, populated `sysinfo::System`.
fn normalize_cpu_usage(raw_per_core_usage: f32, core_count: f32) -> f32 {
    raw_per_core_usage / core_count.max(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_cpu_usage_divides_by_core_count() {
        // The exact bug this guards against: a process fully saturating 4 of 4 cores
        // reported as sysinfo's raw 400% must read back as 100% of total capacity,
        // not stay at an "impossible" 400%.
        assert_eq!(normalize_cpu_usage(400.0, 4.0), 100.0);
    }

    #[test]
    fn test_normalize_cpu_usage_partial_multicore_load() {
        // ~2.5 cores' worth of work out of 8 available.
        assert_eq!(normalize_cpu_usage(250.0, 8.0), 31.25);
    }

    #[test]
    fn test_normalize_cpu_usage_single_core_machine_unchanged() {
        assert_eq!(normalize_cpu_usage(87.5, 1.0), 87.5);
    }

    #[test]
    fn test_normalize_cpu_usage_never_divides_by_zero() {
        // core_count should never legitimately be 0, but this must degrade safely
        // (treat as 1 core) rather than produce NaN/infinity if it somehow is.
        let result = normalize_cpu_usage(50.0, 0.0);
        assert!(result.is_finite());
        assert_eq!(result, 50.0);
    }
}
