//! Coordinated native startup animations reusing `psm_ui::animation` (zero extra clocks).
//!
//! All entrance tracks overlap instead of running sequentially, interrupt cleanly when
//! initialization finishes early, honor `MotionPreference::Reduced`, and clear completely
//! upon main-window handoff so zero idle frame subscriptions remain.

use std::time::{Duration, Instant};

use iced::Subscription;
use psm_theme::{MotionDurations, MotionPreference};
use psm_ui::animation::{AnimationRegistry, Easing, Timeline};

const ANIM_PROGRESS: &str = "splash.progress";
const ANIM_STATUS: &str = "splash.status";
const ANIM_INDETERMINATE: &str = "splash.indeterminate";
const ANIM_EXIT: &str = "splash.exit";
const ANIM_MAIN_ENTRY: &str = "main.entry";

/// Snapshot of interpolated visual parameters consumed by splash and main-window views.
#[derive(Debug, Clone, Copy)]
pub struct SplashVisualFrame {
    pub window_opacity: f32,
    pub logo_opacity: f32,
    pub logo_scale: f32,
    pub title_opacity: f32,
    pub title_offset_y: f32,
    pub subtitle_opacity: f32,
    pub status_opacity: f32,
    pub progress_fraction: f32,
    pub indeterminate_phase: f32,
    pub exit_opacity: f32,
    #[allow(dead_code)]
    pub main_entry_opacity: f32,
}

impl Default for SplashVisualFrame {
    fn default() -> Self {
        Self {
            window_opacity: 1.0,
            logo_opacity: 1.0,
            logo_scale: 1.0,
            title_opacity: 1.0,
            title_offset_y: 0.0,
            subtitle_opacity: 1.0,
            status_opacity: 1.0,
            progress_fraction: 0.0,
            indeterminate_phase: 0.0,
            exit_opacity: 1.0,
            main_entry_opacity: 1.0,
        }
    }
}

/// Manages overlapping startup entrance, status crossfade, progress interpolation,
/// indeterminate pulse, splash exit, and main-window entry transitions.
#[derive(Debug)]
pub struct SplashAnimations {
    entrance: Timeline,
    registry: AnimationRegistry,
    indeterminate_active: bool,
    released: bool,
    pref: MotionPreference,
}

impl SplashAnimations {
    /// Begins overlapping entrance animations immediately upon splash creation.
    /// Never delays startup readiness; reduced motion collapses to instant settled values.
    pub fn start_entrance(now: Instant, pref: MotionPreference) -> Self {
        let mut entrance = Timeline::new();
        // Overlapping entrance durations match the Phase 3 motion specification.
        entrance.push_parallel(
            "window_opacity",
            if pref == MotionPreference::Reduced {
                1.0
            } else {
                0.78
            },
            1.0,
            Duration::ZERO,
            MotionDurations::resolve(MotionDurations::SPLASH_WINDOW_APPEAR_MS, pref, 1.0),
            Easing::EaseOut,
            now,
            pref,
        );
        entrance.push_parallel(
            "logo_opacity",
            if pref == MotionPreference::Reduced {
                1.0
            } else {
                0.28
            },
            1.0,
            Duration::ZERO,
            MotionDurations::resolve(MotionDurations::SPLASH_LOGO_APPEAR_MS, pref, 1.0),
            Easing::EaseOut,
            now,
            pref,
        );
        entrance.push_parallel(
            "logo_scale",
            if pref == MotionPreference::Reduced {
                1.0
            } else {
                0.94
            },
            1.0,
            Duration::ZERO,
            MotionDurations::resolve(MotionDurations::SPLASH_LOGO_APPEAR_MS, pref, 1.0),
            Easing::CubicOut,
            now,
            pref,
        );
        entrance.push_parallel(
            "title_opacity",
            if pref == MotionPreference::Reduced {
                1.0
            } else {
                0.0
            },
            1.0,
            Duration::from_millis(if pref == MotionPreference::Reduced {
                0
            } else {
                35
            }),
            MotionDurations::resolve(MotionDurations::SPLASH_TITLE_REVEAL_MS, pref, 1.0),
            Easing::CubicOut,
            now,
            pref,
        );
        entrance.push_parallel(
            "title_offset_y",
            if pref == MotionPreference::Reduced {
                0.0
            } else {
                5.0
            },
            0.0,
            Duration::from_millis(if pref == MotionPreference::Reduced {
                0
            } else {
                35
            }),
            MotionDurations::resolve(MotionDurations::SPLASH_TITLE_REVEAL_MS, pref, 1.0),
            Easing::CubicOut,
            now,
            pref,
        );
        entrance.push_parallel(
            "subtitle_opacity",
            if pref == MotionPreference::Reduced {
                1.0
            } else {
                0.0
            },
            1.0,
            Duration::from_millis(if pref == MotionPreference::Reduced {
                0
            } else {
                65
            }),
            MotionDurations::resolve(MotionDurations::SPLASH_SUBTITLE_APPEAR_MS, pref, 1.0),
            Easing::EaseOut,
            now,
            pref,
        );

        let mut registry = AnimationRegistry::new();
        let indeterminate_active = pref == MotionPreference::Full;
        if indeterminate_active {
            registry.animate(
                ANIM_INDETERMINATE,
                0.0,
                1.0,
                Duration::from_millis(1200),
                Easing::Linear,
                now,
                pref,
            );
        }

        Self {
            entrance,
            registry,
            indeterminate_active,
            released: false,
            pref,
        }
    }

