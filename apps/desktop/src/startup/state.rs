//! Typed startup state machine with attempt IDs, stale-event rejection, and safe cancellation.

use std::time::Instant;

use crate::startup::copy::{self, StartupLocale};
use crate::startup::first_launch::LaunchContext;
use crate::startup::progress::{ProgressTracker, StartupProgress};
use crate::startup::recovery::StartupFailure;
use crate::startup::stage::StartupStage;
use crate::startup::timing::StartupTimings;

/// High-level lifecycle states governing the splash experience and backend ownership.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartupState {
    Preparing,
    InitializingRenderer,
    LoadingResources,
    ResolvingPaths,
    OpeningDatabase,
    ApplyingMigrations,
    LoadingPreferences,
    InitializingServices,
    LoadingServerInventory,
    PreparingMainWindow,
    Ready,
    RecoverableFailure(StartupFailure),
    FatalFailure(StartupFailure),
    Cancelling,
    ShuttingDown,
}

impl StartupState {
    pub fn from_stage(stage: StartupStage) -> Self {
        match stage {
            StartupStage::Preparing => StartupState::Preparing,
            StartupStage::InitializingRenderer => StartupState::InitializingRenderer,
            StartupStage::LoadingResources => StartupState::LoadingResources,
            StartupStage::ResolvingPaths => StartupState::ResolvingPaths,
            StartupStage::OpeningDatabase => StartupState::OpeningDatabase,
            StartupStage::ApplyingMigrations => StartupState::ApplyingMigrations,
            StartupStage::LoadingPreferences => StartupState::LoadingPreferences,
            StartupStage::InitializingServices => StartupState::InitializingServices,
            StartupStage::LoadingServerInventory => StartupState::LoadingServerInventory,
            StartupStage::PreparingMainWindow => StartupState::PreparingMainWindow,
            StartupStage::Ready => StartupState::Ready,
        }
    }

    pub fn stage(&self) -> Option<StartupStage> {
        match self {
            StartupState::Preparing => Some(StartupStage::Preparing),
            StartupState::InitializingRenderer => Some(StartupStage::InitializingRenderer),
            StartupState::LoadingResources => Some(StartupStage::LoadingResources),
            StartupState::ResolvingPaths => Some(StartupStage::ResolvingPaths),
            StartupState::OpeningDatabase => Some(StartupStage::OpeningDatabase),
            StartupState::ApplyingMigrations => Some(StartupStage::ApplyingMigrations),
            StartupState::LoadingPreferences => Some(StartupStage::LoadingPreferences),
            StartupState::InitializingServices => Some(StartupStage::InitializingServices),
            StartupState::LoadingServerInventory => Some(StartupStage::LoadingServerInventory),
            StartupState::PreparingMainWindow => Some(StartupStage::PreparingMainWindow),
            StartupState::Ready => Some(StartupStage::Ready),
            StartupState::RecoverableFailure(_)
            | StartupState::FatalFailure(_)
            | StartupState::Cancelling
            | StartupState::ShuttingDown => None,
        }
    }

    pub fn is_terminal(&self) -> bool {
        matches!(
            self,
            StartupState::Ready
                | StartupState::RecoverableFailure(_)
                | StartupState::FatalFailure(_)
                | StartupState::ShuttingDown
        )
    }

    pub fn is_failed(&self) -> bool {
        matches!(
            self,
            StartupState::RecoverableFailure(_) | StartupState::FatalFailure(_)
        )
    }

    pub fn is_cancelling_or_stopping(&self) -> bool {
        matches!(self, StartupState::Cancelling | StartupState::ShuttingDown)
    }

    pub fn failure(&self) -> Option<&StartupFailure> {
        match self {
            StartupState::RecoverableFailure(f) | StartupState::FatalFailure(f) => Some(f),
            _ => None,
        }
    }
}

/// Visual shell phase controlling splash vs main-window rendering and transition handoff.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowPhase {
    SplashActive,
    SplashExiting,
    MainEntering,
    MainReady,
}

/// Coordinates startup attempts, monotonic progress, timing, and stale-event filtering.
///
/// Guarantees only one active bootstrap attempt at a time and strictly rejects asynchronous
/// progress/completion/error messages belonging to cancelled or superseded attempts.
pub struct StartupMachine {
    active_attempt_id: u64,
    attempt_in_flight: bool,
    pub state: StartupState,
    pub window_phase: WindowPhase,
    pub launch_context: LaunchContext,
    pub locale: StartupLocale,
    pub progress: ProgressTracker,
    pub timings: StartupTimings,
    pub status_text: String,
    pub previous_status_text: Option<String>,
    pub details_expanded: bool,
    pub diagnostics_copied: bool,
    pub safe_mode: bool,
}

