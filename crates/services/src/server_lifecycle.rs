use crate::hub::ServiceContext;
/// Server Lifecycle Orchestrator
///
/// The single, guarded control flow for starting, stopping, and restarting a Palworld
/// server. Before this existed, five different call sites (the manual UI commands, the
/// scheduler's restart/update tasks, the update flow, and the crash monitor) each
/// re-implemented their own partial version of "stop this server" or "start this
/// server" -- with different subsets of the real steps (config rewrite, firewall
/// configuration, log watcher, the crash-monitor-suppressing `stopping` flag) applied
/// inconsistently across them. That's what caused a server to auto-restart after being
/// intentionally stopped for an update: the update flow's stop path never set the
/// `stopping` flag, so the independently-running crash monitor saw the process die,
/// had no idea it was intentional, and restarted it as though it had crashed.
///
/// Every caller -- manual Start/Stop/Restart buttons, the scheduler, the update flow,
/// crash recovery, and auto-start-at-launch -- now goes through `start`/`stop`/
/// `restart` here instead. Each server_id's operations are also serialized through a
/// per-server lock, closing the TOCTOU race where two near-simultaneous start requests
/// could both pass the "not already running" check and spawn two processes.
use crate::process_manager::StopReason;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub struct ServerLifecycleService {
    locks: Mutex<HashMap<i64, Arc<tokio::sync::Mutex<()>>>>,
}

impl ServerLifecycleService {
    pub fn new() -> Self {
        Self {
            locks: Mutex::new(HashMap::new()),
        }
    }

    fn lock_for(&self, server_id: i64) -> Arc<tokio::sync::Mutex<()>> {
        let mut locks = self.locks.lock().unwrap();
        locks
            .entry(server_id)
            .or_insert_with(|| Arc::new(tokio::sync::Mutex::new(())))
            .clone()
    }

    /// Start a server. Fails if it's already running (locally tracked or found
    /// orphaned on the OS under the same install path), or if any of its ports are
    /// already in use.
    pub async fn start(
        &self,
        app_handle: &ServiceContext,
        state: &crate::hub::ServiceHub,
        server_id: i64,
    ) -> Result<(), String> {
        let lock = self.lock_for(server_id);
        let _guard = lock.lock().await;
        self.start_locked(app_handle, state, server_id).await
    }

    /// Stop a server. Always marks it as an intentional stop first (so the crash
    /// monitor never mistakes this for a crash), regardless of who's calling or why.
    pub async fn stop(
        &self,
        app_handle: &ServiceContext,
        state: &crate::hub::ServiceHub,
        server_id: i64,
        reason: StopReason,
        force: bool,
    ) -> Result<(), String> {
        let lock = self.lock_for(server_id);
        let _guard = lock.lock().await;
        self.stop_locked(app_handle, state, server_id, reason, force)
            .await
    }

    /// Stop (if running) then start. Both steps happen under the same lock acquisition
    /// so nothing else can interleave a start/stop for this server in between.
    pub async fn restart(
        &self,
        app_handle: &ServiceContext,
        state: &crate::hub::ServiceHub,
        server_id: i64,
        reason: StopReason,
    ) -> Result<(), String> {
        let lock = self.lock_for(server_id);
        let _guard = lock.lock().await;

        let server_name = {
            if let Ok(db) = state.db.lock() {
                db.get_all_servers()
                    .unwrap_or_default()
                    .into_iter()
                    .find(|s| s.id == server_id)
                    .map(|s| s.name)
                    .unwrap_or_else(|| format!("Server #{}", server_id))
            } else {
                format!("Server #{}", server_id)
            }
        };

        // Send dedicated Discord Restart notification
        if let Some(state_handle) = app_handle.hub() {
            let _ = crate::discord_webhooks::send_discord_notification(
                &state_handle,
                "restart".to_string(),
                server_name,
                "Palworld server restart initiated. Saving world and restarting...".to_string(),
            )
            .await;
        }

        let install_path = {
            let db = state.db.lock().map_err(|e| e.to_string())?;
            db.get_server_install_path(server_id)?
        };

        let is_running_tracked = state.process_manager.is_server_running(server_id);
        let is_running_os = find_os_process_for_install_path(state, &install_path)
            .await
            .is_some();

        if is_running_tracked || is_running_os {
            if let Ok(db) = state.db.lock() {
                let _ = db.update_server_status(server_id, "restarting");
                let _ = db.update_server_last_started(server_id);
            }
            self.stop_locked_internal(app_handle, state, server_id, reason, false, true)
                .await?;
            tokio::time::sleep(Duration::from_secs(2)).await;
        }

        self.start_locked(app_handle, state, server_id).await
    }

