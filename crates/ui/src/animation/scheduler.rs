//! Bounded, frame-demand-driven animation scheduler (zero idle redraw loop).

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use iced::Subscription;
use psm_theme::MotionPreference;

use crate::animation::easing::Easing;
use crate::animation::transition::Tween;

/// Hard upper bound preventing unbounded animation registry growth.
pub const MAX_ACTIVE_ANIMATIONS: usize = 256;

/// Stable string/numeric animation identifier scoped by widget.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AnimationId(pub String);

impl AnimationId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }
}

/// Shared monotonic animation registry coordinating all active UI transitions.
#[derive(Debug, Default)]
pub struct AnimationRegistry {
    tweens: BTreeMap<AnimationId, Tween>,
    values: BTreeMap<AnimationId, f32>,
    paused: bool,
}

impl AnimationRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Starts or smoothly interrupts a named transition.
    #[allow(clippy::too_many_arguments)]
    pub fn animate(
        &mut self,
        id: impl Into<String>,
        initial: f32,
        target: f32,
        duration: Duration,
        easing: Easing,
        now: Instant,
        pref: MotionPreference,
    ) {
        let key = AnimationId::new(id);
        let current = self.values.get(&key).copied().unwrap_or(initial);
        let mut tween = self
            .tweens
            .remove(&key)
            .unwrap_or_else(|| Tween::idle(current));
        tween.retarget(target, duration, easing, now, pref);
        self.values.insert(key.clone(), tween.value());
        if tween.is_active() {
            if self.tweens.len() >= MAX_ACTIVE_ANIMATIONS {
                // Evict oldest active key to preserve strict memory bound.
                if let Some(first) = self.tweens.keys().next().cloned() {
                    self.tweens.remove(&first);
                }
            }
            self.tweens.insert(key, tween);
        }
    }

    /// Advances all active transitions and prunes completed ones immediately.
    /// Returns `true` when at least one transition remains active.
    pub fn tick(&mut self, now: Instant) -> bool {
        if self.paused {
            return false;
        }
        let mut finished = Vec::new();
        for (id, tween) in &mut self.tweens {
            let val = tween.tick(now);
            self.values.insert(id.clone(), val);
            if !tween.is_active() {
                finished.push(id.clone());
            }
        }
        for id in finished {
            self.tweens.remove(&id);
        }
        // Bound cached rest values defensively as well.
        while self.values.len() > MAX_ACTIVE_ANIMATIONS * 2 {
            if let Some(first) = self.values.keys().next().cloned() {
                if !self.tweens.contains_key(&first) {
                    self.values.remove(&first);
                } else {
                    break;
                }
            }
        }
        !self.tweens.is_empty()
    }

    pub fn value(&self, id: &str, fallback: f32) -> f32 {
        self.values
            .get(&AnimationId(id.to_string()))
            .copied()
            .unwrap_or(fallback)
    }

    pub fn has_active(&self) -> bool {
        !self.paused && !self.tweens.is_empty()
    }

    pub fn active_count(&self) -> usize {
        self.tweens.len()
    }

    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
    }

    pub fn remove(&mut self, id: &str) {
        let key = AnimationId(id.to_string());
        self.tweens.remove(&key);
        self.values.remove(&key);
    }

    /// Emits frame ticks ONLY while at least one transition is active.
    /// Callers map the resulting `Instant` with a zero-sized message constructor
    /// (e.g. `.map(MyMsg::AnimTick)`) to satisfy Iced 0.14's non-capturing closure check.
    pub fn tick_subscription(&self) -> Subscription<Instant> {
        if self.has_active() {
            iced::time::every(Duration::from_millis(16))
        } else {
            Subscription::none()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interpolates_and_cleans_up_completed_transitions() {
        let t0 = Instant::now();
        let mut reg = AnimationRegistry::new();
        reg.animate(
            "toggle",
            0.0,
            1.0,
            Duration::from_millis(200),
            Easing::Linear,
            t0,
            MotionPreference::Full,
        );
        assert!(reg.has_active());
        reg.tick(t0 + Duration::from_millis(100));
        let mid = reg.value("toggle", -1.0);
        assert!((mid - 0.5).abs() < 0.01, "mid={mid}");
        assert!(reg.has_active());
        reg.tick(t0 + Duration::from_millis(250));
        assert_eq!(reg.value("toggle", -1.0), 1.0);
        assert!(
            !reg.has_active(),
            "registry must stop demanding frames after completion"
        );
        assert_eq!(reg.active_count(), 0);
    }

    #[test]
    fn interruption_continues_from_current_value() {
        let t0 = Instant::now();
        let mut tween = Tween::idle(0.0);
        tween.retarget(
            1.0,
            Duration::from_millis(200),
            Easing::Linear,
            t0,
            MotionPreference::Full,
        );
        let mid = tween.tick(t0 + Duration::from_millis(100));
        assert!((mid - 0.5).abs() < 0.01);
        tween.retarget(
            0.0,
            Duration::from_millis(200),
            Easing::Linear,
            t0 + Duration::from_millis(100),
            MotionPreference::Full,
        );
        let after_interrupt = tween.tick(t0 + Duration::from_millis(100));
        assert!(
            (after_interrupt - 0.5).abs() < 0.01,
            "must not jump on interrupt"
        );
        let end = tween.tick(t0 + Duration::from_millis(300));
        assert_eq!(end, 0.0);
    }

    #[test]
    fn reverse_and_delayed_and_reduced_motion() {
        let t0 = Instant::now();
        let mut tween = Tween::idle(0.0);
        tween.retarget_delayed(
            1.0,
            Duration::from_millis(50),
            Duration::from_millis(100),
            Easing::Linear,
            t0,
            MotionPreference::Full,
        );
        assert_eq!(tween.tick(t0 + Duration::from_millis(30)), 0.0);
        assert!((tween.tick(t0 + Duration::from_millis(100)) - 0.5).abs() < 0.01);
        tween.reverse(t0 + Duration::from_millis(100), MotionPreference::Full);
        assert_eq!(tween.tick(t0 + Duration::from_millis(200)), 0.0);

        let mut reduced = Tween::idle(0.0);
        reduced.retarget(
            1.0,
            Duration::from_millis(300),
            Easing::CubicOut,
            t0,
            MotionPreference::Reduced,
        );
        assert_eq!(reduced.value(), 1.0);
        assert!(!reduced.is_active());
    }

    #[test]
    fn registry_stays_bounded() {
        let t0 = Instant::now();
        let mut reg = AnimationRegistry::new();
        for i in 0..(MAX_ACTIVE_ANIMATIONS + 80) {
            reg.animate(
                format!("anim-{i}"),
                0.0,
                1.0,
                Duration::from_millis(500),
                Easing::Linear,
                t0,
                MotionPreference::Full,
            );
        }
        assert!(reg.active_count() <= MAX_ACTIVE_ANIMATIONS);
    }
}
