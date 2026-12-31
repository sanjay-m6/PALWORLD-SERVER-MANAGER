//! Native `ServiceHub` replacing Tauri's `AppHandle` + `State<AppState>` + `RconState`.
//!
//! Uses `Arc::new_cyclic` + `Weak<ServiceHub>` so services can collaborate without
//! reference cycles or global singletons. Closing the manager shuts down manager
//! background tasks gracefully while leaving managed Palworld server processes alive.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock, Weak};

use psm_core::error::{AppError, AppResult};
use psm_core::events::{AppEvent, EventBus, NotificationLevel};
use psm_core::models::{
    InstallProgressPayload, InstallState, LogLine, ProcessStats, Server, ServerStatus, SystemInfo,
    UpdateDetectedPayload,
};
use psm_database::Database;
use psm_platform::AppPaths;
use sysinfo::System;
use tokio::sync::watch;

use crate::discord_bot::DiscordBotService;
use crate::installation_manager::InstallationManager;
use crate::log_watcher::LogWatcherService;
use crate::process_manager::ProcessManager;
use crate::rcon::RconService;
use crate::scheduler::SchedulerService;
use crate::server_lifecycle::ServerLifecycleService;
use crate::steamcmd::SteamCmdService;
use crate::update_manager::UpdateManager;

/// Lightweight, cloneable context handle passed to services in place of `tauri::AppHandle`.
#[derive(Clone)]
pub struct ServiceContext {
    paths: AppPaths,
    events: EventBus,
    hub: Arc<OnceLock<Weak<ServiceHub>>>,
}

impl ServiceContext {
    pub fn new(paths: AppPaths, events: EventBus) -> Self {
        Self {
            paths,
            events,
            hub: Arc::new(OnceLock::new()),
        }
    }

    pub(crate) fn bind(&self, weak: Weak<ServiceHub>) {
        let _ = self.hub.set(weak);
    }

    pub fn paths(&self) -> &AppPaths {
        &self.paths
    }

    pub fn app_data_dir(&self) -> PathBuf {
        self.paths.data_dir().to_path_buf()
    }

    pub fn events(&self) -> &EventBus {
        &self.events
    }

    pub fn hub(&self) -> Option<Arc<ServiceHub>> {
        self.hub.get().and_then(Weak::upgrade)
    }

    pub fn require_hub(&self) -> AppResult<Arc<ServiceHub>> {
        self.hub()
            .ok_or_else(|| AppError::Initialization("ServiceHub is no longer active".to_string()))
    }

    /// Emits a typed domain event on the shared bounded event bus.
    pub fn emit(&self, event: AppEvent) {
        self.events.emit(event);
    }

