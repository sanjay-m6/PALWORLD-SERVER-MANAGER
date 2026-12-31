//! Dashboard message handler driving real `ServiceHub` snapshots, quick actions,
//! confirmation dialogs, preferences persistence, and EventBus health alerts.

use std::time::Instant;

use iced::{clipboard, Task};
use psm_core::events::NotificationLevel;
use psm_core::AppEvent;
use psm_services::process_manager::StopReason;
use psm_services::server_service;

use crate::dashboard::actions::{ConfirmServerDialog, PendingServerAction};
use crate::dashboard::message::DashboardMessage;
use crate::dashboard::metrics::{format_connection_address, HostMetricsSnapshot, MetricFreshness};
use crate::dashboard::preferences::{spawn_save_preferences, DashboardPreferences};
use crate::message::Message;
use crate::navigation::{Route, ServerSection};
use crate::shell::ShellMessage;
use crate::state::AppState;

/// Requests one immediate bounded monitoring pass when entering or restoring the Dashboard.
pub fn schedule_immediate_refresh(
    state: &mut AppState,
    force_all: bool,
    now: Instant,
) -> Task<Message> {
    let mut tasks = Vec::new();
    if let Some(t) = spawn_host_and_process_poll(state) {
        tasks.push(t);
    }
    if let Some(t) = spawn_reconcile_poll(state, now, force_all) {
        tasks.push(t);
    }
    if let Some(t) = spawn_disk_poll(state, now, force_all) {
        tasks.push(t);
    }
    if !state.dashboard.artwork_requested && !state.safe_mode {
        state.dashboard.artwork_requested = true;
        tasks.push(Task::perform(
            async {
                tokio::task::spawn_blocking(|| {
                    let _ = psm_ui::assets::cached_server_card_artwork(0);
                })
                .await
                .ok();
            },
            |_| Message::Dashboard(DashboardMessage::CardArtworkReady),
        ));
    }
    Task::batch(tasks)
}

