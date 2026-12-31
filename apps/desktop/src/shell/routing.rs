//! Bounded navigation history, server-context validation, breadcrumbs, and unsaved-changes guard.

use std::collections::VecDeque;

use psm_core::models::Server;

use crate::navigation::Route;

/// Hard upper bound for back/forward history entries.
pub const MAX_HISTORY_ENTRIES: usize = 64;

/// Single clickable breadcrumb segment rendered in the global toolbar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BreadcrumbSegment {
    pub label: String,
    pub full_label: String,
    pub target: Option<Route>,
    pub collapsed_ellipsis: bool,
}

/// Future-compatible guard checked before navigating away from a dirty screen.
#[derive(Debug, Clone, Default)]
pub struct UnsavedChangesGuard {
    dirty_reason: Option<String>,
}

impl UnsavedChangesGuard {
    #[allow(dead_code)]
    pub fn mark_dirty(&mut self, reason: impl Into<String>) {
        self.dirty_reason = Some(reason.into());
    }

    #[allow(dead_code)]
    pub fn clear(&mut self) {
        self.dirty_reason = None;
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty_reason.is_some()
    }

    #[allow(dead_code)]
    pub fn reason(&self) -> Option<&str> {
        self.dirty_reason.as_deref()
    }
}

/// Bounded back/forward route stack suppressing consecutive duplicates.
#[derive(Debug, Clone)]
pub struct NavigationHistory {
    back: VecDeque<Route>,
    current: Route,
    forward: Vec<Route>,
    pub guard: UnsavedChangesGuard,
}

impl Default for NavigationHistory {
    fn default() -> Self {
        Self::new(Route::Dashboard)
    }
}

impl NavigationHistory {
    pub fn new(initial: Route) -> Self {
        Self {
            back: VecDeque::new(),
            current: initial,
            forward: Vec::new(),
            guard: UnsavedChangesGuard::default(),
        }
    }

    pub fn current(&self) -> Route {
        self.current
    }

    pub fn can_go_back(&self) -> bool {
        !self.back.is_empty()
    }

    pub fn can_go_forward(&self) -> bool {
        !self.forward.is_empty()
    }

    #[cfg(test)]
    pub fn back_len(&self) -> usize {
        self.back.len()
    }

    /// Navigates to `target`, validating server context against `servers`.
    /// Returns `Some(fallback_notice)` if a missing server forced redirection to `Route::Servers`.
    pub fn navigate(&mut self, target: Route, servers: &[Server]) -> Option<String> {
        if self.guard.is_dirty() {
            return Some("Unsaved changes must be resolved before leaving this page.".to_string());
        }
        let (resolved, notice) = validate_route(target, servers);
        if resolved == self.current {
            return notice;
        }
        self.forward.clear();
        if self.back.back().copied() != Some(self.current) {
            if self.back.len() >= MAX_HISTORY_ENTRIES {
                self.back.pop_front();
            }
            self.back.push_back(self.current);
        }
        self.current = resolved;
        notice
    }

    /// Replaces the current route without adding a history entry (e.g. startup restore).
    pub fn replace(&mut self, target: Route, servers: &[Server]) -> Option<String> {
        let (resolved, notice) = validate_route(target, servers);
        self.current = resolved;
        notice
    }

    pub fn go_back(&mut self, servers: &[Server]) -> Option<String> {
        if self.guard.is_dirty() {
            return Some("Unsaved changes must be resolved before leaving this page.".to_string());
        }
        let prev = self.back.pop_back()?;
        let (resolved, notice) = validate_route(prev, servers);
        self.forward.push(self.current);
        if self.forward.len() > MAX_HISTORY_ENTRIES {
            self.forward.remove(0);
        }
        self.current = resolved;
        notice
    }

    pub fn go_forward(&mut self, servers: &[Server]) -> Option<String> {
        if self.guard.is_dirty() {
            return Some("Unsaved changes must be resolved before leaving this page.".to_string());
        }
        let next = self.forward.pop()?;
        let (resolved, notice) = validate_route(next, servers);
        if self.back.len() >= MAX_HISTORY_ENTRIES {
            self.back.pop_front();
        }
        self.back.push_back(self.current);
        self.current = resolved;
        notice
    }

