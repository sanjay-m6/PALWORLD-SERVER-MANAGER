//! Single-instance guard preventing duplicate managers from running duplicate jobs.

use psm_core::error::{AppError, AppResult};
use single_instance::SingleInstance;

/// Holds the OS-level single-instance lock for the lifetime of the process.
pub struct InstanceGuard {
    _inner: SingleInstance,
}

impl InstanceGuard {
    /// Attempts to acquire the global single-instance lock.
    /// Returns `Ok(Some(guard))` when this process is the primary instance,
    /// or `Ok(None)` when another instance is already running.
    pub fn try_acquire(lock_id: &str) -> AppResult<Option<Self>> {
        let instance = SingleInstance::new(lock_id)
            .map_err(|e| AppError::Platform(format!("Single-instance init failed: {}", e)))?;
        if instance.is_single() {
            Ok(Some(Self { _inner: instance }))
        } else {
            Ok(None)
        }
    }
}