pub fn handle_dashboard_message(
    state: &mut AppState,
    msg: DashboardMessage,
    now: Instant,
) -> Task<Message> {
    match msg {
        DashboardMessage::HostPollTick => {
            spawn_host_and_process_poll(state).unwrap_or_else(Task::none)
        }
        DashboardMessage::ReconcileTick => {
            spawn_reconcile_poll(state, now, false).unwrap_or_else(Task::none)
        }
        DashboardMessage::DiskPollTick => {
            spawn_disk_poll(state, now, false).unwrap_or_else(Task::none)
        }
        DashboardMessage::ManualRefresh => schedule_immediate_refresh(state, true, now),
        DashboardMessage::CardArtworkReady => {
            state.dashboard.artwork_ready = true;
            Task::none()
        }
        DashboardMessage::HostMetricsLoaded { request_id, result } => {
            if !state.dashboard.refresh.accept_host(request_id) {
                return Task::none();
            }
            match result {
                Ok((host, proc_map)) => {
                    let snap = HostMetricsSnapshot {
                        cpu_name: host.info.cpu_name,
                        cpu_cores: host.info.cpu_cores,
                        cpu_usage_pct: host.info.cpu_usage,
                        total_memory_mib: host.info.total_memory_mb,
                        used_memory_mib: host.info.used_memory_mb,
                        available_memory_mib: host.info.available_memory_mb,
                        host_uptime_seconds: host.host_uptime_seconds,
                        sampled_at: now,
                    };
                    let mem_pct = snap.memory_used_pct();
                    state
                        .dashboard
                        .history
                        .push_host(snap.cpu_usage_pct, mem_pct, now);
                    state.dashboard.host_failed = None;

                    for srv in &state.servers {
                        let entry = state.dashboard.server_metrics.entry(srv.id).or_default();
                        if srv.is_remote {
                            entry.freshness = MetricFreshness::Unsupported;
                            entry.pid = None;
                            entry.cpu_usage_pct = None;
                            entry.memory_mib = None;
                            entry.uptime_seconds = None;
                        } else if let Some(ps) = proc_map.get(&srv.id) {
                            entry.pid = Some(ps.pid);
                            entry.cpu_usage_pct = Some(ps.cpu_usage);
                            entry.memory_mib = Some(ps.memory_mb);
                            entry.uptime_seconds = Some(ps.uptime_seconds);
                            entry.freshness = MetricFreshness::Fresh;
                            entry.last_sampled = Some(now);
                        } else {
                            entry.pid = None;
                            entry.cpu_usage_pct = None;
                            entry.memory_mib = None;
                            entry.uptime_seconds = None;
                            entry.freshness = MetricFreshness::Fresh;
                            entry.last_sampled = Some(now);
                        }
                    }

                    let min_disk = state.dashboard.min_disk_free();
                    let warnings = state.dashboard.health.evaluate_host(
                        &snap,
                        MetricFreshness::Fresh,
                        min_disk,
                        now,
                    );
                    for w in warnings {
                        let level = match w.state {
                            crate::dashboard::health::HealthState::Critical => {
                                NotificationLevel::Error
                            }
                            crate::dashboard::health::HealthState::Attention => {
                                NotificationLevel::Warning
                            }
                            _ => NotificationLevel::Success,
                        };
                        state.events.emit(AppEvent::Notification {
                            level,
                            title: w.title,
                            message: w.reason,
                            desktop: false,
                        });
                    }
                    state.dashboard.host_snapshot = Some(snap);
                }
                Err(err) => {
                    state.dashboard.host_failed = Some(err);
                    state.dashboard.history.push_gap(now);
                }
            }
            Task::none()
        }
        DashboardMessage::ServersReconciled { request_id, result } => {
            if !state.dashboard.refresh.accept_reconcile(request_id) {
                return Task::none();
            }
            match result {
                Ok(servers) => {
                    state.servers = servers;
                    state.dashboard.prune_removed_servers(&state.servers);
                    state.shell.history.reconcile_servers(&state.servers);
                }
                Err(err) => {
                    state.dashboard.banner =
                        Some((format!("Unable to refresh server list: {err}"), true));
                }
            }
            Task::none()
        }
        DashboardMessage::DiskSpaceLoaded { request_id, result } => {
            if !state.dashboard.refresh.accept_disk(request_id) {
                return Task::none();
            }
            if let Ok(volumes) = result {
                for vol in volumes {
                    let entry = state
                        .dashboard
                        .server_metrics
                        .entry(vol.server_id)
                        .or_default();
                    entry.disk_available_bytes = Some(vol.available_bytes);
                    entry.disk_total_bytes = Some(vol.total_bytes);
                }
            }
            Task::none()
        }
        DashboardMessage::SearchChanged(q) => {
            state.dashboard.search_query = q;
            state.dashboard.list_page = 0;
            Task::none()
        }
        DashboardMessage::ClearSearch => {
            state.dashboard.search_query.clear();
            state.dashboard.list_page = 0;
            Task::none()
        }
        DashboardMessage::SetFilter(f) => {
            state.dashboard.filter = f;
            state.dashboard.list_page = 0;
            Task::none()
        }
        DashboardMessage::ResetFilters => {
            state.dashboard.search_query.clear();
            state.dashboard.filter = crate::dashboard::filters::ServerFilter::All;
            state.dashboard.list_page = 0;
            Task::none()
        }
        DashboardMessage::SetSort(sort) => {
            if state.dashboard.sort == sort {
                state.dashboard.sort_desc = !state.dashboard.sort_desc;
            } else {
                state.dashboard.sort = sort;
                state.dashboard.sort_desc = false;
            }
            state.dashboard.prefs.default_sort = sort;
            mark_prefs_dirty(state, now);
            Task::none()
        }
        DashboardMessage::SetLayout(layout) => {
            state.dashboard.prefs.layout = layout;
            mark_prefs_dirty(state, now);
            Task::none()
        }
        DashboardMessage::SetChartRange(range) => {
            state.dashboard.prefs.chart_range = range;
            mark_prefs_dirty(state, now);
            Task::none()
        }
        DashboardMessage::ToggleFavorite(id) => {
            if !state.dashboard.prefs.favorites.remove(&id) {
                state.dashboard.prefs.favorites.insert(id);
            }
            mark_prefs_dirty(state, now);
            Task::none()
        }
        DashboardMessage::ListPageChanged(page) => {
            state.dashboard.list_page = page;
            Task::none()
        }
        DashboardMessage::TogglePreferences => {
            state.dashboard.preferences_open = !state.dashboard.preferences_open;
            state.dashboard.context_menu_server_id = None;
            Task::none()
        }
        DashboardMessage::SetDensity(density) => {
            state.dashboard.prefs.density = density;
            mark_prefs_dirty(state, now);
            Task::none()
        }
        DashboardMessage::ToggleShowCharts => {
            state.dashboard.prefs.show_charts = !state.dashboard.prefs.show_charts;
            mark_prefs_dirty(state, now);
            Task::none()
        }
        DashboardMessage::ToggleShowActivity => {
            state.dashboard.prefs.show_activity = !state.dashboard.prefs.show_activity;
            mark_prefs_dirty(state, now);
            Task::none()
        }
        DashboardMessage::ToggleShowOperations => {
            state.dashboard.prefs.show_operations = !state.dashboard.prefs.show_operations;
            mark_prefs_dirty(state, now);
            Task::none()
        }
        DashboardMessage::ResetPreferences => {
            state.dashboard.prefs = DashboardPreferences::default();
            state.dashboard.sort = state.dashboard.prefs.default_sort;
            state.dashboard.sort_desc = false;
            mark_prefs_dirty(state, now);
            Task::none()
        }
        DashboardMessage::PersistPrefsTick => {
            if !state.safe_mode && state.dashboard.prefs_debounce_ready(now) {
                state.dashboard.prefs_dirty_since = None;
                if let Some(ref hub) = state.hub {
                    spawn_save_preferences(hub.db.clone(), state.dashboard.prefs.clone());
                }
            }
            Task::none()
        }
        DashboardMessage::RequestStart(server_id) => {
            state.dashboard.context_menu_server_id = None;
            let Some(server) = state.servers.iter().find(|s| s.id == server_id).cloned() else {
                return Task::none();
            };
            let installing = state
                .dashboard
                .active_installs
                .get(&server_id)
                .is_some_and(|i| i.is_installing);
            if let Err(err) = state.dashboard.pending_actions.try_begin(
                &server,
                PendingServerAction::Starting,
                installing,
            ) {
                state.dashboard.banner = Some((err.to_string(), true));
                return Task::none();
            }
            let Some(hub) = state.hub.clone() else {
                state.dashboard.pending_actions.finish(server_id);
                return Task::none();
            };
            Task::perform(
                async move {
                    let ctx = hub.ctx.clone();
                    hub.lifecycle.start(&ctx, &hub, server_id).await
                },
                move |result| {
                    Message::Dashboard(DashboardMessage::LifecycleFinished {
                        server_id,
                        action_label: "start",
                        result,
                    })
                },
            )
        }
        DashboardMessage::RequestStopConfirm(server_id) => {
            state.dashboard.context_menu_server_id = None;
            if let Some(srv) = state.servers.iter().find(|s| s.id == server_id) {
                let players = state
                    .dashboard
                    .server_metrics
                    .get(&server_id)
                    .and_then(|m| m.players_online);
                state.dashboard.confirm_dialog = Some(ConfirmServerDialog::Stop {
                    server_id,
                    server_name: srv.name.clone(),
                    known_players: players,
                });
            }
            Task::none()
        }
        DashboardMessage::RequestRestartConfirm(server_id) => {
            state.dashboard.context_menu_server_id = None;
            if let Some(srv) = state.servers.iter().find(|s| s.id == server_id) {
                let players = state
                    .dashboard
                    .server_metrics
                    .get(&server_id)
                    .and_then(|m| m.players_online);
                state.dashboard.confirm_dialog = Some(ConfirmServerDialog::Restart {
                    server_id,
                    server_name: srv.name.clone(),
                    known_players: players,
                });
            }
            Task::none()
        }
        DashboardMessage::CancelConfirmDialog => {
            state.dashboard.confirm_dialog = None;
            Task::none()
        }
        DashboardMessage::ConfirmDialogProceed => {
            let Some(dialog) = state.dashboard.confirm_dialog.take() else {
                return Task::none();
            };
            let (server_id, action, is_restart) = match dialog {
                ConfirmServerDialog::Stop { server_id, .. } => {
                    (server_id, PendingServerAction::Stopping, false)
                }
                ConfirmServerDialog::Restart { server_id, .. } => {
                    (server_id, PendingServerAction::Restarting, true)
                }
            };
            let Some(server) = state.servers.iter().find(|s| s.id == server_id).cloned() else {
                return Task::none();
            };
            let installing = state
                .dashboard
                .active_installs
                .get(&server_id)
                .is_some_and(|i| i.is_installing);
            if let Err(err) = state
                .dashboard
                .pending_actions
                .try_begin(&server, action, installing)
            {
                state.dashboard.banner = Some((err.to_string(), true));
                return Task::none();
            }
            let Some(hub) = state.hub.clone() else {
                state.dashboard.pending_actions.finish(server_id);
                return Task::none();
            };
            Task::perform(
                async move {
                    let ctx = hub.ctx.clone();
                    if is_restart {
                        hub.lifecycle
                            .restart(&ctx, &hub, server_id, StopReason::UserAction)
                            .await
                    } else {
                        hub.lifecycle
                            .stop(&ctx, &hub, server_id, StopReason::UserAction, false)
                            .await
                    }
                },
                move |result| {
                    Message::Dashboard(DashboardMessage::LifecycleFinished {
                        server_id,
                        action_label: if is_restart { "restart" } else { "stop" },
                        result,
                    })
                },
            )
        }
        DashboardMessage::RefreshSingleServer(server_id) => {
            state.dashboard.context_menu_server_id = None;
            let Some(server) = state.servers.iter().find(|s| s.id == server_id).cloned() else {
                return Task::none();
            };
            if state
                .dashboard
                .pending_actions
                .try_begin(&server, PendingServerAction::Refreshing, false)
                .is_err()
            {
                return Task::none();
            }
            let Some(hub) = state.hub.clone() else {
                state.dashboard.pending_actions.finish(server_id);
                return Task::none();
            };
            Task::perform(
                async move { server_service::get_servers(&hub).await },
                move |result| {
                    Message::Dashboard(DashboardMessage::SingleServerRefreshed {
                        server_id,
                        result,
                    })
                },
            )
        }
        DashboardMessage::SingleServerRefreshed { server_id, result } => {
            state.dashboard.pending_actions.finish(server_id);
            match result {
                Ok(servers) => {
                    state.servers = servers;
                    state.dashboard.prune_removed_servers(&state.servers);
                }
                Err(err) => {
                    state.dashboard.banner = Some((format!("Status refresh failed: {err}"), true));
                }
            }
            Task::none()
        }
        DashboardMessage::LifecycleFinished {
            server_id,
            action_label,
            result,
        } => {
            state.dashboard.pending_actions.finish(server_id);
            if let Err(err) = result {
                state.dashboard.banner = Some((
                    format!("Failed to {action_label} server #{server_id}: {err}"),
                    true,
                ));
                state.events.emit(AppEvent::ApplicationError {
                    context: format!("Server {action_label}"),
                    message: err,
                });
            }
            spawn_reconcile_poll(state, now, true).unwrap_or_else(Task::none)
        }
        DashboardMessage::CopyConnectionAddress(addr) => {
            let Some((host, port_str)) = addr.rsplit_once(':') else {
                return Task::none();
            };
            let clean_host = host.trim_start_matches('[').trim_end_matches(']');
            let port = port_str.parse().unwrap_or(8211);
            let (safe, copyable) = format_connection_address(clean_host, port, false);
            if !copyable {
                return Task::none();
            }
            state.dashboard.copied_address = Some(safe.clone());
            clipboard::write(safe).map(|()| Message::Dashboard(DashboardMessage::AddressCopied))
        }
        DashboardMessage::AddressCopied => {
            state.dashboard.banner =
                Some(("Connection address copied to clipboard.".into(), false));
            Task::none()
        }
        DashboardMessage::OpenServerFolder(server_id) => {
            state.dashboard.context_menu_server_id = None;
            if let Some(srv) = state.servers.iter().find(|s| s.id == server_id) {
                if let Err(err) = psm_platform::opener::open_folder(&srv.install_path) {
                    state.dashboard.banner =
                        Some((format!("Unable to open server folder: {err}"), true));
                }
            }
            Task::none()
        }
        DashboardMessage::ToggleContextMenu(server_id) => {
            state.dashboard.preferences_open = false;
            state.dashboard.context_menu_server_id =
                if state.dashboard.context_menu_server_id == server_id {
                    None
                } else {
                    server_id
                };
            Task::none()
        }
        DashboardMessage::ClosePopovers => {
            state.dashboard.preferences_open = false;
            state.dashboard.context_menu_server_id = None;
            state.dashboard.confirm_dialog = None;
            Task::none()
        }
        DashboardMessage::DismissBanner => {
            state.dashboard.banner = None;
            Task::none()
        }
        DashboardMessage::OpenServer(server_id) => {
            state.dashboard.context_menu_server_id = None;
            Task::done(Message::Shell(ShellMessage::Navigate(
                Route::ServerDetail {
                    server_id,
                    section: ServerSection::Overview,
                },
            )))
        }
        DashboardMessage::OpenNoticeRoute(route) => {
            Task::done(Message::Shell(ShellMessage::Navigate(route)))
        }
        DashboardMessage::ClockSync(_) => Task::none(),
    }
}

