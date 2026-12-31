//! Safe lifecycle action tracking, conflict prevention, and confirmation descriptors.

use std::collections::BTreeMap;

use psm_core::models::{Server, ServerStatus};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingServerAction {
    Starting,
    Stopping,
    Restarting,
    Refreshing,
}

impl PendingServerAction {
    pub const fn label(self) -> &'static str {
        match self {
            PendingServerAction::Starting => "Starting…",
            PendingServerAction::Stopping => "Stopping…",
            PendingServerAction::Restarting => "Restarting…",
            PendingServerAction::Refreshing => "Refreshing…",
        }
    }
}

/// Confirmation dialog required before interrupting a running server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfirmServerDialog {
    Stop {
        server_id: i64,
        server_name: String,
        known_players: Option<u32>,
    },
    Restart {
        server_id: i64,
        server_name: String,
        known_players: Option<u32>,
    },
}

/// Tracks in-flight lifecycle operations keyed by stable `server_id`.
#[derive(Debug, Default)]
pub struct PendingActionTracker {
    in_flight: BTreeMap<i64, PendingServerAction>,
}

impl PendingActionTracker {
    pub fn get(&self, server_id: i64) -> Option<PendingServerAction> {
        self.in_flight.get(&server_id).copied()
    }

    #[allow(dead_code)]
    pub fn is_busy(&self, server_id: i64) -> bool {
        self.in_flight.contains_key(&server_id)
    }

    pub fn len(&self) -> usize {
        self.in_flight.len()
    }

    pub fn iter(&self) -> impl Iterator<Item = (i64, PendingServerAction)> + '_ {
        self.in_flight.iter().map(|(&id, &act)| (id, act))
    }

    /// Attempts to reserve a lifecycle action for `server_id`. Rejects conflicting/duplicate ops
    /// and incompatible server states (remote, updating, etc.) without locking other servers.
    pub fn try_begin(
        &mut self,
        server: &Server,
        action: PendingServerAction,
        installing: bool,
    ) -> Result<(), &'static str> {
        if self.in_flight.contains_key(&server.id) {
            return Err("Another operation is already in progress for this server.");
        }
        if installing {
            return Err("Cannot change server power state while an installation is active.");
        }
        if matches!(action, PendingServerAction::Refreshing) {
            self.in_flight.insert(server.id, action);
            return Ok(());
        }
        if server.is_remote {
            return Err("Remote servers are managed externally and cannot be controlled locally.");
        }
        if server.status == ServerStatus::Updating {
            return Err("Cannot start, stop, or restart a server while it is updating.");
        }

        match action {
            PendingServerAction::Starting => {
                if !matches!(server.status, ServerStatus::Stopped | ServerStatus::Crashed) {
                    return Err("Server must be stopped before starting.");
                }
            }
            PendingServerAction::Stopping | PendingServerAction::Restarting => {
                if !matches!(
                    server.status,
                    ServerStatus::Running | ServerStatus::Online | ServerStatus::Starting
                ) {
                    return Err("Server is not currently running.");
                }
            }
            PendingServerAction::Refreshing => {}
        }
        self.in_flight.insert(server.id, action);
        Ok(())
    }

    pub fn finish(&mut self, server_id: i64) {
        self.in_flight.remove(&server_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dashboard::filters::tests::mk_srv;

    #[test]
    fn prevents_duplicate_conflicting_remote_and_updating_actions() {
        let mut tracker = PendingActionTracker::default();
        let offline = mk_srv(1, "Alpha", ServerStatus::Stopped, false, "");
        let remote = mk_srv(2, "Remote", ServerStatus::Stopped, true, "");
        let updating = mk_srv(3, "Updating", ServerStatus::Updating, false, "");
        let other = mk_srv(4, "Beta", ServerStatus::Stopped, false, "");

        assert!(tracker
            .try_begin(&offline, PendingServerAction::Starting, false)
            .is_ok());
        assert!(tracker
            .try_begin(&offline, PendingServerAction::Starting, false)
            .is_err());
        assert!(tracker
            .try_begin(&offline, PendingServerAction::Stopping, false)
            .is_err());
        // Unrelated server remains operable.
        assert!(tracker
            .try_begin(&other, PendingServerAction::Starting, false)
            .is_ok());
        assert!(tracker
            .try_begin(&remote, PendingServerAction::Starting, false)
            .is_err());
        assert!(tracker
            .try_begin(&updating, PendingServerAction::Starting, false)
            .is_err());
        assert!(tracker
            .try_begin(&other, PendingServerAction::Stopping, true)
            .is_err());

        tracker.finish(1);
        assert!(!tracker.is_busy(1));
        assert!(tracker.is_busy(4));
    }
}
