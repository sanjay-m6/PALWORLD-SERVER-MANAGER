//! Thin compatibility facade delegating to the Phase 3 startup coordinator.
//!
//! All real initialization logic lives inside `crate::startup::coordinator` so there is
//! a single authoritative implementation.

#[allow(unused_imports)]
pub use crate::startup::coordinator::{
    run_attempt_stream, CancelHandle, InitSuccess, LoadedPreferences, StartupEvent, StartupRequest,
};
