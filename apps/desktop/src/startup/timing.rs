//! Monotonic startup stage timing, slow-startup detection, and diagnostic snapshots.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use crate::startup::stage::StartupStage;

/// Threshold before surfacing subtle "taking longer than usual" hint without failing valid work.
pub const SLOW_STAGE_HINT_AFTER: Duration = Duration::from_secs(4);

/// Recorded timing metrics for an individual startup stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StageTimingRecord {
    pub duration_ms: u128,
}

/// Captures monotonic timestamps across the full startup lifecycle.
#[derive(Debug, Clone)]
pub struct StartupTimings {
    #[allow(dead_code)]
    process_start: Instant,
    stage_started_at: Option<(StartupStage, Instant)>,
    pub single_instance_ms: Option<u128>,
    pub first_frame_ms: Option<u128>,
    #[allow(dead_code)]
    pub splash_artwork_ms: Option<u128>,
    pub backend_total_ms: Option<u128>,
    pub main_handoff_ms: Option<u128>,
    pub stages: BTreeMap<StartupStage, StageTimingRecord>,
}

impl StartupTimings {
    pub fn new(process_start: Instant) -> Self {
        Self {
            process_start,
            stage_started_at: Some((StartupStage::Preparing, process_start)),
            single_instance_ms: None,
            first_frame_ms: None,
            splash_artwork_ms: None,
            backend_total_ms: None,
            main_handoff_ms: None,
            stages: BTreeMap::new(),
        }
    }

    #[allow(dead_code)]
    pub fn process_start(&self) -> Instant {
        self.process_start
    }

    pub fn elapsed_since_start_ms(&self, now: Instant) -> u128 {
        now.saturating_duration_since(self.process_start)
            .as_millis()
    }

    pub fn record_single_instance(&mut self, duration: Duration) {
        self.single_instance_ms = Some(duration.as_millis());
    }

    pub fn mark_first_frame(&mut self, now: Instant) {
        if self.first_frame_ms.is_none() {
            let ms = self.elapsed_since_start_ms(now);
            self.first_frame_ms = Some(ms);
            tracing::info!(first_frame_ms = ms, "Startup splash first frame rendered");
        }
    }

    pub fn mark_main_handoff(&mut self, now: Instant) {
        if self.main_handoff_ms.is_none() {
            let ms = self.elapsed_since_start_ms(now);
            self.main_handoff_ms = Some(ms);
            let summary = self.summary_line();
            tracing::info!(
                main_handoff_ms = ms,
                single_instance_ms = ?self.single_instance_ms,
                stages = %summary,
                "Main window handoff complete"
            );
        }
    }

    /// Transitions timing tracking into `stage`, recording the previous stage duration once.
    pub fn enter_stage(&mut self, stage: StartupStage, now: Instant) {
        if let Some((prev, started)) = self.stage_started_at.take() {
            if prev != stage {
                let dur = now.saturating_duration_since(started).as_millis();
                self.stages
                    .insert(prev, StageTimingRecord { duration_ms: dur });
                tracing::info!(
                    stage = prev.as_str(),
                    duration_ms = dur,
                    "Startup stage completed"
                );
            } else {
                self.stage_started_at = Some((prev, started));
                return;
            }
        }
        if stage == StartupStage::Ready {
            let total = self.elapsed_since_start_ms(now);
            self.backend_total_ms = Some(total);
            self.stages
                .insert(stage, StageTimingRecord { duration_ms: 0 });
            tracing::info!(total_startup_ms = total, "Startup pipeline ready");
        } else {
            self.stage_started_at = Some((stage, now));
        }
    }

    /// Elapsed duration in the currently active stage.
    pub fn current_stage_elapsed(&self, now: Instant) -> Duration {
        self.stage_started_at
            .map(|(_, started)| now.saturating_duration_since(started))
            .unwrap_or(Duration::ZERO)
    }

    /// Returns `true` when the active stage has exceeded `SLOW_STAGE_HINT_AFTER`.
    pub fn is_stage_slow(&self, now: Instant) -> bool {
        self.current_stage_elapsed(now) >= SLOW_STAGE_HINT_AFTER
    }

    /// Returns a concise diagnostic line for the current stage durations.
    pub fn summary_line(&self) -> String {
        let parts: Vec<String> = self
            .stages
            .iter()
            .filter(|(st, _)| **st != StartupStage::Ready)
            .map(|(st, rec)| format!("{}={}ms", st.as_str(), rec.duration_ms))
            .collect();
        parts.join(" · ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_stage_durations_and_detects_slow_stages() {
        let t0 = Instant::now();
        let mut timings = StartupTimings::new(t0);
        timings.record_single_instance(Duration::from_millis(3));
        timings.enter_stage(
            StartupStage::OpeningDatabase,
            t0 + Duration::from_millis(20),
        );
        assert_eq!(
            timings
                .stages
                .get(&StartupStage::Preparing)
                .map(|r| r.duration_ms),
            Some(20)
        );
        assert!(!timings.is_stage_slow(t0 + Duration::from_millis(500)));
        assert!(timings.is_stage_slow(t0 + Duration::from_secs(5)));
        timings.enter_stage(StartupStage::Ready, t0 + Duration::from_millis(120));
        assert_eq!(timings.backend_total_ms, Some(120));
        assert!(timings.summary_line().contains("opening_database=100ms"));
    }
}