    /// Prunes or redirects any route referencing a server that is no longer present.
    pub fn reconcile_servers(&mut self, servers: &[Server]) -> Option<String> {
        self.back.retain(|r| match r.server_id() {
            Some(id) => servers.iter().any(|s| s.id == id),
            None => true,
        });
        self.forward.retain(|r| match r.server_id() {
            Some(id) => servers.iter().any(|s| s.id == id),
            None => true,
        });
        if let Some(id) = self.current.server_id() {
            if !servers.iter().any(|s| s.id == id) {
                self.current = Route::Servers;
                return Some(
                    "The selected server is no longer available. Returned to Servers.".to_string(),
                );
            }
        }
        None
    }
}

/// Validates server-scoped routes against real inventory; falls back safely when missing.
pub fn validate_route(route: Route, servers: &[Server]) -> (Route, Option<String>) {
    match route {
        Route::ServerDetail { server_id, .. } => {
            if servers.iter().any(|s| s.id == server_id) {
                (route, None)
            } else {
                (
                    Route::Servers,
                    Some("Requested server was not found. Returned to Servers.".to_string()),
                )
            }
        }
        other => (other, None),
    }
}

/// Builds toolbar breadcrumbs with long-name truncation and compact intermediate collapse.
pub fn build_breadcrumbs(
    route: Route,
    servers: &[Server],
    compact: bool,
) -> Vec<BreadcrumbSegment> {
    let desc = route.descriptor();
    let max_label_chars = if compact { 18 } else { 32 };

    match route {
        Route::ServerDetail { server_id, section } => {
            let server_name = servers
                .iter()
                .find(|s| s.id == server_id)
                .map(|s| s.name.as_str())
                .unwrap_or("Server");
            let server_truncated = truncate_label(server_name, max_label_chars);
            if compact {
                vec![
                    BreadcrumbSegment {
                        label: "...".to_string(),
                        full_label: "Servers".to_string(),
                        target: Some(Route::Servers),
                        collapsed_ellipsis: true,
                    },
                    BreadcrumbSegment {
                        label: server_truncated,
                        full_label: server_name.to_string(),
                        target: Some(Route::ServerDetail {
                            server_id,
                            section: crate::navigation::ServerSection::Overview,
                        }),
                        collapsed_ellipsis: false,
                    },
                    BreadcrumbSegment {
                        label: section.label().to_string(),
                        full_label: section.label().to_string(),
                        target: None,
                        collapsed_ellipsis: false,
                    },
                ]
            } else {
                vec![
                    BreadcrumbSegment {
                        label: "Servers".to_string(),
                        full_label: "Servers".to_string(),
                        target: Some(Route::Servers),
                        collapsed_ellipsis: false,
                    },
                    BreadcrumbSegment {
                        label: server_truncated,
                        full_label: server_name.to_string(),
                        target: Some(Route::ServerDetail {
                            server_id,
                            section: crate::navigation::ServerSection::Overview,
                        }),
                        collapsed_ellipsis: false,
                    },
                    BreadcrumbSegment {
                        label: section.label().to_string(),
                        full_label: section.label().to_string(),
                        target: None,
                        collapsed_ellipsis: false,
                    },
                ]
            }
        }
        other => {
            let root_target = match desc.breadcrumb_root {
                "Workspace" => (other != Route::Dashboard).then_some(Route::Dashboard),
                _ => None,
            };
            vec![
                BreadcrumbSegment {
                    label: desc.breadcrumb_root.to_string(),
                    full_label: desc.breadcrumb_root.to_string(),
                    target: root_target,
                    collapsed_ellipsis: false,
                },
                BreadcrumbSegment {
                    label: desc.label.to_string(),
                    full_label: desc.label.to_string(),
                    target: None,
                    collapsed_ellipsis: false,
                },
            ]
        }
    }
}