fn spawn_host_and_process_poll(state: &mut AppState) -> Option<Task<Message>> {
    let hub = state.hub.clone()?;
    let request_id = state.dashboard.refresh.begin_host()?;
    let targets = hub.tracked_process_targets(&state.servers);
    Some(Task::perform(
        async move {
            hub.host_and_process_snapshot(targets)
                .await
                .map_err(|e| e.to_string())
        },
        move |result| {
            Message::Dashboard(DashboardMessage::HostMetricsLoaded { request_id, result })
        },
    ))
}

fn spawn_reconcile_poll(state: &mut AppState, now: Instant, force: bool) -> Option<Task<Message>> {
    let hub = state.hub.clone()?;
    let request_id = state.dashboard.refresh.begin_reconcile(now, force)?;
    Some(Task::perform(
        async move { server_service::get_servers(&hub).await },
        move |result| {
            Message::Dashboard(DashboardMessage::ServersReconciled { request_id, result })
        },
    ))
}

fn spawn_disk_poll(state: &mut AppState, now: Instant, force: bool) -> Option<Task<Message>> {
    let hub = state.hub.clone()?;
    if state.servers.iter().all(|s| s.is_remote) {
        return None;
    }
    let request_id = state.dashboard.refresh.begin_disk(now, force)?;
    let paths = state
        .servers
        .iter()
        .filter(|s| !s.is_remote)
        .map(|s| (s.id, s.install_path.clone()))
        .collect();
    Some(Task::perform(
        async move {
            hub.disk_space_snapshot(paths)
                .await
                .map_err(|e| e.to_string())
        },
        move |result| Message::Dashboard(DashboardMessage::DiskSpaceLoaded { request_id, result }),
    ))
}

fn mark_prefs_dirty(state: &mut AppState, now: Instant) {
    if !state.safe_mode {
        state.dashboard.prefs_dirty_since = Some(now);
    }
}
