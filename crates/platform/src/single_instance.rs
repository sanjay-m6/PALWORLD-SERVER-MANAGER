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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_duplicate_instance_while_guard_is_held_and_releases_on_drop() {
        let lock_id = format!("psm-test-lock-{}", std::process::id());
        let first = InstanceGuard::try_acquire(&lock_id)
            .expect("primary acquire should succeed")
            .expect("primary should own lock");
        let second =
            InstanceGuard::try_acquire(&lock_id).expect("secondary acquire should not error");
        assert!(second.is_none(), "duplicate launch must be rejected");
        drop(first);
        let third = InstanceGuard::try_acquire(&lock_id)
            .expect("re-acquire after release should not error");
        assert!(third.is_some(), "lock must be released after guard drops");
    }
}
