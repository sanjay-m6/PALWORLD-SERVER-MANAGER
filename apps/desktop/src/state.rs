//! Native application state replacing Zustand (`useAppStore.ts`).

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::Arc;

use iced::widget::image;
use psm_core::events::EventBus;
use psm_core::models::Server;
use psm_core::{redact::redact_sensitive_text, AppEvent};
use psm_services::ServiceHub;
use psm_theme::{AppearanceMode, ThemeConfig};

use crate::dashboard::DashboardState;
use crate::installations::InstallationsState;
use crate::navigation::Route;
use crate::server_wizard::WizardState;
use crate::shell::ShellState;
use crate::startup::LaunchContext;
use crate::windows::WindowRegistry;

const MAX_RECENT_EVENTS: usize = 50;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InitPhase {
    Initializing,
    Ready,
    Failed(String),
}

#[derive(Debug, Clone, Default)]
pub struct DatabaseStatus {
    pub connected: bool,
    pub path: Option<PathBuf>,
    pub journal_mode: Option<String>,
    pub foreign_keys_enabled: bool,
    pub last_init_ms: Option<u128>,
}

pub struct AppState {
    pub app_version: &'static str,
    pub safe_mode: bool,
    pub launch_context: LaunchContext,
    pub init_phase: InitPhase,
    pub db_status: DatabaseStatus,
    pub servers: Vec<Server>,
    pub selected_route: Route,
    pub theme: ThemeConfig,
    pub backdrop: Option<image::Handle>,
    pub recent_events: VecDeque<String>,
    pub shutdown_in_progress: bool,
    pub events: EventBus,
    pub hub: Option<Arc<ServiceHub>>,
    pub windows: WindowRegistry,
    pub shell: ShellState,
    pub dashboard: DashboardState,
    pub wizard: WizardState,
    pub installations: InstallationsState,
}

impl AppState {
    pub fn new(safe_mode: bool) -> Self {
        Self {
            app_version: env!("CARGO_PKG_VERSION"),
            safe_mode,
            launch_context: if safe_mode {
                LaunchContext::SafeMode
            } else {
                LaunchContext::FirstLaunch
            },
            init_phase: InitPhase::Initializing,
            db_status: DatabaseStatus::default(),
            servers: Vec::new(),
            selected_route: Route::Dashboard,
            theme: ThemeConfig {
                mode: if safe_mode {
                    AppearanceMode::DarkOpaqueFallback
                } else {
                    AppearanceMode::DarkGlass
                },
                safe_mode,
                ..ThemeConfig::default()
            },
            backdrop: None,
            recent_events: VecDeque::with_capacity(MAX_RECENT_EVENTS),
            shutdown_in_progress: false,
            events: EventBus::default(),
            hub: None,
            windows: WindowRegistry::default(),
            // Splash starts undecorated (`false`).
            shell: ShellState::new(safe_mode, false),
            dashboard: DashboardState::default(),
            wizard: WizardState::default(),
            installations: InstallationsState::new(),
        }
    }

