//! Bounded recent operational activity timeline backed strictly by real `AppEvent`s.

use std::collections::VecDeque;

use chrono::{DateTime, Local};
use psm_core::models::Server;
use psm_core::redact::redact_sensitive_text;
use psm_core::AppEvent;
use psm_theme::component_styles::notification::FeedbackTone;
use psm_ui::Icon;

use crate::dashboard::config::MAX_ACTIVITY_ENTRIES;
use crate::navigation::{Route, ServerSection};

#[derive(Debug, Clone)]
pub struct ActivityEntry {
    #[allow(dead_code)]
    pub id: u64,
    pub icon: Icon,
    pub tone: FeedbackTone,
    pub summary: String,
    pub server_name: Option<String>,
    pub timestamp: DateTime<Local>,
    pub route: Option<Route>,
}

#[derive(Debug, Default)]
pub struct ActivityTimeline {
    entries: VecDeque<ActivityEntry>,
    next_id: u64,
}

impl ActivityTimeline {
    pub fn entries(&self) -> impl Iterator<Item = &ActivityEntry> {
        self.entries.iter().rev()
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    #[cfg(test)]
    #[allow(dead_code)]
    pub fn push_synthetic(
        &mut self,
        icon: Icon,
        tone: FeedbackTone,
        summary: impl Into<String>,
        server_name: Option<String>,
        route: Option<Route>,
    ) {
        self.push_inner(icon, tone, summary.into(), server_name, route);
    }

    /// Directly pushes a real preview fixture entry under `dashboard-preview`.
    #[cfg(feature = "dashboard-preview")]
    pub fn push_preview(
        &mut self,
        icon: Icon,
        tone: FeedbackTone,
        summary: impl Into<String>,
        server_name: Option<String>,
        route: Option<Route>,
    ) {
        self.push_inner(icon, tone, summary.into(), server_name, route);
    }

    /// Records eligible operational events only (never logs, CPU ticks, or secrets).
    pub fn ingest(&mut self, event: &AppEvent, servers: &[Server]) {
        let name_of = |id: i64| -> Option<String> {
            servers.iter().find(|s| s.id == id).map(|s| s.name.clone())
        };
        let detail_route = |id: i64| -> Option<Route> {
            servers
                .iter()
                .any(|s| s.id == id)
                .then_some(Route::ServerDetail {
                    server_id: id,
                    section: ServerSection::Overview,
                })
        };

        let (icon, tone, summary, server_name, route) = match event {
            AppEvent::ServerStarted { server_id, .. } => (
                Icon::Play,
                FeedbackTone::Success,
                "Server started".to_string(),
                name_of(*server_id),
                detail_route(*server_id),
            ),
            AppEvent::ServerRegistered {
                server_id,
                name,
                branch,
            } => (
                Icon::Plus,
                FeedbackTone::Success,
                format!("Server registered ({branch}) — ready for installation"),
                Some(name.clone()),
                detail_route(*server_id),
            ),
            AppEvent::ServerImported {
                server_id,
                name,
                branch,
            } => (
                Icon::FolderOpen,
                FeedbackTone::Success,
                format!("Existing server imported ({branch}) — files preserved"),
                Some(name.clone()),
                detail_route(*server_id),
            ),
            AppEvent::RemoteServerRegistered {
                server_id,
                name,
                verified,
            } => (
                Icon::Network,
                if *verified {
                    FeedbackTone::Success
                } else {
                    FeedbackTone::Info
                },
                if *verified {
                    "Remote server registered (verified)".to_string()
                } else {
                    "Remote server registered (unverified)".to_string()
                },
                Some(name.clone()),
                detail_route(*server_id),
            ),
            AppEvent::ServerStopped {
                server_id, reason, ..
            } => {
                let msg = match reason {
                    Some(r) if !r.is_empty() => format!("Server stopped ({r})"),
                    _ => "Server stopped".to_string(),
                };
                (
                    Icon::Square,
                    FeedbackTone::Neutral,
                    msg,
                    name_of(*server_id),
                    detail_route(*server_id),
                )
            }
            AppEvent::ServerCrashed {
                server_id,
                exit_code,
                ..
            } => {
                let msg = match exit_code {
                    Some(code) => format!("Server crashed (exit {code})"),
                    None => "Server crashed".to_string(),
                };
                (
                    Icon::CircleX,
                    FeedbackTone::Danger,
                    msg,
                    name_of(*server_id),
                    detail_route(*server_id),
                )
            }
            AppEvent::ServerCrashLoop { server_id } => (
                Icon::AlertTriangle,
                FeedbackTone::Danger,
                "Crash loop detected".to_string(),
                name_of(*server_id),
                detail_route(*server_id),
            ),
            AppEvent::InstallationStarted { server_id, branch } => (
                Icon::Download,
                FeedbackTone::Info,
                format!("Installation started ({branch})"),
                name_of(*server_id),
                Some(Route::Installations),
            ),
            AppEvent::InstallationCompleted { server_id } => (
                Icon::Download,
                FeedbackTone::Success,
                "Installation completed".to_string(),
                name_of(*server_id),
                Some(Route::Installations),
            ),
            AppEvent::InstallationFailed { server_id, error } => (
                Icon::CircleX,
                FeedbackTone::Danger,
                format!("Installation failed: {error}"),
                name_of(*server_id),
                Some(Route::Installations),
            ),
            AppEvent::InstallationCancelled { server_id } => (
                Icon::AlertTriangle,
                FeedbackTone::Warning,
                "Installation cancelled".to_string(),
                name_of(*server_id),
                Some(Route::Installations),
            ),
            AppEvent::BackupCompleted { server_id, .. } => (
                Icon::Archive,
                FeedbackTone::Success,
                "Backup completed".to_string(),
                name_of(*server_id),
                detail_route(*server_id),
            ),
            AppEvent::BackupFailed { server_id, error } => (
                Icon::CircleX,
                FeedbackTone::Danger,
                format!("Backup failed: {error}"),
                name_of(*server_id),
                detail_route(*server_id),
            ),
            AppEvent::SchedulerTaskCompleted {
                server_id,
                task_type,
                success,
                ..
            } => (
                Icon::CalendarClock,
                if *success {
                    FeedbackTone::Success
                } else {
                    FeedbackTone::Warning
                },
                format!(
                    "Scheduled {task_type} {}",
                    if *success { "completed" } else { "failed" }
                ),
                name_of(*server_id),
                detail_route(*server_id),
            ),
            _ => return,
        };

        self.push_inner(icon, tone, summary, server_name, route);
    }

    fn push_inner(
        &mut self,
        icon: Icon,
        tone: FeedbackTone,
        raw_summary: String,
        server_name: Option<String>,
        route: Option<Route>,
    ) {
        let id = self.next_id;
        self.next_id += 1;
        if self.entries.len() >= MAX_ACTIVITY_ENTRIES {
            self.entries.pop_front();
        }
        self.entries.push_back(ActivityEntry {
            id,
            icon,
            tone,
            summary: redact_sensitive_text(&raw_summary),
            server_name,
            timestamp: Local::now(),
            route,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn activity_is_bounded_skips_noise_and_redacts_secrets() {
        let mut t = ActivityTimeline::default();
        t.ingest(
            &AppEvent::InstallationLog {
                server_id: 1,
                line: "downloading 12%".into(),
            },
            &[],
        );
        assert!(t.is_empty());

        for i in 0..20 {
            t.ingest(
                &AppEvent::BackupFailed {
                    server_id: i,
                    error: format!("api_key=Secret{i}"),
                },
                &[],
            );
        }
        assert_eq!(t.len(), MAX_ACTIVITY_ENTRIES);
        for e in t.entries() {
            assert!(!e.summary.contains("Secret"));
        }
    }
}