    /// Converts legacy event names/payloads from extracted services into typed `AppEvent`s.
    pub fn emit_legacy<T: serde::Serialize>(&self, event_name: &str, payload: T) {
        let Ok(value) = serde_json::to_value(&payload) else {
            tracing::warn!(event_name, "Failed to serialize event payload");
            return;
        };

        let event = match event_name {
            "server-lifecycle" => parse_server_lifecycle(&value),
            "server-crash-loop" => value
                .as_i64()
                .map(|server_id| AppEvent::ServerCrashLoop { server_id }),
            "server-log" => parse_server_log(&value),
            "install-tick" => serde_json::from_value::<InstallState>(value)
                .ok()
                .map(AppEvent::InstallationProgress),
            "install-progress" => {
                let status = value
                    .get("status")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string();
                let progress = value
                    .get("progress")
                    .and_then(|v| v.as_f64())
                    .map(|v| v as f32);
                let bytes_downloaded = value
                    .get("bytesDownloaded")
                    .or_else(|| value.get("bytes_downloaded"))
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0);
                let bytes_total = value
                    .get("bytesTotal")
                    .or_else(|| value.get("bytes_total"))
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0);
                Some(AppEvent::ServerUpdateProgress(InstallProgressPayload {
                    progress,
                    status,
                    bytes_downloaded,
                    bytes_total,
                }))
            }
            "install-log" => {
                let server_id = value
                    .get("serverId")
                    .or_else(|| value.get("server_id"))
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0);
                let line = value
                    .get("line")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string();
                Some(AppEvent::InstallationLog { server_id, line })
            }
            "restore-progress" => {
                let server_id = value.get("server_id").and_then(|v| v.as_i64()).unwrap_or(0);
                let stage = value
                    .get("stage")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string();
                Some(AppEvent::BackupRestoreProgress { server_id, stage })
            }
            "rcon-status" => {
                let server_id = value.get("server_id").and_then(|v| v.as_i64()).unwrap_or(0);
                let connected = value
                    .get("connected")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                Some(AppEvent::RconStatusChanged {
                    server_id,
                    connected,
                })
            }
            "server-update-available" => {
                let server_id = value
                    .get("serverId")
                    .or_else(|| value.get("server_id"))
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0);
                let server_name = value
                    .get("serverName")
                    .or_else(|| value.get("server_name"))
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string();
                let current_version = value
                    .get("currentVersion")
                    .or_else(|| value.get("current_version"))
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string();
                let latest_version = value
                    .get("latestVersion")
                    .or_else(|| value.get("latest_version"))
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string();
                let release_time = value
                    .get("releaseTime")
                    .or_else(|| value.get("release_time"))
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string();
                Some(AppEvent::ServerUpdateAvailable(UpdateDetectedPayload {
                    server_id,
                    server_name,
                    current_version,
                    latest_version,
                    release_time,
                }))
            }
            "desktop-notification" => Some(AppEvent::Notification {
                level: NotificationLevel::Info,
                title: value
                    .get("title")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Palworld Server Manager")
                    .to_string(),
                message: value
                    .get("body")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string(),
                desktop: true,
            }),
            "in-app-notification" => {
                let level = match value.get("type").and_then(|v| v.as_str()).unwrap_or("info") {
                    "success" => NotificationLevel::Success,
                    "warning" => NotificationLevel::Warning,
                    "error" => NotificationLevel::Error,
                    _ => NotificationLevel::Info,
                };
                Some(AppEvent::Notification {
                    level,
                    title: "Palworld Server Manager".to_string(),
                    message: value
                        .get("message")
                        .and_then(|v| v.as_str())
                        .unwrap_or_default()
                        .to_string(),
                    desktop: false,
                })
            }
            "discord-bot-status-changed" => Some(AppEvent::DiscordStatusChanged {
                status: value.as_str().unwrap_or("offline").to_string(),
            }),
            _ => {
                tracing::debug!(event_name, "Ignoring unmapped legacy event name");
                None
            }
        };

        if let Some(ev) = event {
            self.events.emit(ev);
        }
    }
}

fn parse_server_lifecycle(value: &serde_json::Value) -> Option<AppEvent> {
    let server_id = value.get("server_id")?.as_i64()?;
    let event = value.get("event").and_then(|v| v.as_str())?;
    let timestamp = value
        .get("timestamp")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let reason = value
        .get("reason")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let exit_code = value
        .get("exit_code")
        .and_then(|v| v.as_i64())
        .map(|v| v as i32);
    let uptime_seconds = value.get("uptime_seconds").and_then(|v| v.as_u64());

    match event {
        "started" => Some(AppEvent::ServerStarted {
            server_id,
            timestamp,
        }),
        "stopped" => Some(AppEvent::ServerStopped {
            server_id,
            reason,
            exit_code,
            uptime_seconds,
            timestamp,
        }),
        "crashed" => Some(AppEvent::ServerCrashed {
            server_id,
            reason,
            exit_code,
            timestamp,
        }),
        _ => Some(AppEvent::ServerStatusChanged {
            server_id,
            status: match event {
                "starting" => ServerStatus::Starting,
                "stopping" => ServerStatus::Stopping,
                "restarting" => ServerStatus::Restarting,
                "updating" => ServerStatus::Updating,
                "online" => ServerStatus::Online,
                _ => ServerStatus::Stopped,
            },
        }),
    }
}

fn parse_server_log(value: &serde_json::Value) -> Option<AppEvent> {
    let server_id = value.get("server_id")?.as_i64()?;
    let timestamp = value
        .get("timestamp")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let level = value
        .get("level")
        .and_then(|v| v.as_str())
        .unwrap_or("info")
        .to_string();
    let message = value
        .get("message")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    Some(AppEvent::LogReceived {
        server_id,
        line: LogLine {
            timestamp,
            level,
            message,
            source: None,
        },
    })
}

/// Centralized owner of all native backend services.
pub struct ServiceHub {
    pub ctx: ServiceContext,
    pub db: Arc<Mutex<Database>>,
    pub sys: Arc<Mutex<System>>,
    pub process_manager: ProcessManager,
    pub log_watcher: LogWatcherService,
    pub scheduler: Arc<SchedulerService>,
    pub steamcmd: SteamCmdService,
    pub rcon: Arc<RconService>,
    pub installation_manager: Arc<InstallationManager>,
    pub update_manager: Arc<UpdateManager>,
    pub discord_bot: Arc<DiscordBotService>,
    pub lifecycle: ServerLifecycleService,
    shutdown_tx: watch::Sender<bool>,
    shutdown_rx: watch::Receiver<bool>,
    background_started: AtomicBool,
    safe_mode: bool,
}