impl StartupMachine {
    pub fn new(safe_mode: bool, process_start: Instant) -> Self {
        let locale = StartupLocale::En;
        let initial_msg = copy::stage_message(locale, StartupStage::Preparing).to_string();
        Self {
            active_attempt_id: 1,
            attempt_in_flight: true,
            state: StartupState::Preparing,
            window_phase: WindowPhase::SplashActive,
            launch_context: if safe_mode {
                LaunchContext::SafeMode
            } else {
                LaunchContext::FirstLaunch
            },
            locale,
            progress: ProgressTracker::new(1, initial_msg.clone(), process_start),
            timings: StartupTimings::new(process_start),
            status_text: initial_msg,
            previous_status_text: None,
            details_expanded: false,
            diagnostics_copied: false,
            safe_mode,
        }
    }

    pub fn active_attempt_id(&self) -> u64 {
        self.active_attempt_id
    }

    pub fn is_attempt_in_flight(&self) -> bool {
        self.attempt_in_flight
    }

    /// Starts a retry attempt only if not cancelling/shutting down and no active attempt is running.
    /// Returns `Some(new_attempt_id)` when a retry may launch, or `None` when rejected.
    pub fn begin_retry(&mut self, safe_mode_override: Option<bool>, now: Instant) -> Option<u64> {
        if self.state.is_cancelling_or_stopping() || self.attempt_in_flight {
            return None;
        }
        if let Some(sm) = safe_mode_override {
            self.safe_mode = sm;
        }
        self.active_attempt_id = self.active_attempt_id.saturating_add(1);
        self.attempt_in_flight = true;
        self.state = StartupState::Preparing;
        self.window_phase = WindowPhase::SplashActive;
        self.details_expanded = false;
        self.diagnostics_copied = false;
        self.launch_context = if self.safe_mode {
            LaunchContext::SafeMode
        } else {
            LaunchContext::FirstLaunch
        };
        let initial_msg = copy::stage_message(self.locale, StartupStage::Preparing).to_string();
        self.previous_status_text = None;
        self.status_text = initial_msg.clone();
        self.progress
            .reset_for_attempt(self.active_attempt_id, initial_msg, now);
        self.timings = StartupTimings::new(now);
        Some(self.active_attempt_id)
    }

    /// Applies an incoming progress message. Rejects stale, backward, or post-cancellation updates.
    /// Returns `true` when the visual status message changed (so status crossfade can start).
    pub fn apply_progress(&mut self, update: StartupProgress, now: Instant) -> bool {
        if !self.attempt_in_flight
            || self.state.is_cancelling_or_stopping()
            || self.state.is_terminal()
        {
            return false;
        }
        if update.attempt_id != self.active_attempt_id {
            return false;
        }
        let stage = update.stage;
        if let Some(current_stage) = self.state.stage() {
            if !current_stage.can_advance_to(stage) {
                return false;
            }
        }
        let next_msg = update.status_message.clone();
        if !self.progress.apply(update) {
            return false;
        }
        self.timings.enter_stage(stage, now);
        self.state = StartupState::from_stage(stage);

        let status_changed = self.status_text != next_msg;
        if status_changed {
            self.previous_status_text = Some(std::mem::replace(&mut self.status_text, next_msg));
        }
        status_changed
    }

    /// Validates and records successful completion for `attempt_id`.
    /// Rejects stale or duplicate `Ready` events and anything arriving after cancellation.
    pub fn mark_ready(
        &mut self,
        attempt_id: u64,
        launch_context: LaunchContext,
        now: Instant,
    ) -> bool {
        if !self.attempt_in_flight
            || attempt_id != self.active_attempt_id
            || self.state.is_cancelling_or_stopping()
            || matches!(self.state, StartupState::Ready)
        {
            return false;
        }
        self.attempt_in_flight = false;
        self.launch_context = launch_context;
        let ready_msg = copy::stage_message(self.locale, StartupStage::Ready).to_string();
        let _ = self.progress.apply(StartupProgress::stage_completed(
            attempt_id,
            StartupStage::Ready,
            "ready",
            StartupStage::TOTAL_WORK_STAGES,
            StartupStage::TOTAL_WORK_STAGES,
            ready_msg.clone(),
            now,
        ));
        self.timings.enter_stage(StartupStage::Ready, now);
        self.previous_status_text = Some(std::mem::replace(&mut self.status_text, ready_msg));
        self.state = StartupState::Ready;
        true
    }

