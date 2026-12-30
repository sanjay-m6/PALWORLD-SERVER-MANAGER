//! Monotonic transitions supporting delays, reversal, interruption, and reduced motion.

use std::time::{Duration, Instant};

use iced::Color;
use psm_theme::semantic::lerp_color;
use psm_theme::MotionPreference;

use crate::animation::easing::Easing;

/// Scalar tween interpolating smoothly between `from` and `to` over monotonic time.
#[derive(Debug, Clone, Copy)]
pub struct Tween {
    from: f32,
    to: f32,
    current: f32,
    started_at: Instant,
    delay: Duration,
    duration: Duration,
    easing: Easing,
    done: bool,
}

impl Tween {
    pub fn idle(initial: f32) -> Self {
        Self {
            from: initial,
            to: initial,
            current: initial,
            started_at: Instant::now(),
            delay: Duration::ZERO,
            duration: Duration::ZERO,
            easing: Easing::CubicOut,
            done: true,
        }
    }

    /// Starts or smoothly interrupts a transition toward `target` from the current visual value.
    pub fn retarget(
        &mut self,
        target: f32,
        duration: Duration,
        easing: Easing,
        now: Instant,
        pref: MotionPreference,
    ) {
        self.retarget_delayed(target, Duration::ZERO, duration, easing, now, pref);
    }

    pub fn retarget_delayed(
        &mut self,
        target: f32,
        delay: Duration,
        duration: Duration,
        easing: Easing,
        now: Instant,
        pref: MotionPreference,
    ) {
        self.tick(now);
        self.from = self.current;
        self.to = target;
        self.started_at = now;
        self.easing = easing;
        if pref == MotionPreference::Reduced || duration.is_zero() {
            self.delay = Duration::ZERO;
            self.duration = Duration::ZERO;
            self.current = target;
            self.done = true;
        } else {
            self.delay = delay;
            self.duration = duration;
            self.done = (self.to - self.from).abs() < f32::EPSILON;
            if self.done {
                self.current = target;
            }
        }
    }

    /// Reverses the transition smoothly from the current value back to its previous origin.
    pub fn reverse(&mut self, now: Instant, pref: MotionPreference) {
        let new_target = self.from;
        let dur = self.duration;
        let easing = self.easing;
        self.retarget(new_target, dur, easing, now, pref);
    }

    pub fn tick(&mut self, now: Instant) -> f32 {
        if self.done {
            return self.current;
        }
        let elapsed = now.saturating_duration_since(self.started_at);
        if elapsed < self.delay {
            self.current = self.from;
            return self.current;
        }
        let active_elapsed = elapsed - self.delay;
        if active_elapsed >= self.duration || self.duration.is_zero() {
            self.current = self.to;
            self.done = true;
        } else {
            let raw = active_elapsed.as_secs_f32() / self.duration.as_secs_f32();
            let eased = self.easing.sample(raw);
            self.current = self.from + (self.to - self.from) * eased;
        }
        self.current
    }

    pub fn value(&self) -> f32 {
        self.current
    }

    pub fn target(&self) -> f32 {
        self.to
    }

    pub fn is_active(&self) -> bool {
        !self.done
    }
}

/// Interpolates between two `iced::Color` values using an underlying `Tween`.
#[derive(Debug, Clone, Copy)]
pub struct ColorTween {
    from: Color,
    to: Color,
    progress: Tween,
}

impl ColorTween {
    pub fn idle(initial: Color) -> Self {
        Self {
            from: initial,
            to: initial,
            progress: Tween::idle(1.0),
        }
    }

    pub fn retarget(
        &mut self,
        target: Color,
        duration: Duration,
        easing: Easing,
        now: Instant,
        pref: MotionPreference,
    ) {
        self.from = self.current(now);
        self.to = target;
        self.progress = Tween::idle(0.0);
        self.progress.retarget(1.0, duration, easing, now, pref);
    }

    pub fn tick(&mut self, now: Instant) -> Color {
        let t = self.progress.tick(now);
        lerp_color(self.from, self.to, t)
    }

    pub fn current(&self, now: Instant) -> Color {
        let mut copy = *self;
        copy.tick(now)
    }

    pub fn is_active(&self) -> bool {
        self.progress.is_active()
    }
}
