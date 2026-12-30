//! Desktop notification trait (native OS toast integration scheduled for Phase 4/17).

use psm_core::NotificationLevel;

/// Platform notification sink; logs safely in Phase 1 until native toasts are wired.
pub trait DesktopNotifier: Send + Sync {
    fn notify(&self, level: NotificationLevel, title: &str, body: &str);
}

#[derive(Debug, Default, Clone, Copy)]
pub struct LoggingNotifier;

impl DesktopNotifier for LoggingNotifier {
    fn notify(&self, level: NotificationLevel, title: &str, body: &str) {
        tracing::info!(?level, title, body, "Desktop notification queued");
    }
}