    /// Records a failure for `attempt_id`. Rejects stale attempts or post-cancellation events.
    pub fn mark_failed(&mut self, attempt_id: u64, failure: StartupFailure) -> bool {
        if !self.attempt_in_flight
            || attempt_id != self.active_attempt_id
            || self.state.is_cancelling_or_stopping()
            || matches!(self.state, StartupState::Ready)
        {
            return false;
        }
        self.attempt_in_flight = false;
        self.launch_context = LaunchContext::Recovery;
        self.diagnostics_copied = false;
        self.state = if failure.kind.is_recoverable() {
            StartupState::RecoverableFailure(failure)
        } else {
            StartupState::FatalFailure(failure)
        };
        true
    }

    /// Marks the active startup attempt as cancelling and rejects any subsequent completion events.
    pub fn begin_cancel(&mut self) -> bool {
        if self.state.is_cancelling_or_stopping() {
            return false;
        }
        self.attempt_in_flight = false;
        self.state = StartupState::Cancelling;
        self.status_text = copy::strings(self.locale).cancelling.to_string();
        true
    }

    /// Transitions cancelling/exit flow into final `ShuttingDown`.
    pub fn mark_shutting_down(&mut self) {
        self.attempt_in_flight = false;
        self.state = StartupState::ShuttingDown;
    }

    /// Updates active locale before final handoff (e.g. once SQLite preferences are loaded).
    pub fn set_locale(&mut self, locale: StartupLocale) {
        self.locale = locale;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::startup::recovery::StartupErrorKind;

    #[test]
    fn initial_state_and_valid_stage_ordering() {
        let t0 = Instant::now();
        let mut sm = StartupMachine::new(false, t0);
        assert_eq!(sm.state, StartupState::Preparing);
        assert_eq!(sm.active_attempt_id(), 1);
        assert!(sm.is_attempt_in_flight());

        let changed = sm.apply_progress(
            StartupProgress::stage_completed(
                1,
                StartupStage::OpeningDatabase,
                "open_db",
                4,
                10,
                "Opening local database...",
                t0,
            ),
            t0,
        );
        assert!(changed);
        assert_eq!(sm.state, StartupState::OpeningDatabase);

        // Backward stage transition must be rejected.
        let rejected = sm.apply_progress(
            StartupProgress::stage_completed(
                1,
                StartupStage::ResolvingPaths,
                "paths",
                3,
                10,
                "Paths...",
                t0,
            ),
            t0,
        );
        assert!(!rejected);
        assert_eq!(sm.state, StartupState::OpeningDatabase);
    }

    #[test]
    fn rejects_duplicate_ready_and_stale_attempt_messages() {
        let t0 = Instant::now();
        let mut sm = StartupMachine::new(false, t0);
        assert!(!sm.mark_ready(99, LaunchContext::ExistingInstallation, t0));
        assert!(sm.mark_ready(1, LaunchContext::ExistingInstallation, t0));
        assert_eq!(sm.state, StartupState::Ready);
        assert!(!sm.mark_ready(1, LaunchContext::ExistingInstallation, t0));
    }

    #[test]
    fn guards_retry_during_flight_and_cancellation() {
        let t0 = Instant::now();
        let mut sm = StartupMachine::new(false, t0);
        // Reject retry while attempt 1 is still running.
        assert_eq!(sm.begin_retry(None, t0), None);

        let failure = StartupFailure::new(
            StartupErrorKind::DatabaseLocked,
            StartupStage::OpeningDatabase,
            "database is locked",
            None,
            None,
            StartupLocale::En,
        );
        assert!(sm.mark_failed(1, failure));
        assert!(sm.state.is_failed());
        assert_eq!(sm.launch_context, LaunchContext::Recovery);

        let next = sm.begin_retry(None, t0);
        assert_eq!(next, Some(2));
        assert_eq!(sm.state, StartupState::Preparing);

        // Stale failure from attempt 1 must be ignored.
        let stale_fail = StartupFailure::new(
            StartupErrorKind::DatabaseCorrupt,
            StartupStage::OpeningDatabase,
            "not a database",
            None,
            None,
            StartupLocale::En,
        );
        assert!(!sm.mark_failed(1, stale_fail));
        assert_eq!(sm.state, StartupState::Preparing);

        // Rapid second retry while attempt 2 is in flight must be rejected.
        assert_eq!(sm.begin_retry(None, t0), None);

        // Cancel blocks subsequent Ready and blocks retry.
        assert!(sm.begin_cancel());
        assert!(!sm.mark_ready(2, LaunchContext::ExistingInstallation, t0));
        assert_eq!(sm.begin_retry(None, t0), None);
    }
}
