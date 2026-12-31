//! Typed application event system and bounded broadcast bus.

use std::hash::{Hash, Hasher};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;

static NEXT_BUS_ID: AtomicU64 = AtomicU64::new(1);

use crate::models::{
    InstallProgressPayload, InstallState, LogLine, ServerStatus, SystemInfo, UpdateDetectedPayload,
};

/// Default bounded capacity for the application event bus.
pub const DEFAULT_EVENT_BUS_CAPACITY: usize = 512;

/// Notification severity used for both in-app and desktop notifications.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NotificationLevel {
    Info,
    Success,
    Warning,
    Error,
}

/// Framework-independent typed events emitted by backend services.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AppEvent {
    ServerStatusChanged {
        server_id: i64,
        status: ServerStatus,
    },
    /// Emitted strictly after a transactional local new-server registration commits.
    /// Never carries credentials.
    ServerRegistered {
        server_id: i64,
        name: String,
        branch: String,
    },
    /// Emitted strictly after a non-destructive existing-server import commits.
    /// Never carries credentials.
    ServerImported {
        server_id: i64,
        name: String,
        branch: String,
    },
    /// Emitted strictly after a remote-server registration commits.
    /// Never carries credentials.
    RemoteServerRegistered {
        server_id: i64,
        name: String,
        verified: bool,
    },
    ServerStarted {
        server_id: i64,
        timestamp: String,
    },
    ServerStopped {
        server_id: i64,
        reason: Option<String>,
        exit_code: Option<i32>,
        uptime_seconds: Option<u64>,
        timestamp: String,
    },
    ServerCrashed {
        server_id: i64,
        reason: Option<String>,
        exit_code: Option<i32>,
        timestamp: String,
    },
    ServerCrashLoop {
        server_id: i64,
    },
    ServerUpdateAvailable(UpdateDetectedPayload),
    ServerUpdateProgress(InstallProgressPayload),
    ServerUpdateNotification {
        server_id: i64,
        server_name: String,
        event_type: String,
        message: String,
    },
    InstallationStarted {
        server_id: i64,
        branch: String,
    },
    InstallationProgress(InstallState),
    InstallationLog {
        server_id: i64,
        line: String,
    },
    InstallationCompleted {
        server_id: i64,
    },
    InstallationFailed {
        server_id: i64,
        error: String,
    },
    InstallationCancelled {
        server_id: i64,
    },
    BackupStarted {
        server_id: i64,
    },
    BackupRestoreProgress {
        server_id: i64,
        stage: String,
    },
    BackupCompleted {
        server_id: i64,
        backup_id: Option<i64>,
    },
    BackupFailed {
        server_id: i64,
        error: String,
    },
    PlayerConnected {
        server_id: i64,
        player_name: String,
    },
    PlayerDisconnected {
        server_id: i64,
        player_name: String,
    },
    RconStatusChanged {
        server_id: i64,
        connected: bool,
    },
    RconMessageReceived {
        server_id: i64,
        command: String,
        response: String,
    },
    LogReceived {
        server_id: i64,
        line: LogLine,
    },
    SystemMetricsUpdated(SystemInfo),
    SchedulerTaskStarted {
        task_id: i64,
        server_id: i64,
        task_type: String,
    },
    SchedulerTaskCompleted {
        task_id: i64,
        server_id: i64,
        task_type: String,
        success: bool,
    },
    DiscordStatusChanged {
        status: String,
    },
    Notification {
        level: NotificationLevel,
        title: String,
        message: String,
        desktop: bool,
    },
    SettingsChanged {
        key: String,
    },
    ApplicationError {
        context: String,
        message: String,
    },
    ShutdownRequested,
}

/// Bounded broadcast event bus shared across backend services and UI subscriptions.
#[derive(Clone, Debug)]
pub struct EventBus {
    id: u64,
    sender: broadcast::Sender<AppEvent>,
}

impl Hash for EventBus {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

impl EventBus {
    /// Creates a new bounded event bus.
    pub fn new(capacity: usize) -> Self {
        let cap = capacity.max(16);
        let (sender, _) = broadcast::channel(cap);
        Self {
            id: NEXT_BUS_ID.fetch_add(1, Ordering::Relaxed),
            sender,
        }
    }

    /// Publishes an event. Never blocks; drops silently if there are no active subscribers.
    pub fn emit(&self, event: AppEvent) {
        let _ = self.sender.send(event);
    }

    /// Creates a new receiver subscribed to subsequent events.
    pub fn subscribe(&self) -> broadcast::Receiver<AppEvent> {
        self.sender.subscribe()
    }

    /// Returns the number of currently active subscribers.
    pub fn subscriber_count(&self) -> usize {
        self.sender.receiver_count()
    }

    /// Returns the configured bounded capacity.
    pub fn capacity(&self) -> usize {
        self.sender.len()
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new(DEFAULT_EVENT_BUS_CAPACITY)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn event_bus_delivers_typed_event() {
        let bus = EventBus::new(16);
        let mut rx = bus.subscribe();
        bus.emit(AppEvent::RconStatusChanged {
            server_id: 7,
            connected: true,
        });
        let received = rx.recv().await.expect("should receive event");
        match received {
            AppEvent::RconStatusChanged {
                server_id,
                connected,
            } => {
                assert_eq!(server_id, 7);
                assert!(connected);
            }
            other => panic!("unexpected event: {:?}", other),
        }
    }

    #[tokio::test]
    async fn event_bus_is_bounded_and_reports_lag() {
        let bus = EventBus::new(16);
        let mut rx = bus.subscribe();
        for i in 0..40 {
            bus.emit(AppEvent::ServerCrashLoop { server_id: i });
        }
        let err = rx
            .recv()
            .await
            .expect_err("slow receiver should observe lag");
        assert!(matches!(err, broadcast::error::RecvError::Lagged(_)));
    }
}
