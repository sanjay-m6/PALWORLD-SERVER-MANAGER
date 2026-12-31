//! Async handlers bridging the Phase 7 UI to the single `ServiceHub` / `InstallationManager`.
//! Zero blocking filesystem, network, or SQLite calls run on the UI thread.

use std::time::Instant;

use iced::{clipboard, Task};
use psm_services::installation_engine::preflight::run_preflight;
use psm_services::installation_engine::OperationKind;

use crate::installations::message::{InstallSyncSnapshot, InstallationsMessage};
use crate::installations::state::{ConfirmInstallAction, InstallTab, UpdateStatusBadge};
use crate::message::Message;
use crate::navigation::Route;
use crate::shell::update::ShellOutcome;
use crate::shell::ShellMessage;
use crate::state::AppState;

pub fn refresh_snapshot_task(state: &AppState) -> Task<Message> {
    let Some(hub) = state.hub.clone() else {
        return Task::none();
    };
    let server_ids: Vec<i64> = state.servers.iter().map(|s| s.id).collect();
    Task::perform(
        async move {
            tokio::task::spawn_blocking(move || {
                let custom = hub
                    .db
                    .lock()
                    .ok()
                    .and_then(|d| d.get_setting("steamcmd_path").ok().flatten())
                    .unwrap_or_default();
                let steamcmd = hub
                    .steamcmd
                    .discover((!custom.trim().is_empty()).then_some(custom.as_str()));
                let active_jobs = hub.installation_manager.active_snapshots();
                let queued = hub.installation_manager.queued_summaries();
                let recovery = hub.installation_manager.recovery_entries(&server_ids);
                let mut history = Vec::new();
                let mut readiness_map = Vec::with_capacity(server_ids.len());
                if let Ok(db) = hub.db.lock() {
                    for &sid in &server_ids {
                        if let Ok(rows) = db.get_install_history(sid) {
                            history.extend(rows);
                        }
                    }
                }
                history.sort_by(|a, b| b.created_at.cmp(&a.created_at));
                for &sid in &server_ids {
                    readiness_map.push((sid, hub.installation_manager.read_server_readiness(sid)));
                }
                let active_consoles: Vec<_> = active_jobs
                    .iter()
                    .filter_map(|j| {
                        hub.installation_manager
                            .console_lines(j.server_id)
                            .map(|b| (j.server_id, b))
                    })
                    .collect();
                InstallSyncSnapshot {
                    steamcmd,
                    custom_steamcmd_path: custom,
                    active_jobs,
                    queued,
                    recovery,
                    history,
                    readiness_map,
                    active_consoles,
                }
            })
            .await
            .ok()
        },
        |opt| match opt {
            Some(snap) => Message::Installations(InstallationsMessage::SyncLoaded(snap)),
            None => Message::Installations(InstallationsMessage::DismissNotice),
        },
    )
}

