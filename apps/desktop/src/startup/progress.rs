//! Typed startup progress model separating honest stage completion from visual interpolation.
//!
//! Never fabricates percentages or emits 100% before required initialization completes.

use std::time::Instant;

use crate::startup::recovery::StartupFailure;
use crate::startup::stage::StartupStage;

/// Monotonic progress snapshot emitted by the startup coordinator.
#[derive(Debug, Clone)]
pub struct StartupProgress {
    pub attempt_id: u64,
    pub stage: StartupStage,
    #[allow(dead_code)]
    pub operation: &'static str,
    /// Real completed units (e.g. completed pipeline stages), if determinate.
    pub completed_units: Option<u32>,
    /// Real total units corresponding to `completed_units`, if determinate.
    pub total_units: Option<u32>,
    /// User-facing status copy (localized via `startup::copy`).
    pub status_message: String,
    #[allow(dead_code)]
    pub stage_started_at: Instant,
    #[allow(dead_code)]
    pub recoverable_error: Option<StartupFailure>,
}

impl StartupProgress {
    /// Creates an indeterminate progress snapshot for work with unknown duration.
    pub fn indeterminate(
        attempt_id: u64,
        stage: StartupStage,
        operation: &'static str,
        status_message: impl Into<String>,
        now: Instant,
    ) -> Self {
        Self {
            attempt_id,
            stage,
            operation,
            completed_units: None,
            total_units: None,
            status_message: status_message.into(),
            stage_started_at: now,
            recoverable_error: None,
        }
    }

    /// Creates a stage-completion snapshot representing completed real pipeline stages.
    /// Internally tracked as completed/total units — never an estimated remaining-time claim.
    pub fn stage_completed(
        attempt_id: u64,
        stage: StartupStage,
        operation: &'static str,
        completed_stages: u32,
        total_stages: u32,
        status_message: impl Into<String>,
        now: Instant,
    ) -> Self {
        let safe_total = total_stages.max(1);
        // Never allow incomplete stages to claim 100% completion.
        let capped_completed = if stage == StartupStage::Ready {
            safe_total
        } else {
            completed_stages.min(safe_total.saturating_sub(1))
        };
        Self {
            attempt_id,
            stage,
            operation,
            completed_units: Some(capped_completed),
            total_units: Some(safe_total),
            status_message: status_message.into(),
            stage_started_at: now,
            recoverable_error: None,
        }
    }

    /// Returns a validated fraction in `0.0..=1.0`, or `None` when indeterminate.
    pub fn fraction(&self) -> Option<f32> {
        let (done, total) = (self.completed_units?, self.total_units?);
        if total == 0 {
            return None;
        }
        let raw = done as f32 / total as f32;
        if !raw.is_finite() {
            return None;
        }
        let clamped = raw.clamp(0.0, 1.0);
        if self.stage != StartupStage::Ready && clamped >= 1.0 {
            Some(0.99)
        } else {
            Some(clamped)
        }
    }

    /// Returns `true` when this progress snapshot carries determinate measurements.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn is_determinate(&self) -> bool {
        self.fraction().is_some()
    }
}

/// Guards visual progress against backwards jumps within the same attempt.
#[derive(Debug, Clone)]
pub struct ProgressTracker {
    attempt_id: u64,
    high_water_fraction: Option<f32>,
    current: StartupProgress,
}

impl ProgressTracker {
    pub fn new(attempt_id: u64, initial_status: impl Into<String>, now: Instant) -> Self {
        Self {
            attempt_id,
            high_water_fraction: None,
            current: StartupProgress::indeterminate(
                attempt_id,
                StartupStage::Preparing,
                "prepare",
                initial_status,
                now,
            ),
        }
    }

    /// Resets progress explicitly when starting a fresh retry attempt.
    pub fn reset_for_attempt(
        &mut self,
        new_attempt_id: u64,
        initial_status: impl Into<String>,
        now: Instant,
    ) {
        self.attempt_id = new_attempt_id;
        self.high_water_fraction = None;
        self.current = StartupProgress::indeterminate(
            new_attempt_id,
            StartupStage::Preparing,
            "prepare",
            initial_status,
            now,
        );
    }