    /// Whether this server was running at the moment this is called. Read-only, not
    /// part of the locked start/stop/restart sequence -- callers that need to decide
    /// "should I restart after some other operation completes" (e.g. the update flow)
    /// should capture this *before* they stop the server themselves via `stop()`.
    pub fn is_running(&self, state: &crate::hub::ServiceHub, server_id: i64) -> bool {
        state.process_manager.is_server_running(server_id)
    }

    async fn start_locked(
        &self,
        app_handle: &ServiceContext,
        state: &crate::hub::ServiceHub,
        server_id: i64,
    ) -> Result<(), String> {
        let is_remote = {
            let db = state.db.lock().map_err(|e| e.to_string())?;
            let conn = db.get_connection()?;
            conn.query_row(
                "SELECT is_remote FROM servers WHERE id = ?1",
                [server_id],
                |row| row.get::<_, i32>(0),
            )
            .map(|v| v != 0)
            .unwrap_or(false)
        };
        if is_remote {
            return Err(
                "Cannot start a remote server locally. It is managed externally.".to_string(),
            );
        }

        let (
            install_path,
            startup_args,
            game_port,
            query_port,
            rcon_port,
            rest_api_port,
            admin_password,
            config_json,
            optimize_ram,
        ) = {
            let db = state.db.lock().map_err(|e| e.to_string())?;
            let conn = db.get_connection()?;
            conn.query_row(
                "SELECT install_path, startup_args, game_port, query_port, rcon_port, rest_api_port, admin_password, config_json, optimize_ram FROM servers WHERE id = ?1",
                [server_id],
                |row| Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1).unwrap_or_default(),
                    row.get::<_, u16>(2).unwrap_or(8211),
                    row.get::<_, u16>(3).unwrap_or(27015),
                    row.get::<_, u16>(4).unwrap_or(25575),
                    row.get::<_, u16>(5).unwrap_or(8212),
                    row.get::<_, String>(6).unwrap_or_default(),
                    row.get::<_, String>(7).unwrap_or_else(|_| "{}".to_string()),
                    row.get::<_, i32>(8).unwrap_or(1) != 0,
                )),
            ).map_err(|e| format!("Server not found: {}", e))?
        };

        if state.process_manager.is_server_running(server_id) {
            return Err("Server is already running.".to_string());
        }

        if let Some(pid) = find_os_process_for_install_path(state, &install_path).await {
            return Err(format!(
                "Another process for this server is already running on the system (PID {}). Please stop it before starting.",
                pid
            ));
        }

        let config: psm_core::models::PalworldConfig = serde_json::from_str(&config_json)
            .map_err(|e| format!("Failed to parse config: {}", e))?;

        // Real, OS-level bind checks -- not just a lookup against our own database --
        // since this machine may be running other software (another game server,
        // anything) that our database has no idea about. Retry up to 10 times (1s interval)
        // to handle OS socket TIME_WAIT cleanup during rapid stops/restarts.
        let mut ports_ready = false;
        for attempt in 1..=10 {
            let game_free = crate::network::NetworkUtils::is_udp_port_available(game_port);
            let query_free = crate::network::NetworkUtils::is_udp_port_available(query_port);
            let rcon_free = crate::network::NetworkUtils::is_tcp_port_available(rcon_port);
            let rest_free = !config.rest_api_enabled
                || crate::network::NetworkUtils::is_tcp_port_available(rest_api_port);

            if game_free && query_free && rcon_free && rest_free {
                ports_ready = true;
                break;
            }
            if attempt < 10 {
                log::info!("[LIFECYCLE] Ports not yet available on attempt {}/10, waiting 1s for OS socket cleanup...", attempt);
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
        }

        if !ports_ready {
            if !crate::network::NetworkUtils::is_udp_port_available(game_port) {
                return Err(format!("Game Port {} (UDP) is already in use by another process on this machine. Please choose a different port or stop the conflicting process.", game_port));
            }
            if !crate::network::NetworkUtils::is_udp_port_available(query_port) {
                return Err(format!("Query Port {} (UDP) is already in use by another process on this machine. Please choose a different Query Port or stop the conflicting process.", query_port));
            }
            if !crate::network::NetworkUtils::is_tcp_port_available(rcon_port) {
                return Err(format!("RCON Port {} (TCP) is already in use by another process on this machine. Please choose a different RCON port or stop the conflicting process.", rcon_port));
            }
            if config.rest_api_enabled
                && !crate::network::NetworkUtils::is_tcp_port_available(rest_api_port)
            {
                return Err(format!("REST API Port {} (TCP) is already in use by another process on this machine. Please choose a different REST API port or stop the conflicting process.", rest_api_port));
            }
        }

        crate::config_generator::ConfigGenerator::write_config(
            &install_path,
            &config,
            optimize_ram,
        )?;

        {
            let db = state.db.lock().map_err(|e| e.to_string())?;
            db.update_server_status(server_id, "starting")?;
            db.update_server_last_started(server_id)?;
        }

        match state.process_manager.start_server(
            server_id,
            &install_path,
            &startup_args,
            game_port,
            query_port,
            rcon_port,
            &admin_password,
        ) {
            Ok(_pid) => {
                let server_name = {
                    let db = state.db.lock().map_err(|e| e.to_string())?;
                    db.get_all_servers()
                        .unwrap_or_default()
                        .into_iter()
                        .find(|s| s.id == server_id)
                        .map(|s| s.name)
                        .unwrap_or_else(|| format!("Server #{}", server_id))
                };
                if let Err(e) = crate::firewall::FirewallService::open_ports(
                    &server_name,
                    game_port,
                    query_port,
                    rcon_port,
                    rest_api_port,
                )
                .await
                {
                    log::warn!(
                        "[LIFECYCLE] Auto firewall configuration failed for server {}: {}",
                        server_id,
                        e
                    );
                }

                let db = state.db.lock().map_err(|e| e.to_string())?;
                db.update_server_status(server_id, "running")?;
                drop(db);

                state.log_watcher.start_watching(server_id, &install_path);
                let _ = app_handle;
                Ok(())
            }
            Err(e) => {
                let db = state.db.lock().map_err(|e2| e2.to_string())?;
                db.update_server_status(server_id, "crashed")?;
                Err(format!("Failed to start server: {}", e))
            }
        }
    }

    async fn stop_locked(
        &self,
        app_handle: &ServiceContext,
        state: &crate::hub::ServiceHub,
        server_id: i64,
        reason: StopReason,
        force: bool,
    ) -> Result<(), String> {
        self.stop_locked_internal(app_handle, state, server_id, reason, force, false)
            .await
    }

    async fn stop_locked_internal(
        &self,
        app_handle: &ServiceContext,
        state: &crate::hub::ServiceHub,
        server_id: i64,
        reason: StopReason,
        force: bool,
        is_restart: bool,
    ) -> Result<(), String> {
        let is_remote = {
            let db = state.db.lock().map_err(|e| e.to_string())?;
            let conn = db.get_connection()?;
            conn.query_row(
                "SELECT is_remote FROM servers WHERE id = ?1",
                [server_id],
                |row| row.get::<_, i32>(0),
            )
            .map(|v| v != 0)
            .unwrap_or(false)
        };
        if is_remote {
            return Err(
                "Cannot stop a remote server locally. It is managed externally.".to_string(),
            );
        }

        let install_path = {
            let db = state.db.lock().map_err(|e| e.to_string())?;
            db.get_server_install_path(server_id)?
        };

        {
            let db = state.db.lock().map_err(|e| e.to_string())?;
            if is_restart {
                db.update_server_status(server_id, "restarting")?;
                let _ = db.update_server_last_started(server_id);
            } else {
                db.update_server_status(server_id, "stopping")?;
            }
        }

        state.log_watcher.stop_watching(server_id);

        // Mark the process as an intentional stop before anything else happens.
        let pid_before = state.process_manager.get_server_pid(server_id);
        state.process_manager.set_server_stopping(server_id, true);

        let mut graceful_done = false;
        if !force {
            graceful_done = execute_graceful_shutdown_sequence(app_handle, state, server_id).await;
        }

        // Disconnect active RCON sessions so socket handles do not linger
        if let Some(rcon_state) = app_handle
            .hub()
            .map(|h| crate::rcon_ops::RconStateRef(h.rcon.clone()))
        {
            let _ = rcon_state.0.disconnect(server_id).await;
        }

        if !graceful_done {
            let pm = state.process_manager.clone();
            let reason_clone = reason.clone();
            let _ =
                tokio::task::spawn_blocking(move || pm.stop_server(server_id, reason_clone)).await;
            kill_stray_processes_for_install_path(state, &install_path).await;
        }

        // Confirm the process is actually gone before declaring victory.
        // Wait up to 15 seconds (30 x 500ms) to allow process exit & file flushing to complete cleanly.
        let mut confirmed_stopped = false;
        if let Some(pid) = pid_before {
            for _ in 0..30 {
                if !state.process_manager.is_process_alive(pid) {
                    confirmed_stopped = true;
                    break;
                }
                tokio::time::sleep(Duration::from_millis(500)).await;
            }
        } else {
            confirmed_stopped = true;
        }

        // Untrack server only AFTER the process has confirmed exited on the OS
        state.process_manager.untrack_server(server_id, reason);

        // Give OS sockets a short 2s window to clear out TIME_WAIT state before marking stopped in DB
        tokio::time::sleep(Duration::from_secs(2)).await;

        let db = state.db.lock().map_err(|e| e.to_string())?;
        if confirmed_stopped {
            if !is_restart {
                db.update_server_status(server_id, "stopped")?;
            }
            Ok(())
        } else {
            log::error!("[LIFECYCLE] Server {} did not actually stop (PID {:?} still alive after kill attempts)", server_id, pid_before);
            db.update_server_status(server_id, "running")?;
            Err("Failed to stop the server process -- it may still be running and could require manual termination or elevated permissions.".to_string())
        }
    }
}