impl ServiceHub {
    /// Initializes the database, constructs all services, and binds `Weak<ServiceHub>` handles.
    ///
    /// Never renames, deletes, or replaces `palworld_manager.db` on failure.
    pub fn initialize(paths: AppPaths, events: EventBus, safe_mode: bool) -> AppResult<Arc<Self>> {
        paths.ensure_dirs()?;
        let db = Database::new(paths.db_path())?;
        Self::from_database(paths, events, db, safe_mode)
    }

    /// Constructs `ServiceHub` from an already-opened and migrated primary `Database`.
    ///
    /// Opens a lightweight secondary connection for `InstallationManager` without repeating
    /// migrations, and avoids scanning all OS processes/disks during critical startup.
    pub fn from_database(
        paths: AppPaths,
        events: EventBus,
        db: Database,
        safe_mode: bool,
    ) -> AppResult<Arc<Self>> {
        let db_path = paths.db_path();
        let installer_db = Database::open_secondary(db_path)?;

        let mut sys = System::new_with_specifics(sysinfo::RefreshKind::nothing());
        sys.refresh_memory();
        sys.refresh_cpu_list(sysinfo::CpuRefreshKind::nothing());

        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let ctx = ServiceContext::new(paths.clone(), events);

        let hub = Arc::new_cyclic(|weak| {
            ctx.bind(weak.clone());
            Self {
                process_manager: ProcessManager::new(ctx.clone()),
                log_watcher: LogWatcherService::new(ctx.clone()),
                scheduler: Arc::new(SchedulerService::new(ctx.clone(), shutdown_rx.clone())),
                steamcmd: SteamCmdService::new(paths.data_dir().to_path_buf()),
                rcon: Arc::new(RconService::new()),
                installation_manager: Arc::new(InstallationManager::new(installer_db)),
                update_manager: Arc::new(UpdateManager::new(ctx.clone())),
                discord_bot: Arc::new(DiscordBotService::new(ctx.clone())),
                lifecycle: ServerLifecycleService::new(),
                ctx,
                db: Arc::new(Mutex::new(db)),
                sys: Arc::new(Mutex::new(sys)),
                shutdown_tx,
                shutdown_rx,
                background_started: AtomicBool::new(false),
                safe_mode,
            }
        });

        Ok(hub)
    }

    /// Returns whether deferred background services have already been started for this hub.
    pub fn background_started(&self) -> bool {
        self.background_started.load(Ordering::SeqCst)
    }

    /// Runs startup orphan recovery and launches background services at most once.
    /// Respects graceful shutdown cancellation and safe-mode restrictions.
    pub async fn start_deferred_services(self: &Arc<Self>) {
        if *self.shutdown_rx.borrow() {
            tracing::debug!("Skipping deferred services start because shutdown was requested");
            return;
        }
        if self.background_started.swap(true, Ordering::SeqCst) {
            tracing::debug!(
                "Deferred background services already started; ignoring duplicate call"
            );
            return;
        }

        // Recover stale server states using a blocking sysinfo check.
        let running_servers: Vec<(i64, String)> = {
            if let Ok(db) = self.db.lock() {
                db.get_all_servers()
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|s| {
                        matches!(
                            s.status,
                            ServerStatus::Running
                                | ServerStatus::Starting
                                | ServerStatus::Online
                                | ServerStatus::Restarting
                                | ServerStatus::Updating
                                | ServerStatus::Stopping
                        )
                    })
                    .map(|s| (s.id, s.install_path.to_string_lossy().to_string()))
                    .collect()
            } else {
                Vec::new()
            }
        };