    pub fn push_event_summary(&mut self, event: &AppEvent) {
        match event {
            AppEvent::ServerStatusChanged { server_id, status } => {
                if let Some(srv) = self.servers.iter_mut().find(|s| s.id == *server_id) {
                    srv.status = status.clone();
                }
            }
            AppEvent::ServerStarted {
                server_id,
                timestamp,
            } => {
                if let Some(srv) = self.servers.iter_mut().find(|s| s.id == *server_id) {
                    srv.status = psm_core::models::ServerStatus::Online;
                    srv.last_started = Some(timestamp.clone());
                }
            }
            AppEvent::ServerStopped { server_id, .. } => {
                if let Some(srv) = self.servers.iter_mut().find(|s| s.id == *server_id) {
                    srv.status = psm_core::models::ServerStatus::Stopped;
                }
            }
            AppEvent::ServerCrashed { server_id, .. } => {
                if let Some(srv) = self.servers.iter_mut().find(|s| s.id == *server_id) {
                    srv.status = psm_core::models::ServerStatus::Crashed;
                }
            }
            AppEvent::InstallationProgress(inst) => {
                if inst.is_installing {
                    self.dashboard
                        .active_installs
                        .insert(inst.server_id, inst.clone());
                } else {
                    self.dashboard.active_installs.remove(&inst.server_id);
                }
            }
            AppEvent::InstallationCompleted { server_id }
            | AppEvent::InstallationFailed { server_id, .. }
            | AppEvent::InstallationCancelled { server_id } => {
                self.dashboard.active_installs.remove(server_id);
            }
            AppEvent::BackupStarted { server_id } => {
                self.dashboard
                    .active_backups
                    .insert(*server_id, "Creating backup…".to_string());
            }
            AppEvent::BackupRestoreProgress { server_id, stage } => {
                self.dashboard
                    .active_backups
                    .insert(*server_id, stage.clone());
            }
            AppEvent::BackupCompleted { server_id, .. }
            | AppEvent::BackupFailed { server_id, .. } => {
                self.dashboard.active_backups.remove(server_id);
            }
            _ => {}
        }

        self.dashboard.activity.ingest(event, &self.servers);
        self.installations.ingest_event(event);

        let summary = redact_sensitive_text(&format!("{event:?}"));
        if self.recent_events.len() >= MAX_RECENT_EVENTS {
            self.recent_events.pop_front();
        }
        self.recent_events.push_back(summary);

        if let Some(toast) = self
            .shell
            .notifications
            .ingest_app_event(event, self.safe_mode)
        {
            self.shell
                .toasts
                .push(toast.tone, toast.title, toast.message);
        }
    }

    pub fn begin_retry(&mut self) {
        self.init_phase = InitPhase::Initializing;
        self.db_status.connected = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use psm_core::models::ServerStatus;

    #[test]
    fn initial_state_uses_cargo_version_and_empty_servers() {
        let state = AppState::new(true);
        assert_eq!(state.app_version, env!("CARGO_PKG_VERSION"));
        assert!(state.safe_mode);
        assert_eq!(state.init_phase, InitPhase::Initializing);
        assert!(state.servers.is_empty());
        assert!(!state.db_status.connected);
    }

    #[test]
    fn recent_events_buffer_is_bounded() {
        let mut state = AppState::new(false);
        for i in 0..120 {
            state.push_event_summary(&AppEvent::ServerStatusChanged {
                server_id: i,
                status: ServerStatus::Stopped,
            });
        }
        assert_eq!(state.recent_events.len(), MAX_RECENT_EVENTS);
    }

    #[test]
    fn navigation_tracks_implemented_vs_pending_phases() {
        assert!(Route::Dashboard.is_implemented());
        assert!(Route::Servers.is_implemented());
        assert!(Route::Installations.is_implemented());
        assert!(Route::Help.is_implemented());
        assert!(Route::About.is_implemented());
        assert!(!Route::Backups.is_implemented());
        assert_eq!(Route::Backups.target_phase(), Some(12));
        assert_eq!(Route::Scheduler.target_phase(), Some(13));
        assert_eq!(Route::Mods.target_phase(), Some(14));
        assert_eq!(Route::NetworkAndFirewall.target_phase(), Some(15));
        assert_eq!(Route::Discord.target_phase(), Some(16));
    }

    #[test]
    fn retry_resets_init_phase_and_connection_flag() {
        let mut state = AppState::new(false);
        state.init_phase = InitPhase::Failed("locked".to_string());
        state.db_status.connected = true;
        state.begin_retry();
        assert_eq!(state.init_phase, InitPhase::Initializing);
        assert!(!state.db_status.connected);
    }

    #[test]
    fn safe_mode_defaults_to_opaque_fallback() {
        let state = AppState::new(true);
        assert_eq!(state.theme.mode, AppearanceMode::DarkOpaqueFallback);
        assert_eq!(
            state.theme.material_capability(),
            psm_theme::MaterialCapability::Level4OpaqueFallback
        );
    }
}
