//! Multi-track timeline supporting sequential and parallel animation tracks.

use std::time::{Duration, Instant};

use psm_theme::MotionPreference;

use crate::animation::easing::Easing;
use crate::animation::transition::Tween;

#[derive(Debug, Clone)]
pub struct TimelineTrack {
    pub name: &'static str,
    pub tween: Tween,
}

#[derive(Debug, Default, Clone)]
pub struct Timeline {
    tracks: Vec<TimelineTrack>,
}

impl Timeline {
    pub fn new() -> Self {
        Self { tracks: Vec::new() }
    }

    /// Adds a track running in parallel (with optional start delay).
    #[allow(clippy::too_many_arguments)]
    pub fn push_parallel(
        &mut self,
        name: &'static str,
        from: f32,
        to: f32,
        delay: Duration,
        duration: Duration,
        easing: Easing,
        now: Instant,
        pref: MotionPreference,
    ) {
        let mut tween = Tween::idle(from);
        tween.retarget_delayed(to, delay, duration, easing, now, pref);
        self.tracks.push(TimelineTrack { name, tween });
    }

    /// Adds a track starting immediately after the longest track currently scheduled.
    #[allow(clippy::too_many_arguments)]
    pub fn push_sequential(
        &mut self,
        name: &'static str,
        from: f32,
        to: f32,
        duration: Duration,
        easing: Easing,
        now: Instant,
        pref: MotionPreference,
    ) {
        let mut max_end = now;
        for t in &self.tracks {
            let mut copy = t.tween;
            let _ = copy.tick(now);
            if copy.is_active() {
                max_end = max_end.max(now + duration);
            }
        }
        let delay = max_end.saturating_duration_since(now);
        self.push_parallel(name, from, to, delay, duration, easing, now, pref);
    }

    pub fn tick(&mut self, now: Instant) -> bool {
        let mut any_active = false;
        for t in &mut self.tracks {
            t.tween.tick(now);
            any_active |= t.tween.is_active();
        }
        any_active
    }

    pub fn value(&self, name: &str) -> Option<f32> {
        self.tracks
            .iter()
            .find(|t| t.name == name)
            .map(|t| t.tween.value())
    }

    pub fn is_active(&self) -> bool {
        self.tracks.iter().any(|t| t.tween.is_active())
    }
}