        if !running_servers.is_empty() && !*self.shutdown_rx.borrow() {
            let sys_arc = self.sys.clone();
            let candidates = running_servers.clone();
            let os_pids: HashMap<i64, Option<u32>> = tokio::task::spawn_blocking(move || {
                let Ok(mut sys) = sys_arc.lock() else {
                    return HashMap::new();
                };
                sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
                candidates
                    .into_iter()
                    .map(|(id, install_path)| {
                        let install_path_lower = install_path.to_lowercase();
                        let os_pid = sys.processes().values().find_map(|p| {
                            let exe_path = p
                                .exe()
                                .map(|path| path.to_string_lossy().to_lowercase())
                                .unwrap_or_default();
                            let name = p.name().to_string_lossy().to_lowercase();
                            if (name.contains("palserver") || exe_path.contains("palserver"))
                                && crate::server_lifecycle::process_belongs_to_install_path(
                                    &exe_path,
                                    &install_path_lower,
                                )
                            {
                                Some(p.pid().as_u32())
                            } else {
                                None
                            }
                        });
                        (id, os_pid)
                    })
                    .collect()
            })
            .await
            .unwrap_or_default();

            if !*self.shutdown_rx.borrow() {
                for (server_id, install_path) in running_servers {
                    if os_pids.get(&server_id).copied().flatten().is_some() {
                        tracing::info!(server_id, "Restoring log watcher for running PalServer");
                        self.log_watcher.start_watching(server_id, &install_path);
                    } else {
                        tracing::warn!(
                            server_id,
                            "Resetting stale active server status to stopped (no matching OS process)"
                        );
                        if let Ok(db) = self.db.lock() {
                            let _ = db.update_server_status(server_id, "stopped");
                        }
                    }
                }
            }
        }

        if *self.shutdown_rx.borrow() {
            return;
        }

        if self.safe_mode {
            tracing::warn!("Safe mode enabled: skipping scheduler, Discord bot, and auto-start");
            return;
        }

        // Start Discord bot if explicitly enabled in settings.
        let bot_enabled = self
            .db
            .lock()
            .ok()
            .and_then(|db| db.get_setting("discord_bot_enabled").ok().flatten())
            .map(|v| v == "true")
            .unwrap_or(false);
        if bot_enabled && !*self.shutdown_rx.borrow() {
            let bot = self.discord_bot.clone();
            tokio::spawn(async move {
                let _ = bot.start().await;
            });
        }

        // Auto-start servers configured with auto_start=1.
        if !*self.shutdown_rx.borrow() {
            let hub_clone = self.clone();
            tokio::spawn(async move {
                if *hub_clone.shutdown_rx.borrow() {
                    return;
                }
                match crate::settings_service::auto_start_servers(&hub_clone).await {
                    Ok(count) if count > 0 => tracing::info!(count, "Auto-started server(s)"),
                    Ok(_) => {}
                    Err(e) => tracing::error!(error = %e, "Auto-start pass failed"),
                }
            });
        }