pub fn handle_installations_message(
    state: &mut AppState,
    msg: InstallationsMessage,
    now: Instant,
) -> (Task<Message>, Option<ShellOutcome>) {
    match msg {
        InstallationsMessage::SelectTab(tab) => {
            state.installations.tab = tab;
            (Task::none(), None)
        }
        InstallationsMessage::SelectServer(id) => {
            state.installations.selected_server_id = Some(id);
            state.installations.last_selected_detail_id = Some(id);
            state.installations.console_unread_count = 0;
            state.installations.preflight = None;
            state.installations.diagnostics = None;
            (Task::none(), None)
        }
        InstallationsMessage::OpenForServer(server_id) => {
            state.installations.selected_server_id = Some(server_id);
            state.installations.tab = InstallTab::Active;
            state
                .shell
                .history
                .navigate(Route::Installations, &state.servers);
            state.selected_route = Route::Installations;
            let preflight_task =
                build_preflight_task(state, server_id, OperationKind::InstallServer);
            (
                Task::batch([refresh_snapshot_task(state), preflight_task]),
                None,
            )
        }
        InstallationsMessage::PollTick => (refresh_snapshot_task(state), None),
        InstallationsMessage::SyncLoaded(snap) => {
            let had_completed_change = state.installations.active_jobs.iter().any(|j| {
                j.lifecycle.is_active()
                    && !snap
                        .active_jobs
                        .iter()
                        .any(|n| n.server_id == j.server_id && n.lifecycle.is_active())
            });
            state.installations.steamcmd = snap.steamcmd;
            state.installations.steamcmd_custom_path = snap.custom_steamcmd_path;
            state.installations.active_jobs = snap.active_jobs;
            state.installations.queued = snap.queued;
            state.installations.recovery = snap.recovery;
            state.installations.completed_history_count = snap
                .history
                .iter()
                .filter(|h| h.status.eq_ignore_ascii_case("completed"))
                .count();
            state.installations.failed_history_count = snap
                .history
                .iter()
                .filter(|h| h.status.eq_ignore_ascii_case("failed"))
                .count();
            state.installations.history = snap.history;
            for (sid, rd) in snap.readiness_map {
                state.installations.readiness_map.insert(sid, rd);
            }
            for (sid, buf) in snap.active_consoles {
                state.installations.consoles.insert(sid, buf);
            }
            if state.installations.selected_server_id.is_none() {
                state.installations.selected_server_id = state.servers.first().map(|s| s.id);
            }
            if had_completed_change {
                return (
                    crate::dashboard::update::schedule_immediate_refresh(state, true, now),
                    None,
                );
            }
            (Task::none(), None)
        }
        InstallationsMessage::DetectSteamCmd | InstallationsMessage::VerifySteamCmd => {
            let Some(hub) = state.hub.clone() else {
                return (Task::none(), None);
            };
            let custom = state.installations.steamcmd_custom_path.clone();
            (
                Task::perform(
                    async move {
                        tokio::task::spawn_blocking(move || {
                            let c = custom.trim();
                            hub.steamcmd.discover((!c.is_empty()).then_some(c))
                        })
                        .await
                        .unwrap_or_default()
                    },
                    |d| Message::Installations(InstallationsMessage::SteamCmdDetected(d)),
                ),
                None,
            )
        }
        InstallationsMessage::SteamCmdDetected(disc) => {
            state.installations.notice = Some((!disc.status.is_usable(), disc.message.clone()));
            state.installations.steamcmd = disc;
            (Task::none(), None)
        }
        InstallationsMessage::BrowseSteamCmd => (
            Task::perform(
                async {
                    tokio::task::spawn_blocking(|| {
                        use psm_platform::dialogs::{FileDialogs, NativeFileDialogs};
                        let exts: &[&str] = if cfg!(target_os = "windows") {
                            &["exe"]
                        } else {
                            &["sh", ""]
                        };
                        NativeFileDialogs.pick_file("Select SteamCMD executable", "SteamCMD", exts)
                    })
                    .await
                    .ok()
                    .flatten()
                },
                |p| Message::Installations(InstallationsMessage::SteamCmdBrowsed(p)),
            ),
            None,
        ),
        InstallationsMessage::SteamCmdBrowsed(Some(path)) => {
            let raw = path.to_string_lossy().to_string();
            state.installations.steamcmd_custom_path = raw.clone();
            let Some(hub) = state.hub.clone() else {
                return (Task::none(), None);
            };
            (
                Task::perform(
                    async move {
                        tokio::task::spawn_blocking(move || {
                            if let Ok(db) = hub.db.lock() {
                                let _ = db.set_setting("steamcmd_path", &raw);
                            }
                            hub.steamcmd.discover(Some(&raw))
                        })
                        .await
                        .unwrap_or_default()
                    },
                    |d| Message::Installations(InstallationsMessage::SteamCmdDetected(d)),
                ),
                None,
            )
        }
        InstallationsMessage::SteamCmdBrowsed(None) => (Task::none(), None),
        InstallationsMessage::InstallSteamCmd => {
            if state.installations.steamcmd_preparing {
                return (Task::none(), None);
            }
            if !cfg!(target_os = "windows") {
                state.installations.notice = Some((
                    true,
                    "Automatic SteamCMD installation is supported on Windows only. Install steamcmd via your package manager and select it with Browse Existing.".to_string(),
                ));
                return (Task::none(), None);
            }
            let Some(hub) = state.hub.clone() else {
                return (Task::none(), None);
            };
            state.installations.steamcmd_preparing = true;
            state.installations.steamcmd_progress = None;
            state.installations.steamcmd_status_text =
                Some("Downloading official SteamCMD archiveâ€¦".to_string());
            (
                Task::perform(
                    async move {
                        hub.steamcmd
                            .install_with_progress(|_| {})
                            .await
                            .map_err(|e| e.to_string())
                    },
                    |r| Message::Installations(InstallationsMessage::SteamCmdInstalled(r)),
                ),
                None,
            )
        }
        InstallationsMessage::SteamCmdInstalled(res) => {
            state.installations.steamcmd_preparing = false;
            state.installations.steamcmd_progress = None;
            state.installations.steamcmd_status_text = None;
            match res {
                Ok(exe) => {
                    state.installations.notice = Some((
                        false,
                        format!("SteamCMD installed cleanly at {}.", exe.display()),
                    ));
                    return (refresh_snapshot_task(state), None);
                }
                Err(err) => {
                    state.installations.notice =
                        Some((true, format!("SteamCMD setup failed: {err}")));
                }
            }
            (Task::none(), None)
        }
        InstallationsMessage::OpenSteamCmdFolder => {
            if let Some(dir) = state.installations.steamcmd.working_dir.as_ref() {
                let _ = psm_platform::opener::open_folder(dir);
            }
            (Task::none(), None)
        }
        InstallationsMessage::RunPreflight(op) => {
            if let Some(srv) = state.installations.selected_server(&state.servers) {
                return (build_preflight_task(state, srv.id, op), None);
            }
            (Task::none(), None)
        }
        InstallationsMessage::PreflightFinished(report) => {
            state.installations.preflight = Some(report);
            (Task::none(), None)
        }
        InstallationsMessage::RunDiagnostics(server_id) => {
            let Some(hub) = state.hub.clone() else {
                return (Task::none(), None);
            };
            state.installations.diagnostics_loading = true;
            (
                Task::perform(
                    async move {
                        hub.installation_manager
                            .run_diagnostics(server_id)
                            .await
                            .map_err(|e| e.to_string())
                    },
                    |r| Message::Installations(InstallationsMessage::DiagnosticsFinished(r)),
                ),
                None,
            )
        }
        InstallationsMessage::DiagnosticsFinished(res) => {
            state.installations.diagnostics_loading = false;
            match res {
                Ok(d) => state.installations.diagnostics = Some(d),
                Err(e) => {
                    state.installations.notice = Some((true, format!("Diagnostics failed: {e}")));
                }
            }
            (Task::none(), None)
        }
        InstallationsMessage::RequestInstall(server_id) => (
            enqueue_task(state, server_id, OperationKind::InstallServer),
            None,
        ),
        InstallationsMessage::RetryServer(server_id) => (
            enqueue_task(state, server_id, OperationKind::RetryInstallation),
            None,
        ),
        InstallationsMessage::RequestUpdate(server_id) => {
            if let Some(srv) = state.servers.iter().find(|s| s.id == server_id) {
                state.installations.pending_confirm = Some(ConfirmInstallAction::UpdateServer {
                    server_id,
                    name: srv.name.clone(),
                    branch: srv.branch.clone(),
                    install_path: srv.install_path.clone(),
                    existing_data_detected: true,
                });
            }
            (Task::none(), None)
        }
        InstallationsMessage::RequestValidateRepair(server_id) => {
            if let Some(srv) = state.servers.iter().find(|s| s.id == server_id) {
                state.installations.pending_confirm = Some(ConfirmInstallAction::ValidateRepair {
                    server_id,
                    name: srv.name.clone(),
                    branch: srv.branch.clone(),
                    install_path: srv.install_path.clone(),
                });
            }
            (Task::none(), None)
        }
        InstallationsMessage::RequestCancel(server_id) => {
            let name = state
                .servers
                .iter()
                .find(|s| s.id == server_id)
                .map(|s| s.name.clone())
                .unwrap_or_else(|| format!("Server #{server_id}"));
            state.installations.pending_confirm =
                Some(ConfirmInstallAction::CancelJob { server_id, name });
            (Task::none(), None)
        }
        InstallationsMessage::RequestDismissRecovery(server_id) => {
            let name = state
                .servers
                .iter()
                .find(|s| s.id == server_id)
                .map(|s| s.name.clone())
                .unwrap_or_else(|| format!("Server #{server_id}"));
            state.installations.pending_confirm =
                Some(ConfirmInstallAction::DismissRecovery { server_id, name });
            (Task::none(), None)
        }
        InstallationsMessage::CancelModal => {
            state.installations.pending_confirm = None;
            (Task::none(), None)
        }
        InstallationsMessage::ConfirmModal => {
            let Some(action) = state.installations.pending_confirm.take() else {
                return (Task::none(), None);
            };
            match action {
                ConfirmInstallAction::CancelJob { server_id, .. } => {
                    let Some(hub) = state.hub.clone() else {
                        return (Task::none(), None);
                    };
                    (
                        Task::perform(
                            async move {
                                hub.installation_manager
                                    .cancel_installation(server_id)
                                    .map_err(|e| e.to_string())
                            },
                            |r| Message::Installations(InstallationsMessage::OperationCancelled(r)),
                        ),
                        None,
                    )
                }
                ConfirmInstallAction::UpdateServer { server_id, .. } => (
                    enqueue_task(state, server_id, OperationKind::UpdateServer),
                    None,
                ),
                ConfirmInstallAction::ValidateRepair { server_id, .. } => (
                    enqueue_task(state, server_id, OperationKind::ValidateAndRepair),
                    None,
                ),
                ConfirmInstallAction::DismissRecovery { server_id, .. } => {
                    if let Some(hub) = state.hub.clone() {
                        let _ = hub.installation_manager.dismiss_recovery(server_id);
                    }
                    (refresh_snapshot_task(state), None)
                }
            }
        }
        InstallationsMessage::OperationQueued(res) => {
            match res {
                Ok(task_id) => {
                    state.installations.notice = Some((false, format!("Task queued ({task_id}).")));
                }
                Err(err) => {
                    state.installations.notice = Some((true, err));
                }
            }
            (refresh_snapshot_task(state), None)
        }
        InstallationsMessage::OperationCancelled(res) => {
            if let Err(err) = res {
                state.installations.notice = Some((true, format!("Cancel failed: {err}")));
            }
            (refresh_snapshot_task(state), None)
        }
        InstallationsMessage::RemoveQueued(task_id) => {
            if let Some(hub) = state.hub.as_ref() {
                hub.installation_manager.remove_queued(&task_id);
            }
            (refresh_snapshot_task(state), None)
        }
        InstallationsMessage::MoveQueued { task_id, up } => {
            if let Some(hub) = state.hub.as_ref() {
                hub.installation_manager.move_queued(&task_id, up);
            }
            (refresh_snapshot_task(state), None)
        }
        InstallationsMessage::CheckForUpdates(server_id) => {
            let Some(hub) = state.hub.clone() else {
                return (Task::none(), None);
            };
            state
                .installations
                .update_statuses
                .insert(server_id, UpdateStatusBadge::Checking);
            (
                Task::perform(
                    async move {
                        hub.update_manager
                            .perform_update_check(server_id)
                            .await
                            .map_err(|e| e.to_string())
                    },
                    move |result| {
                        Message::Installations(InstallationsMessage::UpdateCheckFinished {
                            server_id,
                            result,
                        })
                    },
                ),
                None,
            )
        }
        InstallationsMessage::UpdateCheckFinished { server_id, result } => {
            let badge = match result {
                Ok(r) if r.update_available => UpdateStatusBadge::UpdateAvailable {
                    installed_build: r.installed_build,
                    latest_build: r.latest_build,
                },
                Ok(r) => UpdateStatusBadge::UpToDate {
                    installed_build: r.installed_build,
                },
                Err(e) => UpdateStatusBadge::Failed(e),
            };
            state.installations.update_statuses.insert(server_id, badge);
            (Task::none(), None)
        }
        InstallationsMessage::ToggleConsoleExpanded => {
            state.installations.console_expanded = !state.installations.console_expanded;
            (Task::none(), None)
        }
        InstallationsMessage::ToggleConsoleTall => {
            state.installations.console_tall = !state.installations.console_tall;
            (Task::none(), None)
        }
        InstallationsMessage::ToggleConsoleAutoScroll => {
            state.installations.console_auto_scroll = !state.installations.console_auto_scroll;
            if state.installations.console_auto_scroll {
                state.installations.console_unread_count = 0;
            }
            (Task::none(), None)
        }
        InstallationsMessage::ReturnToLatestConsole => {
            state.installations.console_auto_scroll = true;
            state.installations.console_unread_count = 0;
            (Task::none(), None)
        }
        InstallationsMessage::ConsoleSearchChanged(q) => {
            state.installations.console_search = q;
            (Task::none(), None)
        }
        InstallationsMessage::ConsoleFilterChanged(f) => {
            state.installations.console_filter = f;
            (Task::none(), None)
        }
        InstallationsMessage::ClearConsoleUi => {
            if let Some(sid) = state
                .installations
                .selected_server(&state.servers)
                .map(|s| s.id)
            {
                if let Some(buf) = state.installations.consoles.get_mut(&sid) {
                    buf.clear_visible();
                }
            }
            (Task::none(), None)
        }
        InstallationsMessage::CopyConsole | InstallationsMessage::ExportDiagnostics => {
            let sid = state
                .installations
                .selected_server(&state.servers)
                .map(|s| s.id);
            if let Some(id) = sid {
                if let Some(buf) = state.installations.consoles.get(&id) {
                    let text = buf.export_filtered(
                        &state.installations.console_search,
                        state.installations.console_filter.to_log_severity(),
                    );
                    return (
                        clipboard::write(text).map(|()| {
                            Message::Installations(InstallationsMessage::CopiedNotice(
                                "Sanitized installation logs copied to clipboard.".to_string(),
                            ))
                        }),
                        None,
                    );
                }
            }
            (Task::none(), None)
        }
        InstallationsMessage::CopiedNotice(text) => {
            state.installations.notice = Some((false, text));
            (Task::none(), None)
        }
        InstallationsMessage::OpenServerFolder(server_id) => {
            if let Some(srv) = state.servers.iter().find(|s| s.id == server_id) {
                if !srv.is_remote && srv.install_path.exists() {
                    let _ = psm_platform::opener::open_folder(&srv.install_path);
                }
            }
            (Task::none(), None)
        }
        InstallationsMessage::HistorySearchChanged(q) => {
            state.installations.history_search = q;
            (Task::none(), None)
        }
        InstallationsMessage::HistoryStatusFilter(f) => {
            state.installations.history_status_filter = f;
            (Task::none(), None)
        }
        InstallationsMessage::DismissExitModal => {
            state.installations.active_exit_modal = false;
            (Task::none(), None)
        }
        InstallationsMessage::KeepRunningInTray => {
            state.installations.active_exit_modal = false;
            if state.shell.tray_status.is_available() {
                return (Task::done(Message::Shell(ShellMessage::WindowClose)), None);
            }
            (Task::none(), None)
        }
        InstallationsMessage::CancelAllAndExit => {
            state.installations.active_exit_modal = false;
            if let Some(hub) = state.hub.as_ref() {
                let ids: Vec<i64> = state
                    .installations
                    .active_jobs
                    .iter()
                    .map(|j| j.server_id)
                    .collect();
                for sid in ids {
                    let _ = hub.installation_manager.cancel_installation(sid);
                }
            }
            (Task::none(), Some(ShellOutcome::RequestExit))
        }
        InstallationsMessage::DismissNotice => {
            state.installations.notice = None;
            (Task::none(), None)
        }
    }
}