impl Default for ServerLifecycleService {
    fn default() -> Self {
        Self::new()
    }
}

/// Matches an OS process to a server by install path using path-boundary comparison
/// (`starts_with` on normalized paths), not substring containment. Two servers whose
/// install paths are e.g. ".../Servers/Pal" and ".../Servers/Pal2" must never be
/// treated as the same server just because one path string contains the other.
pub(crate) fn process_belongs_to_install_path(exe_path: &str, install_path: &str) -> bool {
    if exe_path.is_empty() || install_path.is_empty() {
        return false;
    }
    let norm_exe = exe_path.replace('\\', "/").to_lowercase();
    let norm_install = install_path.replace('\\', "/").to_lowercase();
    let norm_exe_clean = norm_exe
        .strip_prefix("//?/")
        .or_else(|| norm_exe.strip_prefix("\\\\?\\"))
        .unwrap_or(&norm_exe);
    let norm_install_clean = norm_install
        .strip_prefix("//?/")
        .or_else(|| norm_install.strip_prefix("\\\\?\\"))
        .unwrap_or(&norm_install);

    let exe = std::path::Path::new(norm_exe_clean);
    let install = std::path::Path::new(norm_install_clean);
    exe.starts_with(install)
}

// Both of these are `async fn` that offload the actual sysinfo scan to the blocking
// pool (see AppState.sys's doc comment) -- they're called from start/stop/restart,
// which run on the shared Tokio async worker pool that the UI runtime
// handling also depends on.
pub(crate) async fn find_os_process_for_install_path(
    state: &crate::hub::ServiceHub,
    install_path: &str,
) -> Option<u32> {
    let install_path_lower = install_path.to_lowercase();
    let sys_arc = state.sys.clone();
    tokio::task::spawn_blocking(move || {
        let mut sys = sys_arc.lock().ok()?;
        sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
        sys.processes().values().find_map(|p| {
            let exe_path = p
                .exe()
                .map(|path| path.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            let name = p.name().to_string_lossy().to_lowercase();
            if (name.contains("palserver") || exe_path.contains("palserver"))
                && process_belongs_to_install_path(&exe_path, &install_path_lower)
            {
                Some(p.pid().as_u32())
            } else {
                None
            }
        })
    })
    .await
    .ok()
    .flatten()
}

pub(crate) async fn kill_stray_processes_for_install_path(
    state: &crate::hub::ServiceHub,
    install_path: &str,
) {
    let install_path_lower = install_path.to_lowercase();
    let sys_arc = state.sys.clone();
    let _ = tokio::task::spawn_blocking(move || {
        let mut sys = match sys_arc.lock() {
            Ok(s) => s,
            Err(_) => return,
        };
        sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);

        for (pid, p) in sys.processes() {
            let exe_path = p
                .exe()
                .map(|path| path.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            let name = p.name().to_string_lossy().to_lowercase();

            if (name.contains("palserver") || exe_path.contains("palserver"))
                && process_belongs_to_install_path(&exe_path, &install_path_lower)
            {
                log::info!(
                    "[LIFECYCLE] Force-killing stray server process with PID {}",
                    pid
                );
                #[cfg(target_os = "windows")]
                {
                    use std::os::windows::process::CommandExt;
                    let _ = std::process::Command::new("taskkill")
                        .args(["/F", "/T", "/PID", &pid.to_string()])
                        .creation_flags(0x08000000) // CREATE_NO_WINDOW
                        .output();
                }
                #[cfg(not(target_os = "windows"))]
                {
                    let _ = p.kill();
                }
            }
        }
    })
    .await;
}

/// Attempts a graceful, player-aware shutdown via the REST API (preferred) or RCON
/// (fallback), warning connected players before saving and shutting down. Returns
/// whether it succeeded; callers fall back to a hard process kill if not.
async fn execute_graceful_shutdown_sequence(
    app_handle: &ServiceContext,
    state: &crate::hub::ServiceHub,
    server_id: i64,
) -> bool {
    let (is_remote, host, rest_api_port, rest_api_enabled, rcon_port, rcon_enabled, admin_password) = {
        if let Ok(db) = state.db.lock() {
            if let Ok(conn) = db.get_connection() {
                conn.query_row(
                    "SELECT is_remote, host, rest_api_port, rest_api_enabled, rcon_port, rcon_enabled, admin_password FROM servers WHERE id = ?1",
                    [server_id],
                    |row| Ok((
                        row.get::<_, i32>(0).unwrap_or(0) != 0,
                        row.get::<_, String>(1).unwrap_or_else(|_| "127.0.0.1".to_string()),
                        row.get::<_, u16>(2).unwrap_or(8212),
                        row.get::<_, i32>(3).unwrap_or(1) != 0,
                        row.get::<_, u16>(4).unwrap_or(25575),
                        row.get::<_, i32>(5).unwrap_or(1) != 0,
                        row.get::<_, String>(6).unwrap_or_default(),
                    )),
                ).unwrap_or((false, "127.0.0.1".to_string(), 8212, true, 25575, true, "".to_string()))
            } else {
                (
                    false,
                    "127.0.0.1".to_string(),
                    8212,
                    true,
                    25575,
                    true,
                    "".to_string(),
                )
            }
        } else {
            (
                false,
                "127.0.0.1".to_string(),
                8212,
                true,
                25575,
                true,
                "".to_string(),
            )
        }
    };

    if is_remote {
        return false;
    }

    if rest_api_enabled {
        let client = crate::palworld_rest_api::PalworldRestApiClient::new(
            &host,
            rest_api_port,
            &admin_password,
        );
        let player_count = match client.get_players().await {
            Ok(players) => players.len(),
            Err(_) => 0,
        };

        let pid_opt = state.process_manager.get_server_pid(server_id);

        log::info!("[LIFECYCLE] Requesting world save via REST API before shutdown...");
        if let Err(e) = client.save_world().await {
            log::warn!(
                "[LIFECYCLE] Pre-shutdown REST API save_world warning: {}",
                e
            );
        } else {
            log::info!("[LIFECYCLE] World save requested successfully via REST API.");
        }
        // Allow time for save data to be written and flushed to disk
        tokio::time::sleep(Duration::from_secs(3)).await;

        let (wait_time, message) = if player_count > 0 {
            log::info!(
                "[LIFECYCLE] Active players detected ({}). Sending 30s countdown via REST API.",
                player_count
            );
            (30, "Server_stopping_in_30_seconds!")
        } else {
            (1, "Server_stopping_now!")
        };

        if client.shutdown(wait_time, message).await.is_ok() {
            // Poll for process exit: wait_time + 40 seconds (80 attempts x 500ms)
            let poll_attempts = (wait_time + 40) * 2;
            for _ in 0..poll_attempts {
                tokio::time::sleep(Duration::from_millis(500)).await;
                if let Some(pid) = pid_opt {
                    if !state.process_manager.is_process_alive(pid) {
                        log::info!(
                            "[LIFECYCLE] Process (PID {}) exited cleanly after REST API shutdown.",
                            pid
                        );
                        return true;
                    }
                } else if !state.process_manager.is_server_running(server_id) {
                    return true;
                }
            }
            if let Some(pid) = pid_opt {
                if !state.process_manager.is_process_alive(pid) {
                    return true;
                }
            } else {
                return true;
            }
        }
    }

    if rcon_enabled {
        if let Some(rcon_state) = app_handle
            .hub()
            .map(|h| crate::rcon_ops::RconStateRef(h.rcon.clone()))
        {
            if rcon_state
                .0
                .connect(server_id, &host, rcon_port, &admin_password)
                .await
                .is_ok()
            {
                let pid_opt = state.process_manager.get_server_pid(server_id);
                let mut player_count = 0;
                if let Ok(response) = rcon_state.0.send_command(server_id, "ShowPlayers").await {
                    let players = crate::rcon::RconService::parse_player_list(&response);
                    player_count = players.len();
                }

                if player_count > 0 {
                    log::info!("[LIFECYCLE] Active players detected. Sending countdown via RCON.");
                    let _ = rcon_state
                        .0
                        .send_command(
                            server_id,
                            "Broadcast Server_stopping_in_30_seconds!_Please_log_out.",
                        )
                        .await;
                    tokio::time::sleep(Duration::from_secs(15)).await;
                    let _ = rcon_state
                        .0
                        .send_command(server_id, "Broadcast Server_stopping_in_15_seconds!")
                        .await;
                    tokio::time::sleep(Duration::from_secs(10)).await;
                }

                log::info!("[LIFECYCLE] Triggering RCON Save command...");
                let _ = rcon_state.0.send_command(server_id, "Save").await;
                // Allow time for save data to be written and flushed to disk
                tokio::time::sleep(Duration::from_secs(3)).await;

                log::info!("[LIFECYCLE] Triggering RCON Shutdown command...");
                let _ = rcon_state
                    .0
                    .send_command(server_id, "Shutdown 1 Server_stopping_now!")
                    .await;

                // Wait up to 40 seconds (80 attempts x 500ms) for clean save & exit
                for _ in 0..80 {
                    tokio::time::sleep(Duration::from_millis(500)).await;
                    if let Some(pid) = pid_opt {
                        if !state.process_manager.is_process_alive(pid) {
                            log::info!(
                                "[LIFECYCLE] Process (PID {}) exited cleanly after RCON shutdown.",
                                pid
                            );
                            return true;
                        }
                    } else if !state.process_manager.is_server_running(server_id) {
                        return true;
                    }
                }
                if let Some(pid) = pid_opt {
                    if !state.process_manager.is_process_alive(pid) {
                        return true;
                    }
                } else {
                    return true;
                }
            }
        }
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process_belongs_to_install_path_matches_exact_subdirectory() {
        assert!(process_belongs_to_install_path(
            "c:/servers/pal/pal/binaries/win64/palserver-win64-shipping-cmd.exe",
            "c:/servers/pal"
        ));
    }

    #[test]
    fn test_process_belongs_to_install_path_matches_windows_backslashes_and_case() {
        assert!(process_belongs_to_install_path(
            r"C:\Servers\Pal\Pal\Binaries\Win64\PalServer-Win64-Shipping-Cmd.exe",
            "c:/servers/pal"
        ));
        assert!(process_belongs_to_install_path(
            r"\\?\C:\Servers\Pal\PalServer.exe",
            r"C:\servers\pal"
        ));
    }

    #[test]
    fn test_process_belongs_to_install_path_rejects_sibling_with_shared_prefix() {
        // The exact bug this replaces: naive substring matching would treat
        // ".../Pal2" as belonging to ".../Pal" because one string contains the other.
        assert!(!process_belongs_to_install_path(
            "c:/servers/pal2/pal/binaries/win64/palserver-win64-shipping-cmd.exe",
            "c:/servers/pal"
        ));
    }

    #[test]
    fn test_process_belongs_to_install_path_rejects_unrelated_path() {
        assert!(!process_belongs_to_install_path(
            "c:/games/other/palserver.exe",
            "c:/servers/pal"
        ));
    }

    #[test]
    fn test_process_belongs_to_install_path_rejects_empty_inputs() {
        assert!(!process_belongs_to_install_path("", "c:/servers/pal"));
        assert!(!process_belongs_to_install_path(
            "c:/servers/pal/palserver.exe",
            ""
        ));
    }
}