    /// Triggers a smooth status-message opacity fade without shifting layout height.
    pub fn on_status_changed(&mut self, now: Instant, pref: MotionPreference) {
        self.pref = pref;
        if self.released {
            return;
        }
        self.registry.animate(
            ANIM_STATUS,
            if pref == MotionPreference::Reduced {
                1.0
            } else {
                0.25
            },
            1.0,
            MotionDurations::resolve(MotionDurations::SPLASH_STATUS_TRANSITION_MS, pref, 1.0),
            Easing::EaseOut,
            now,
            pref,
        );
    }

    /// Smoothly interpolates determinate progress towards a real completed fraction.
    pub fn set_progress_target(
        &mut self,
        target: Option<f32>,
        now: Instant,
        pref: MotionPreference,
    ) {
        self.pref = pref;
        if self.released {
            return;
        }
        match target {
            Some(frac) => {
                self.indeterminate_active = false;
                self.registry.remove(ANIM_INDETERMINATE);
                let current = self.registry.value(ANIM_PROGRESS, 0.0);
                self.registry.animate(
                    ANIM_PROGRESS,
                    current,
                    frac.clamp(0.0, 1.0),
                    MotionDurations::resolve(MotionDurations::SPLASH_PROGRESS_INTERP_MS, pref, 1.0),
                    Easing::CubicOut,
                    now,
                    pref,
                );
            }
            None => {
                self.indeterminate_active = pref == MotionPreference::Full;
                if self.indeterminate_active && !self.registry.has_active() {
                    self.registry.animate(
                        ANIM_INDETERMINATE,
                        0.0,
                        1.0,
                        Duration::from_millis(1200),
                        Easing::Linear,
                        now,
                        pref,
                    );
                }
            }
        }
    }

    /// Interrupts any unfinished entrance animation and starts the crisp splash exit fade.
    /// Returns `true` when an async exit animation is running (caller waits for tick completion),
    /// or `false` when reduced motion completes exit immediately.
    pub fn begin_exit(&mut self, now: Instant, pref: MotionPreference) -> bool {
        self.pref = pref;
        self.indeterminate_active = false;
        self.registry.remove(ANIM_INDETERMINATE);
        // Settle entrance tracks immediately so exit fades smoothly from current visual state.
        self.entrance.tick(now + Duration::from_secs(1));
        if pref == MotionPreference::Reduced {
            return false;
        }
        self.registry.animate(
            ANIM_EXIT,
            1.0,
            0.0,
            MotionDurations::resolve(MotionDurations::SPLASH_EXIT_MS, pref, 1.0),
            Easing::EaseOut,
            now,
            pref,
        );
        self.registry.has_active()
    }

    /// Starts the main-window appearance fade after handoff (`<= 200ms`).
    pub fn begin_main_entry(&mut self, now: Instant, pref: MotionPreference) -> bool {
        self.pref = pref;
        self.released = false;
        self.indeterminate_active = false;
        self.registry.remove(ANIM_EXIT);
        self.registry.remove(ANIM_PROGRESS);
        self.registry.remove(ANIM_STATUS);
        self.registry.remove(ANIM_INDETERMINATE);
        if pref == MotionPreference::Reduced {
            return false;
        }
        self.registry.animate(
            ANIM_MAIN_ENTRY,
            0.0,
            1.0,
            MotionDurations::resolve(MotionDurations::MAIN_WINDOW_APPEAR_MS, pref, 1.0),
            Easing::EaseOut,
            now,
            pref,
        );
        self.registry.has_active()
    }

    /// Updates all active tracks and restarts the indeterminate sweep only while needed.
    pub fn tick(&mut self, now: Instant, pref: MotionPreference) {
        self.pref = pref;
        if self.released {
            return;
        }
        let _ = self.entrance.tick(now);
        let reg_active = self.registry.tick(now);
        if self.indeterminate_active && pref == MotionPreference::Full && !reg_active {
            self.registry.animate(
                ANIM_INDETERMINATE,
                0.0,
                1.0,
                Duration::from_millis(1200),
                Easing::Linear,
                now,
                pref,
            );
        }
    }