        if !*self.shutdown_rx.borrow() {
            self.scheduler.start();
        }
    }

    /// Backwards-compatible entry point delegating to `start_deferred_services`.
    pub async fn start_background_services(self: &Arc<Self>) {
        self.start_deferred_services().await;
    }

    /// Returns a shutdown watch receiver for background loops.
    pub fn shutdown_signal(&self) -> watch::Receiver<bool> {
        self.shutdown_rx.clone()
    }

    /// Returns whether safe mode was active at initialization.
    pub fn is_safe_mode(&self) -> bool {
        self.safe_mode
    }

    /// Returns a centralized system metrics snapshot via `spawn_blocking`.
    pub async fn system_metrics_snapshot(&self) -> AppResult<SystemInfo> {
        let sys_arc = self.sys.clone();
        tokio::task::spawn_blocking(move || {
            let mut sys = sys_arc
                .lock()
                .map_err(|e| AppError::Platform(format!("System monitor lock error: {}", e)))?;
            Ok(crate::system_analyzer::SystemAnalyzer::get_system_info_from(&mut sys))
        })
        .await
        .map_err(|e| AppError::Platform(format!("System metrics task failed: {}", e)))?
    }

    /// Collects host metrics (including host uptime) and verified process stats for the
    /// requested `(server_id, pid, install_path)` targets in a **single** `spawn_blocking`
    /// lock on the shared `System` instance (zero duplicate `sysinfo` scanners).
    ///
    /// Rejects any PID whose executable path no longer belongs to `install_path` to protect
    /// against OS PID reuse.
    pub async fn host_and_process_snapshot(
        &self,
        targets: Vec<(i64, u32, String)>,
    ) -> AppResult<(HostSnapshot, HashMap<i64, ProcessStats>)> {
        let sys_arc = self.sys.clone();
        tokio::task::spawn_blocking(move || {
            let mut sys = sys_arc
                .lock()
                .map_err(|e| AppError::Platform(format!("System monitor lock error: {}", e)))?;
            let info = crate::system_analyzer::SystemAnalyzer::get_system_info_from(&mut sys);
            let host_uptime_seconds = sysinfo::System::uptime();

            let mut proc_stats = HashMap::new();
            if !targets.is_empty() {
                let pids: Vec<sysinfo::Pid> = targets
                    .iter()
                    .map(|(_, pid, _)| sysinfo::Pid::from_u32(*pid))
                    .collect();
                sys.refresh_processes(sysinfo::ProcessesToUpdate::Some(&pids), true);
                let core_count = sys.cpus().len().max(1) as f32;

                for (server_id, pid, install_path) in targets {
                    let Some(process) = sys.process(sysinfo::Pid::from_u32(pid)) else {
                        continue;
                    };
                    let exe_path = process
                        .exe()
                        .map(|p| p.to_string_lossy().to_string())
                        .unwrap_or_default();
                    let name = process.name().to_string_lossy().to_lowercase();
                    // Verify process identity against expected executable & install path (guards PID reuse).
                    let looks_like_pal =
                        name.contains("palserver") || exe_path.to_lowercase().contains("palserver");
                    if !looks_like_pal
                        || !crate::server_lifecycle::process_belongs_to_install_path(
                            &exe_path,
                            &install_path,
                        )
                    {
                        continue;
                    }
                    let raw_cpu = process.cpu_usage();
                    let cpu_usage = if raw_cpu.is_finite() && raw_cpu >= 0.0 {
                        (raw_cpu / core_count).clamp(0.0, 100.0)
                    } else {
                        0.0
                    };
                    proc_stats.insert(
                        server_id,
                        ProcessStats {
                            pid,
                            cpu_usage,
                            memory_mb: process.memory() / 1024 / 1024,
                            uptime_seconds: process.run_time(),
                            thread_count: 0,
                        },
                    );
                }
            }

            Ok((
                HostSnapshot {
                    info,
                    host_uptime_seconds,
                },
                proc_stats,
            ))
        })
        .await
        .map_err(|e| AppError::Platform(format!("Host/process metrics task failed: {}", e)))?
    }

    /// Returns verified `(server_id, pid, install_path)` pairs for locally tracked servers.
    pub fn tracked_process_targets(&self, servers: &[Server]) -> Vec<(i64, u32, String)> {
        servers
            .iter()
            .filter(|s| !s.is_remote)
            .filter_map(|s| {
                let pid = self.process_manager.get_server_pid(s.id)?;
                Some((s.id, pid, s.install_path.to_string_lossy().to_string()))
            })
            .collect()
    }

    /// Queries disk free/total space for the requested server install directories.
    /// Intended for infrequent refreshes (every 30–60s).
    pub async fn disk_space_snapshot(
        &self,
        server_paths: Vec<(i64, PathBuf)>,
    ) -> AppResult<Vec<DiskVolumeSnapshot>> {
        tokio::task::spawn_blocking(move || {
            let disks = sysinfo::Disks::new_with_refreshed_list();
            let mut results = Vec::with_capacity(server_paths.len());
            for (server_id, path) in server_paths {
                let mut best_len = 0usize;
                let mut found: Option<(u64, u64)> = None;
                for disk in &disks {
                    let mount = disk.mount_point();
                    if path.starts_with(mount) {
                        let len = mount.to_string_lossy().len();
                        if len >= best_len {
                            best_len = len;
                            found = Some((disk.available_space(), disk.total_space()));
                        }
                    }
                }
                if let Some((available_bytes, total_bytes)) = found {
                    results.push(DiskVolumeSnapshot {
                        server_id,
                        available_bytes,
                        total_bytes,
                    });
                }
            }
            Ok(results)
        })
        .await
        .map_err(|e| AppError::Platform(format!("Disk snapshot task failed: {}", e)))?
    }

    /// Stops manager background workers cleanly WITHOUT terminating running Palworld servers.
    pub async fn shutdown(&self) {
        tracing::info!("Shutting down manager background services (PalServers remain untouched)");
        self.ctx.emit(AppEvent::ShutdownRequested);
        let _ = self.shutdown_tx.send(true);
        self.scheduler.stop();
        self.log_watcher.stop_all();
        if self.discord_bot.is_running().await {
            let _ = self.discord_bot.stop().await;
        }
    }
}

/// Host metrics snapshot paired with OS uptime seconds.
#[derive(Debug, Clone)]
pub struct HostSnapshot {
    pub info: SystemInfo,
    pub host_uptime_seconds: u64,
}

/// Verified volume space snapshot for a server installation directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiskVolumeSnapshot {
    pub server_id: i64,
    pub available_bytes: u64,
    pub total_bytes: u64,
}

/// Convenience compatibility alias while migrated modules transition names.
pub type AppState = ServiceHub;