    /// Applies an update if it belongs to the active attempt and never moves backwards.
    /// Returns `true` when accepted.
    pub fn apply(&mut self, mut next: StartupProgress) -> bool {
        if next.attempt_id != self.attempt_id {
            return false;
        }
        if !self.current.stage.can_advance_to(next.stage) {
            return false;
        }

        if let Some(frac) = next.fraction() {
            let floor = self.high_water_fraction.unwrap_or(0.0);
            if frac < floor {
                // Keep monotonic high-water mark inside the same attempt.
                if let Some(total) = next.total_units {
                    let preserved = (floor * total as f32).ceil() as u32;
                    next.completed_units = Some(preserved.min(total));
                }
            } else {
                self.high_water_fraction = Some(frac);
            }
        } else if next.stage == StartupStage::Ready {
            self.high_water_fraction = Some(1.0);
        }

        self.current = next;
        true
    }

    #[allow(dead_code)]
    pub fn current(&self) -> &StartupProgress {
        &self.current
    }

    /// Returns the monotonic target fraction (`None` means indeterminate bar mode).
    pub fn target_fraction(&self) -> Option<f32> {
        if self.current.stage == StartupStage::Ready {
            Some(1.0)
        } else {
            self.high_water_fraction
        }
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn attempt_id(&self) -> u64 {
        self.attempt_id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indeterminate_has_no_fraction() {
        let now = Instant::now();
        let p = StartupProgress::indeterminate(
            1,
            StartupStage::OpeningDatabase,
            "open_db",
            "Opening local database...",
            now,
        );
        assert!(!p.is_determinate());
        assert_eq!(p.fraction(), None);
    }

    #[test]
    fn incomplete_stage_never_reports_100_percent() {
        let now = Instant::now();
        let p = StartupProgress::stage_completed(
            1,
            StartupStage::InitializingServices,
            "services",
            100,
            10,
            "Initializing...",
            now,
        );
        assert!(p.fraction().unwrap() < 1.0);

        let ready =
            StartupProgress::stage_completed(1, StartupStage::Ready, "ready", 10, 10, "Ready", now);
        assert_eq!(ready.fraction(), Some(1.0));
    }

    #[test]
    fn rejects_stale_attempt_and_prevents_backward_fraction() {
        let now = Instant::now();
        let mut tracker = ProgressTracker::new(2, "Starting...", now);
        assert!(tracker.apply(StartupProgress::stage_completed(
            2,
            StartupStage::OpeningDatabase,
            "open_db",
            4,
            10,
            "Opening...",
            now,
        )));
        assert_eq!(tracker.target_fraction(), Some(0.4));

        // Stale attempt ignored.
        assert!(!tracker.apply(StartupProgress::stage_completed(
            1,
            StartupStage::Ready,
            "ready",
            10,
            10,
            "Ready",
            now,
        )));
        assert_eq!(tracker.target_fraction(), Some(0.4));

        // Same stage with lower units clamps to high-water mark.
        assert!(tracker.apply(StartupProgress::stage_completed(
            2,
            StartupStage::OpeningDatabase,
            "open_db",
            2,
            10,
            "Opening...",
            now,
        )));
        assert_eq!(tracker.target_fraction(), Some(0.4));

        // Explicit retry resets progress cleanly.
        tracker.reset_for_attempt(3, "Retrying...", now);
        assert_eq!(tracker.attempt_id(), 3);
        assert_eq!(tracker.target_fraction(), None);
    }

    #[test]
    fn zero_total_units_produces_no_invalid_percentage() {
        let now = Instant::now();
        let mut p =
            StartupProgress::indeterminate(1, StartupStage::ResolvingPaths, "paths", "x", now);
        p.completed_units = Some(5);
        p.total_units = Some(0);
        assert_eq!(p.fraction(), None);
    }
}
