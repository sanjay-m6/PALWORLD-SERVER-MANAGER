//! Bounded session notification center with severity filtering, deduplication,
//! secret redaction, and separate pinned critical error retention.

use std::collections::VecDeque;

use chrono::{DateTime, Local};
use psm_core::events::NotificationLevel;
use psm_core::redact::redact_sensitive_text;
use psm_core::AppEvent;
use psm_theme::component_styles::notification::FeedbackTone;

use crate::navigation::{Route, ServerSection};

/// Maximum retained non-critical session history entries.
pub const MAX_HISTORY_ENTRIES: usize = 200;
/// Maximum retained pinned critical errors.
pub const MAX_CRITICAL_ERRORS: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationSeverity {
    Info,
    Success,
    Warning,
    Error,
}

impl NotificationSeverity {
    #[allow(dead_code)]
    pub const fn label(self) -> &'static str {
        match self {
            NotificationSeverity::Info => "Info",
            NotificationSeverity::Success => "Success",
            NotificationSeverity::Warning => "Warning",
            NotificationSeverity::Error => "Error",
        }
    }

    pub const fn tone(self) -> FeedbackTone {
        match self {
            NotificationSeverity::Info => FeedbackTone::Info,
            NotificationSeverity::Success => FeedbackTone::Success,
            NotificationSeverity::Warning => FeedbackTone::Warning,
            NotificationSeverity::Error => FeedbackTone::Danger,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationCategory {
    Application,
    Server,
    Installation,
    Backup,
    Scheduler,
    Discord,
    #[allow(dead_code)]
    Network,
}

impl NotificationCategory {
    pub const fn label(self) -> &'static str {
        match self {
            NotificationCategory::Application => "Application",
            NotificationCategory::Server => "Server",
            NotificationCategory::Installation => "Installation",
            NotificationCategory::Backup => "Backup",
            NotificationCategory::Scheduler => "Scheduler",
            NotificationCategory::Discord => "Discord",
            NotificationCategory::Network => "Network",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NotificationFilter {
    #[default]
    All,
    Errors,
    Warnings,
    Info,
}

impl NotificationFilter {
    pub const ALL: &'static [NotificationFilter] = &[
        NotificationFilter::All,
        NotificationFilter::Errors,
        NotificationFilter::Warnings,
        NotificationFilter::Info,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            NotificationFilter::All => "All",
            NotificationFilter::Errors => "Errors",
            NotificationFilter::Warnings => "Warnings",
            NotificationFilter::Info => "Info",
        }
    }

    pub fn matches(self, severity: NotificationSeverity) -> bool {
        match self {
            NotificationFilter::All => true,
            NotificationFilter::Errors => severity == NotificationSeverity::Error,
            NotificationFilter::Warnings => severity == NotificationSeverity::Warning,
            NotificationFilter::Info => {
                matches!(
                    severity,
                    NotificationSeverity::Info | NotificationSeverity::Success
                )
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct NotificationEntry {
    pub id: u64,
    pub timestamp: DateTime<Local>,
    pub severity: NotificationSeverity,
    pub category: NotificationCategory,
    pub title: String,
    pub message: String,
    pub read: bool,
    #[allow(dead_code)]
    pub critical_pinned: bool,
    pub route: Option<Route>,
    #[allow(dead_code)]
    pub server_id: Option<i64>,
    pub dedup_key: Option<String>,
    pub repeat_count: u32,
}

/// Optional toast emission requested when a new notification is ingested.
#[derive(Debug, Clone)]
pub struct ToastEmit {
    pub tone: FeedbackTone,
    pub title: String,
    pub message: String,
}

#[derive(Debug)]
pub struct NotificationCenter {
    critical: VecDeque<NotificationEntry>,
    history: VecDeque<NotificationEntry>,
    next_id: u64,
    pub filter: NotificationFilter,
}

impl Default for NotificationCenter {
    fn default() -> Self {
        Self::new()
    }
}

impl NotificationCenter {
    pub fn new() -> Self {
        Self {
            critical: VecDeque::new(),
            history: VecDeque::new(),
            next_id: 1,
            filter: NotificationFilter::All,
        }
    }

    /// Inserts or deduplicates a notification entry, redacting sensitive content.
    /// Returns `(entry_id, is_new_or_toastworthy)`.
    #[allow(clippy::too_many_arguments)]
    pub fn push(
        &mut self,
        severity: NotificationSeverity,
        category: NotificationCategory,
        title: impl Into<String>,
        message: impl Into<String>,
        route: Option<Route>,
        server_id: Option<i64>,
        dedup_key: Option<String>,
        critical_pinned: bool,
    ) -> (u64, bool) {
        let safe_title = redact_sensitive_text(&title.into());
        let safe_msg = redact_sensitive_text(&message.into());
        let now = Local::now();

        if let Some(ref key) = dedup_key {
            let existing = if critical_pinned {
                self.critical
                    .iter_mut()
                    .find(|e| e.dedup_key.as_deref() == Some(key.as_str()))
            } else {
                self.history
                    .iter_mut()
                    .find(|e| e.dedup_key.as_deref() == Some(key.as_str()))
            };
            if let Some(entry) = existing {
                entry.repeat_count = entry.repeat_count.saturating_add(1);
                entry.timestamp = now;
                entry.message = safe_msg;
                entry.read = false;
                return (entry.id, false);
            }
        }

        let id = self.next_id;
        self.next_id += 1;
        let entry = NotificationEntry {
            id,
            timestamp: now,
            severity,
            category,
            title: safe_title,
            message: safe_msg,
            read: false,
            critical_pinned,
            route,
            server_id,
            dedup_key,
            repeat_count: 1,
        };

        if critical_pinned {
            if self.critical.len() >= MAX_CRITICAL_ERRORS {
                self.critical.pop_front();
            }
            self.critical.push_back(entry);
        } else {
            if self.history.len() >= MAX_HISTORY_ENTRIES {
                self.history.pop_front();
            }
            self.history.push_back(entry);
        }

        (id, true)
    }

    /// Maps real `AppEvent`s into session notifications. Skips noisy progress ticks.
    pub fn ingest_app_event(&mut self, event: &AppEvent, safe_mode: bool) -> Option<ToastEmit> {
        let (sev, cat, title, msg, route, sid, key, pinned, show_toast) = match event {
            AppEvent::ServerStarted { server_id, .. } => (
                NotificationSeverity::Success,
                NotificationCategory::Server,
                "Server started".to_string(),
                format!("Server #{server_id} reported started."),
                Some(Route::ServerDetail {
                    server_id: *server_id,
                    section: ServerSection::Overview,
                }),
                Some(*server_id),
                Some(format!("srv-started-{server_id}")),
                false,
                true,
            ),
            AppEvent::ServerRegistered {
                server_id,
                name,
                branch,
            } => (
                NotificationSeverity::Success,
                NotificationCategory::Server,
                "Server registered".to_string(),
                format!("\"{name}\" ({branch}) saved and ready for installation."),
                Some(Route::ServerDetail {
                    server_id: *server_id,
                    section: ServerSection::Overview,
                }),
                Some(*server_id),
                Some(format!("srv-reg-{server_id}")),
                false,
                true,
            ),
            AppEvent::ServerImported {
                server_id,
                name,
                branch,
            } => (
                NotificationSeverity::Success,
                NotificationCategory::Server,
                "Server imported".to_string(),
                format!("\"{name}\" ({branch}) imported read-only; files preserved."),
                Some(Route::ServerDetail {
                    server_id: *server_id,
                    section: ServerSection::Overview,
                }),
                Some(*server_id),
                Some(format!("srv-imp-{server_id}")),
                false,
                true,
            ),
            AppEvent::RemoteServerRegistered {
                server_id,
                name,
                verified,
            } => (
                if *verified {
                    NotificationSeverity::Success
                } else {
                    NotificationSeverity::Info
                },
                NotificationCategory::Server,
                "Remote server registered".to_string(),
                if *verified {
                    format!("\"{name}\" registered and verified via REST API.")
                } else {
                    format!("\"{name}\" registered as an unverified remote profile.")
                },
                Some(Route::ServerDetail {
                    server_id: *server_id,
                    section: ServerSection::Overview,
                }),
                Some(*server_id),
                Some(format!("srv-rem-{server_id}")),
                false,
                true,
            ),
            AppEvent::ServerStopped {
                server_id, reason, ..
            } => (
                NotificationSeverity::Info,
                NotificationCategory::Server,
                "Server stopped".to_string(),
                reason
                    .clone()
                    .unwrap_or_else(|| format!("Server #{server_id} stopped.")),
                Some(Route::ServerDetail {
                    server_id: *server_id,
                    section: ServerSection::Overview,
                }),
                Some(*server_id),
                Some(format!("srv-stopped-{server_id}")),
                false,
                false,
            ),
            AppEvent::ServerCrashed {
                server_id,
                reason,
                exit_code,
                ..
            } => (
                NotificationSeverity::Error,
                NotificationCategory::Server,
                format!("Server #{server_id} crashed"),
                reason.clone().unwrap_or_else(|| match exit_code {
                    Some(code) => format!("Exited unexpectedly with code {code}."),
                    None => "Exited unexpectedly.".to_string(),
                }),
                Some(Route::ServerDetail {
                    server_id: *server_id,
                    section: ServerSection::Overview,
                }),
                Some(*server_id),
                Some(format!("srv-crash-{server_id}")),
                true,
                true,
            ),
            AppEvent::ServerCrashLoop { server_id } => (
                NotificationSeverity::Error,
                NotificationCategory::Server,
                "Crash loop detected".to_string(),
                format!("Server #{server_id} restarted repeatedly and requires attention."),
                Some(Route::ServerDetail {
                    server_id: *server_id,
                    section: ServerSection::Overview,
                }),
                Some(*server_id),
                Some(format!("srv-loop-{server_id}")),
                true,
                true,
            ),
            AppEvent::InstallationCompleted { server_id } => (
                NotificationSeverity::Success,
                NotificationCategory::Installation,
                "Installation complete".to_string(),
                format!("Files updated for server #{server_id}."),
                Some(Route::Installations),
                Some(*server_id),
                Some(format!("inst-ok-{server_id}")),
                false,
                true,
            ),
            AppEvent::InstallationFailed { server_id, error } => (
                NotificationSeverity::Error,
                NotificationCategory::Installation,
                "Installation failed".to_string(),
                error.clone(),
                Some(Route::Installations),
                Some(*server_id),
                Some(format!("inst-err-{server_id}")),
                true,
                true,
            ),
            AppEvent::InstallationCancelled { server_id } => (
                NotificationSeverity::Warning,
                NotificationCategory::Installation,
                "Installation cancelled".to_string(),
                format!("Installation stopped cleanly for server #{server_id}. Partial files preserved."),
                Some(Route::Installations),
                Some(*server_id),
                Some(format!("inst-cancel-{server_id}")),
                false,
                true,
            ),
            AppEvent::BackupCompleted { server_id, .. } => (
                NotificationSeverity::Success,
                NotificationCategory::Backup,
                "Backup completed".to_string(),
                format!("Saved snapshot for server #{server_id}."),
                Some(Route::Backups),
                Some(*server_id),
                Some(format!("bak-ok-{server_id}")),
                false,
                true,
            ),
            AppEvent::BackupFailed { server_id, error } => (
                NotificationSeverity::Error,
                NotificationCategory::Backup,
                "Backup failed".to_string(),
                error.clone(),
                Some(Route::Backups),
                Some(*server_id),
                Some(format!("bak-err-{server_id}")),
                true,
                true,
            ),
            AppEvent::SchedulerTaskCompleted {
                task_id,
                server_id,
                task_type,
                success,
            } => (
                if *success {
                    NotificationSeverity::Success
                } else {
                    NotificationSeverity::Warning
                },
                NotificationCategory::Scheduler,
                format!("Scheduled task {task_type}"),
                if *success {
                    format!("Task #{task_id} completed for server #{server_id}.")
                } else {
                    format!("Task #{task_id} failed for server #{server_id}.")
                },
                Some(Route::Scheduler),
                Some(*server_id),
                Some(format!("sched-{task_id}")),
                false,
                !*success,
            ),
            AppEvent::DiscordStatusChanged { status } if !safe_mode => (
                NotificationSeverity::Info,
                NotificationCategory::Discord,
                "Discord status changed".to_string(),
                format!("Bot status: {status}"),
                Some(Route::Discord),
                None,
                Some("discord-status".to_string()),
                false,
                false,
            ),
            AppEvent::Notification {
                level,
                title,
                message,
                desktop,
            } => {
                let severity = match level {
                    NotificationLevel::Info => NotificationSeverity::Info,
                    NotificationLevel::Success => NotificationSeverity::Success,
                    NotificationLevel::Warning => NotificationSeverity::Warning,
                    NotificationLevel::Error => NotificationSeverity::Error,
                };
                // Avoid emitting both an in-app toast and a native OS notification for the same event.
                let toast = !*desktop && !safe_mode;
                (
                    severity,
                    NotificationCategory::Application,
                    title.clone(),
                    message.clone(),
                    None,
                    None,
                    Some(format!("notif-{title}-{message}")),
                    severity == NotificationSeverity::Error,
                    toast,
                )
            }
            AppEvent::ApplicationError { context, message } => (
                NotificationSeverity::Error,
                NotificationCategory::Application,
                context.clone(),
                message.clone(),
                Some(Route::Dashboard),
                None,
                Some(format!("app-err-{context}")),
                true,
                true,
            ),
            // Deliberately ignore high-frequency progress/log/metric events.
            _ => return None,
        };

        let (_, emit) = self.push(
            sev,
            cat,
            title.clone(),
            msg.clone(),
            route,
            sid,
            key,
            pinned,
        );
        if emit && show_toast {
            Some(ToastEmit {
                tone: sev.tone(),
                title: redact_sensitive_text(&title),
                message: redact_sensitive_text(&msg),
            })
        } else {
            None
        }
    }

    pub fn unread_count(&self) -> usize {
        self.critical.iter().filter(|e| !e.read).count()
            + self.history.iter().filter(|e| !e.read).count()
    }

    pub fn has_unread_critical(&self) -> bool {
        self.critical.iter().any(|e| !e.read)
    }

    pub fn critical_entries(&self) -> impl DoubleEndedIterator<Item = &NotificationEntry> {
        self.critical.iter()
    }

    pub fn filtered_history(&self) -> Vec<&NotificationEntry> {
        self.history
            .iter()
            .rev()
            .filter(|e| self.filter.matches(e.severity))
            .collect()
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn history_len(&self) -> usize {
        self.history.len()
    }

    pub fn critical_len(&self) -> usize {
        self.critical.len()
    }

    pub fn find_route(&self, id: u64) -> Option<Route> {
        self.critical
            .iter()
            .chain(self.history.iter())
            .find(|e| e.id == id)
            .and_then(|e| e.route)
    }

    pub fn mark_read(&mut self, id: u64) {
        if let Some(entry) = self
            .critical
            .iter_mut()
            .chain(self.history.iter_mut())
            .find(|e| e.id == id)
        {
            entry.read = true;
        }
    }

    pub fn mark_all_read(&mut self) {
        for e in self.critical.iter_mut().chain(self.history.iter_mut()) {
            e.read = true;
        }
    }

    pub fn dismiss(&mut self, id: u64) {
        self.critical.retain(|e| e.id != id);
        self.history.retain(|e| e.id != id);
    }

    /// Clears disposable non-critical history while preserving active critical errors.
    pub fn clear_eligible(&mut self) {
        self.history.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deduplicates_and_redacts_secrets_and_preserves_critical() {
        let mut nc = NotificationCenter::new();
        let (id1, new1) = nc.push(
            NotificationSeverity::Error,
            NotificationCategory::Discord,
            "Webhook failed",
            "https://discord.com/api/webhooks/11/SecretToken99 failed",
            None,
            None,
            Some("wh-err".into()),
            true,
        );
        let (id2, new2) = nc.push(
            NotificationSeverity::Error,
            NotificationCategory::Discord,
            "Webhook failed",
            "admin_password=hunter2 retry failed",
            None,
            None,
            Some("wh-err".into()),
            true,
        );
        assert!(new1);
        assert!(!new2);
        assert_eq!(id1, id2);
        let entry = nc.critical_entries().next().unwrap();
        assert_eq!(entry.repeat_count, 2);
        assert!(!entry.message.contains("SecretToken99"));
        assert!(!entry.message.contains("hunter2"));

        for i in 0..(MAX_HISTORY_ENTRIES + 50) {
            nc.push(
                NotificationSeverity::Info,
                NotificationCategory::Application,
                format!("Info {i}"),
                "ok",
                None,
                None,
                None,
                false,
            );
        }
        assert_eq!(nc.history_len(), MAX_HISTORY_ENTRIES);
        nc.clear_eligible();
        assert_eq!(nc.history_len(), 0);
        assert_eq!(nc.critical_len(), 1, "critical error must survive clear");
    }

    #[test]
    fn skips_progress_events_and_respects_safe_mode_discord() {
        let mut nc = NotificationCenter::new();
        let t = nc.ingest_app_event(
            &AppEvent::InstallationLog {
                server_id: 1,
                line: "downloading...".into(),
            },
            false,
        );
        assert!(t.is_none());
        assert_eq!(nc.history_len(), 0);

        let d = nc.ingest_app_event(
            &AppEvent::DiscordStatusChanged {
                status: "connected".into(),
            },
            true,
        );
        assert!(d.is_none());
        assert_eq!(nc.history_len(), 0);
    }

    #[test]
    fn desktop_notification_does_not_emit_duplicate_toast() {
        let mut nc = NotificationCenter::new();
        let toast = nc.ingest_app_event(
            &AppEvent::Notification {
                level: NotificationLevel::Info,
                title: "Ready".into(),
                message: "Update check finished".into(),
                desktop: true,
            },
            false,
        );
        assert!(toast.is_none());
        assert_eq!(nc.history_len(), 1);
    }
}