fn enqueue_task(state: &AppState, server_id: i64, op: OperationKind) -> Task<Message> {
    let Some(hub) = state.hub.clone() else {
        return Task::none();
    };
    let Some(exe) = state.installations.steamcmd.executable_path.clone() else {
        return Task::done(Message::Installations(
            InstallationsMessage::OperationQueued(Err(
                "SteamCMD is not ready. Open the SteamCMD tab to detect or install it first."
                    .to_string(),
            )),
        ));
    };
    Task::perform(
        async move {
            hub.installation_manager
                .enqueue_operation(hub.ctx.clone(), server_id, op, None, exe)
                .map_err(|e| e.to_string())
        },
        |r| Message::Installations(InstallationsMessage::OperationQueued(r)),
    )
}

fn build_preflight_task(state: &AppState, server_id: i64, op: OperationKind) -> Task<Message> {
    let Some(hub) = state.hub.clone() else {
        return Task::none();
    };
    let servers = state.servers.clone();
    let steamcmd = state.installations.steamcmd.clone();
    Task::perform(
        async move {
            tokio::task::spawn_blocking(move || {
                let srv = servers.iter().find(|s| s.id == server_id)?;
                let rd = hub.installation_manager.read_server_readiness(server_id);
                let running = hub.process_manager.is_server_running(server_id);
                Some(run_preflight(
                    srv, &servers, op, rd, &steamcmd, running, None,
                ))
            })
            .await
            .ok()
            .flatten()
        },
        |opt| match opt {
            Some(r) => Message::Installations(InstallationsMessage::PreflightFinished(r)),
            None => Message::Installations(InstallationsMessage::DismissNotice),
        },
    )
}