    /// Returns `true` when the splash exit fade tween has completed.
    pub fn exit_finished(&self) -> bool {
        self.registry.value(ANIM_EXIT, 0.0) <= 0.02
    }

    /// Returns `true` when the main-window entry fade tween has completed.
    pub fn main_entry_finished(&self) -> bool {
        self.registry.value(ANIM_MAIN_ENTRY, 1.0) >= 0.99
    }

    /// Stops and clears all splash animation state so zero idle frame subscriptions remain.
    pub fn release_all(&mut self) {
        self.released = true;
        self.indeterminate_active = false;
        self.entrance = Timeline::new();
        self.registry = AnimationRegistry::new();
    }

    pub fn has_active(&self) -> bool {
        !self.released && (self.entrance.is_active() || self.registry.has_active())
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn active_count(&self) -> usize {
        if self.released {
            0
        } else {
            self.registry.active_count() + usize::from(self.entrance.is_active())
        }
    }

    /// Demand-driven frame subscription (`Subscription::none()` when idle or released).
    pub fn tick_subscription(&self) -> Subscription<Instant> {
        if self.has_active() {
            iced::time::every(Duration::from_millis(16))
        } else {
            Subscription::none()
        }
    }

    /// Reads the current interpolated visual values for rendering.
    pub fn frame(&self) -> SplashVisualFrame {
        if self.released {
            return SplashVisualFrame::default();
        }
        SplashVisualFrame {
            window_opacity: self.entrance.value("window_opacity").unwrap_or(1.0),
            logo_opacity: self.entrance.value("logo_opacity").unwrap_or(1.0),
            logo_scale: self.entrance.value("logo_scale").unwrap_or(1.0),
            title_opacity: self.entrance.value("title_opacity").unwrap_or(1.0),
            title_offset_y: self.entrance.value("title_offset_y").unwrap_or(0.0),
            subtitle_opacity: self.entrance.value("subtitle_opacity").unwrap_or(1.0),
            status_opacity: self.registry.value(ANIM_STATUS, 1.0),
            progress_fraction: self.registry.value(ANIM_PROGRESS, 0.0),
            indeterminate_phase: self.registry.value(ANIM_INDETERMINATE, 0.0),
            exit_opacity: self.registry.value(ANIM_EXIT, 1.0),
            main_entry_opacity: self.registry.value(ANIM_MAIN_ENTRY, 1.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entrance_overlaps_and_interrupts_cleanly_on_early_ready() {
        let t0 = Instant::now();
        let mut anim = SplashAnimations::start_entrance(t0, MotionPreference::Full);
        assert!(anim.has_active());

        // Mid-entrance at 80ms, interrupt immediately for splash exit.
        anim.tick(t0 + Duration::from_millis(80), MotionPreference::Full);
        let mid = anim.frame();
        assert!(mid.logo_scale > 0.94 && mid.logo_scale <= 1.0);

        let exiting = anim.begin_exit(t0 + Duration::from_millis(80), MotionPreference::Full);
        assert!(exiting);
        anim.tick(t0 + Duration::from_millis(260), MotionPreference::Full);
        assert!(anim.exit_finished());

        anim.release_all();
        assert_eq!(anim.active_count(), 0);
        assert!(!anim.has_active());
    }

    #[test]
    fn reduced_motion_snaps_immediately_with_zero_active_animations() {
        let t0 = Instant::now();
        let mut anim = SplashAnimations::start_entrance(t0, MotionPreference::Reduced);
        assert!(!anim.has_active());
        assert_eq!(anim.active_count(), 0);
        let frame = anim.frame();
        assert_eq!(frame.logo_scale, 1.0);
        assert_eq!(frame.window_opacity, 1.0);
        assert_eq!(frame.title_offset_y, 0.0);
        assert!(!anim.begin_exit(t0, MotionPreference::Reduced));
        assert!(!anim.begin_main_entry(t0, MotionPreference::Reduced));
    }

    #[test]
    fn progress_interpolation_cancels_indeterminate_sweep() {
        let t0 = Instant::now();
        let mut anim = SplashAnimations::start_entrance(t0, MotionPreference::Full);
        anim.set_progress_target(Some(0.6), t0, MotionPreference::Full);
        anim.tick(t0 + Duration::from_millis(300), MotionPreference::Full);
        assert!((anim.frame().progress_fraction - 0.6).abs() < 0.01);
        assert!(
            !anim.has_active(),
            "must stop demanding frames once settled"
        );
    }
}