pub fn truncate_label(input: &str, max_chars: usize) -> String {
    let mut chars = input.chars();
    let collected: String = chars.by_ref().take(max_label_limit(max_chars)).collect();
    if chars.next().is_some() {
        format!("{}…", collected.trim_end())
    } else {
        input.to_string()
    }
}

const fn max_label_limit(max_chars: usize) -> usize {
    if max_chars < 6 {
        6
    } else {
        max_chars
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::navigation::ServerSection;
    use psm_core::models::{RconConfig, RestApiConfig, ServerPorts, ServerStatus};
    use std::path::PathBuf;

    fn sample_server(id: i64, name: &str) -> Server {
        Server {
            id,
            name: name.to_string(),
            description: String::new(),
            install_path: PathBuf::from(format!("C:/servers/{id}")),
            save_path: String::new(),
            status: ServerStatus::Stopped,
            ports: ServerPorts {
                game_port: 8211,
                query_port: 27015,
                rcon_port: 25575,
                rest_api_port: 8212,
            },
            rcon_config: RconConfig {
                enabled: false,
                password: String::new(),
            },
            rest_api_config: RestApiConfig {
                enabled: false,
                port: 8212,
            },
            max_players: 32,
            admin_password: String::new(),
            server_password: None,
            is_public: false,
            preset: "balanced".to_string(),
            startup_args: None,
            crossplay_platforms: String::new(),
            auto_start: false,
            auto_restart_schedule: None,
            created_at: String::new(),
            last_started: None,
            config_json: "{}".to_string(),
            branch: "public".to_string(),
            host: "127.0.0.1".to_string(),
            is_remote: false,
            auto_restart: false,
            run_as_admin: false,
            optimize_ram: false,
        }
    }

    #[test]
    fn suppresses_duplicates_and_bounds_history() {
        let mut h = NavigationHistory::new(Route::Dashboard);
        h.navigate(Route::Dashboard, &[]);
        assert!(!h.can_go_back());

        for i in 0..(MAX_HISTORY_ENTRIES + 20) {
            let r = if i % 2 == 0 {
                Route::Servers
            } else {
                Route::Help
            };
            h.navigate(r, &[]);
        }
        assert!(h.back_len() <= MAX_HISTORY_ENTRIES);
        assert!(h.go_back(&[]).is_none());
        assert!(h.can_go_forward());
        h.navigate(Route::About, &[]);
        assert!(!h.can_go_forward(), "new navigation clears forward history");
    }

    #[test]
    fn validates_and_falls_back_when_server_is_removed() {
        let servers = vec![sample_server(1, "Alpha")];
        let mut h = NavigationHistory::new(Route::Dashboard);
        assert!(h
            .navigate(
                Route::ServerDetail {
                    server_id: 999,
                    section: ServerSection::Overview
                },
                &servers
            )
            .is_some());
        assert_eq!(h.current(), Route::Servers);

        h.navigate(
            Route::ServerDetail {
                server_id: 1,
                section: ServerSection::Configuration,
            },
            &servers,
        );
        assert!(matches!(
            h.current(),
            Route::ServerDetail { server_id: 1, .. }
        ));
        let notice = h.reconcile_servers(&[]);
        assert!(notice.is_some());
        assert_eq!(h.current(), Route::Servers);
    }

    #[test]
    fn builds_and_collapses_breadcrumbs_for_long_server_names() {
        let long_name = "Ultra Long Dedicated Community Survival Cluster #1";
        let servers = vec![sample_server(7, long_name)];
        let route = Route::ServerDetail {
            server_id: 7,
            section: ServerSection::Configuration,
        };
        let wide = build_breadcrumbs(route, &servers, false);
        assert_eq!(wide.len(), 3);
        assert_eq!(wide[0].label, "Servers");
        assert!(wide[1].label.ends_with('…'));
        assert_eq!(wide[1].full_label, long_name);
        assert_eq!(wide[2].target, None);

        let compact = build_breadcrumbs(route, &servers, true);
        assert!(compact[0].collapsed_ellipsis);
    }
}
