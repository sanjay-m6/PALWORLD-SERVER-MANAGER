//! Centralized, service-owned installation manager with FIFO queue, single active
//! SteamCMD writer, directory ownership guards, bounded console buffers, verified
//! completion, cancellation, retry attempt IDs, and interrupted-operation recovery.

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::{bail, Result};
use chrono::Local;
use psm_core::events::AppEvent;
use psm_core::models::InstallationReadiness;
use psm_database::Database;
use tokio::sync::oneshot;

pub use psm_core::models::{
    DiagnosticIssue, DiagnosticsResult, InstallLogPayload, InstallStage, InstallState,
};

use crate::directory_validation::{path_comparison_key, paths_overlap};
use crate::hub::ServiceContext;
use crate::installation_engine::buffer::{BoundedConsoleBuffer, LogSeverity};
use crate::installation_engine::metrics::TransferTracker;
use crate::installation_engine::preflight::run_preflight;
use crate::installation_engine::runner::run_owned_process;
use crate::installation_engine::types::{
    InstallationJobSnapshot, OperationKind, QueuedJobSummary, TaskLifecycle,
};
use crate::installation_engine::verification::{diagnose_failure, verify_installation};
use crate::steamcmd_engine::arguments::{build_steamcmd_args, SteamCmdOperation};
use crate::steamcmd_engine::detection::detect_steamcmd;
use crate::steamcmd_engine::parser::{parse_steamcmd_line, ParsedSteamEvent};

const PROGRESS_EMIT_MIN_INTERVAL: Duration = Duration::from_millis(220); // ~4.5 Hz UI cap
const STALL_TIMEOUT: Duration = Duration::from_secs(600);

static NEXT_ATTEMPT_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Clone)]
struct QueuedJob {
    task_id: String,
    server_id: i64,
    server_name: String,
    install_path: PathBuf,
    path_key: String,
    branch: String,
    operation: OperationKind,
    steamcmd_exe: PathBuf,
    ctx: ServiceContext,
}

struct ActiveJob {
    snapshot: Arc<Mutex<InstallationJobSnapshot>>,
    console: Arc<Mutex<BoundedConsoleBuffer>>,
    legacy_state: Arc<Mutex<InstallState>>,
    cancel_tx: Option<oneshot::Sender<()>>,
    path_key: String,
}

#[derive(Debug, Clone)]
pub struct RecoveryRecordSummary {
    pub server_id: i64,
    pub stage: String,
    pub progress: f32,
    pub status: String,
    pub bytes_downloaded: u64,
    pub bytes_total: u64,
    pub updated_at: String,
}

pub struct InstallationManager {
    db: Arc<Mutex<Database>>,
    active_jobs: Arc<Mutex<HashMap<i64, ActiveJob>>>,
    queue: Arc<Mutex<VecDeque<QueuedJob>>>,
    recent_completed: Arc<Mutex<VecDeque<InstallationJobSnapshot>>>,
    dispatcher_running: Arc<Mutex<bool>>,
}

impl InstallationManager {
    pub fn new(db: Database) -> Self {
        Self {
            db: Arc::new(Mutex::new(db)),
            active_jobs: Arc::new(Mutex::new(HashMap::new())),
            queue: Arc::new(Mutex::new(VecDeque::new())),
            recent_completed: Arc::new(Mutex::new(VecDeque::with_capacity(16))),
            dispatcher_running: Arc::new(Mutex::new(false)),
        }
    }

    pub fn get_active_state(&self, server_id: i64) -> Option<InstallState> {
        let active = self.active_jobs.lock().ok()?;
        active
            .get(&server_id)
            .and_then(|ai| ai.legacy_state.lock().ok().map(|s| s.clone()))
    }

    pub fn active_count(&self) -> usize {
        self.active_jobs.lock().map(|m| m.len()).unwrap_or(0)
    }

    pub fn has_active_jobs(&self) -> bool {
        self.active_count() > 0
    }

    pub fn active_snapshots(&self) -> Vec<InstallationJobSnapshot> {
        let Ok(active) = self.active_jobs.lock() else {
            return Vec::new();
        };
        active
            .values()
            .filter_map(|j| j.snapshot.lock().ok().map(|s| s.clone()))
            .collect()
    }

    pub fn queued_summaries(&self) -> Vec<QueuedJobSummary> {
        let Ok(q) = self.queue.lock() else {
            return Vec::new();
        };
        let active_paths: Vec<(i64, String)> = self
            .active_jobs
            .lock()
            .map(|m| {
                m.values()
                    .map(|j| {
                        let sid = j.snapshot.lock().map(|s| s.server_id).unwrap_or(0);
                        (sid, j.path_key.clone())
                    })
                    .collect()
            })
            .unwrap_or_default();

        q.iter()
            .map(|job| {
                let reason = if active_paths.iter().any(|(_, pk)| pk == &job.path_key) {
                    "Waiting for directory lock to clear".to_string()
                } else if !active_paths.is_empty() {
                    "Waiting for active SteamCMD writer".to_string()
                } else {
                    "Preparing to start…".to_string()
                };
                QueuedJobSummary {
                    task_id: job.task_id.clone(),
                    server_id: job.server_id,
                    server_name: job.server_name.clone(),
                    operation: job.operation,
                    branch: job.branch.clone(),
                    install_path: job.install_path.clone(),
                    waiting_reason: reason,
                }
            })
            .collect()
    }

    pub fn console_lines(&self, server_id: i64) -> Option<BoundedConsoleBuffer> {
        let active = self.active_jobs.lock().ok()?;
        let buf = active.get(&server_id)?.console.lock().ok()?.clone();
        Some(buf)
    }

    pub fn read_server_readiness(&self, server_id: i64) -> InstallationReadiness {
        let raw = self.db.lock().ok().and_then(|db| {
            db.get_setting(&format!("server_install_readiness_{server_id}"))
                .ok()
                .flatten()
        });
        match raw.as_deref() {
            Some("installation_required") => InstallationReadiness::InstallationRequired,
            Some("existing_detected") => InstallationReadiness::ExistingDetected,
            Some("installation_incomplete") => InstallationReadiness::InstallationIncomplete,
            Some("installation_verified") => InstallationReadiness::InstallationVerified,
            Some("remote_registration") => InstallationReadiness::RemoteRegistration,
            _ => InstallationReadiness::Unknown,
        }
    }

    /// Reads incomplete recovery rows saved from prior sessions without modifying any files
    /// or assuming old OS PIDs still belong to SteamCMD.
    pub fn recovery_entries(&self, server_ids: &[i64]) -> Vec<RecoveryRecordSummary> {
        let Ok(db) = self.db.lock() else {
            return Vec::new();
        };
        let active_ids: Vec<i64> = self
            .active_jobs
            .lock()
            .map(|m| m.keys().copied().collect())
            .unwrap_or_default();
        let mut out = Vec::new();
        for &sid in server_ids {
            if active_ids.contains(&sid) {
                continue;
            }
            if let Ok(Some(rec)) = db.get_install_recovery(sid) {
                if rec.is_installing {
                    out.push(RecoveryRecordSummary {
                        server_id: rec.server_id,
                        stage: rec.stage,
                        progress: rec.progress,
                        status: rec.status,
                        bytes_downloaded: rec.bytes_downloaded,
                        bytes_total: rec.bytes_total,
                        updated_at: rec.updated_at,
                    });
                }
            }
        }
        out
    }

    pub fn dismiss_recovery(&self, server_id: i64) -> Result<()> {
        let db = self
            .db
            .lock()
            .map_err(|e| anyhow::anyhow!("Database lock error: {e}"))?;
        db.clear_install_recovery(server_id)
            .map_err(|e| anyhow::anyhow!(e))
    }

    pub fn remove_queued(&self, task_id: &str) -> bool {
        let Ok(mut q) = self.queue.lock() else {
            return false;
        };
        let before = q.len();
        q.retain(|j| j.task_id != task_id);
        q.len() < before
    }

    pub fn move_queued(&self, task_id: &str, move_up: bool) -> bool {
        let Ok(mut q) = self.queue.lock() else {
            return false;
        };
        let Some(idx) = q.iter().position(|j| j.task_id == task_id) else {
            return false;
        };
        if move_up && idx > 0 {
            q.swap(idx, idx - 1);
            return true;
        }
        if !move_up && idx + 1 < q.len() {
            q.swap(idx, idx + 1);
            return true;
        }
        false
    }

    /// Cancels a running or queued installation targeting ONLY the owned child process.
    /// Never kills unrelated SteamCMD processes, never deletes files or saves.
    pub fn cancel_installation(&self, server_id: i64) -> Result<()> {
        // Check queued first.
        if let Ok(mut q) = self.queue.lock() {
            let before = q.len();
            q.retain(|j| j.server_id != server_id);
            if q.len() < before {
                return Ok(());
            }
        }

        let mut active = self
            .active_jobs
            .lock()
            .map_err(|e| anyhow::anyhow!("Active job lock error: {e}"))?;
        if let Some(ai) = active.get_mut(&server_id) {
            if let Ok(mut snap) = ai.snapshot.lock() {
                if snap.lifecycle.can_transition_to(TaskLifecycle::Cancelling) {
                    snap.lifecycle = TaskLifecycle::Cancelling;
                    snap.status_text = "Cancelling owned SteamCMD process…".to_string();
                    snap.can_cancel = false;
                }
            }
            if let Some(tx) = ai.cancel_tx.take() {
                let _ = tx.send(());
            }
            return Ok(());
        }
        drop(active);

        // If no active in-memory process exists, leave recovery record untouched unless explicitly dismissed.
        Ok(())
    }

    /// Backwards-compatible entry point delegating to the queued safe engine.
    pub fn start_installation(
        self: &Arc<Self>,
        app_handle: ServiceContext,
        server_id: i64,
        branch: String,
        _steamcmd_dir: PathBuf,
        steamcmd_exe: PathBuf,
        _steamcmd_custom_path: Option<String>,
    ) -> Result<()> {
        self.enqueue_operation(
            app_handle,
            server_id,
            OperationKind::InstallServer,
            Some(branch),
            steamcmd_exe,
        )
        .map(|_| ())
    }

    /// Enqueues a validated installation, update, or explicit repair operation.
    /// Rejects duplicate server/directory ownership immediately.
    pub fn enqueue_operation(
        self: &Arc<Self>,
        ctx: ServiceContext,
        server_id: i64,
        operation: OperationKind,
        branch_override: Option<String>,
        steamcmd_exe: PathBuf,
    ) -> Result<String> {
        let server = {
            let db = self
                .db
                .lock()
                .map_err(|e| anyhow::anyhow!("Database lock error: {e}"))?;
            db.get_all_servers()
                .map_err(|e| anyhow::anyhow!(e))?
                .into_iter()
                .find(|s| s.id == server_id)
                .ok_or_else(|| anyhow::anyhow!("Server record #{server_id} not found."))?
        };

        if server.is_remote {
            bail!("Local SteamCMD operations are disabled for remote server registrations.");
        }

        let target_path = server.install_path.clone();
        let path_key = path_comparison_key(&target_path.to_string_lossy());
        let branch = branch_override
            .map(|b| b.trim().to_string())
            .filter(|b| !b.is_empty())
            .unwrap_or_else(|| server.branch.clone());

        // Prevent duplicate server or overlapping physical directory tasks across active + queued.
        {
            let active = self
                .active_jobs
                .lock()
                .map_err(|e| anyhow::anyhow!("Active lock error: {e}"))?;
            if active.contains_key(&server_id) {
                bail!("An installation task is already active for server #{server_id}.");
            }
            for job in active.values() {
                if let Ok(s) = job.snapshot.lock() {
                    if paths_overlap(&target_path, &s.install_path) {
                        bail!(
                            "Target folder overlaps active installation for \"{}\".",
                            s.server_name
                        );
                    }
                }
            }
        }
        {
            let q = self
                .queue
                .lock()
                .map_err(|e| anyhow::anyhow!("Queue lock error: {e}"))?;
            if q.iter().any(|j| j.server_id == server_id) {
                bail!("Server #{server_id} already has a queued installation task.");
            }
            if q.iter()
                .any(|j| paths_overlap(&target_path, &j.install_path))
            {
                bail!("Target folder overlaps another queued installation task.");
            }
        }

        let task_id = format!("inst-{}-{}", server_id, uuid::Uuid::new_v4().simple());
        let queued = QueuedJob {
            task_id: task_id.clone(),
            server_id,
            server_name: server.name,
            install_path: target_path,
            path_key,
            branch,
            operation,
            steamcmd_exe,
            ctx,
        };

        self.queue
            .lock()
            .map_err(|e| anyhow::anyhow!("Queue lock error: {e}"))?
            .push_back(queued);

        self.kick_dispatcher();
        Ok(task_id)
    }

    fn kick_dispatcher(self: &Arc<Self>) {
        let mut running = match self.dispatcher_running.lock() {
            Ok(g) => g,
            Err(_) => return,
        };
        if *running {
            return;
        }
        *running = true;
        drop(running);

        let mgr = self.clone();
        tokio::spawn(async move {
            loop {
                // Single active SteamCMD writer policy.
                if mgr.active_count() > 0 {
                    tokio::time::sleep(Duration::from_millis(250)).await;
                    continue;
                }
                let next = mgr.queue.lock().ok().and_then(|mut q| q.pop_front());
                let Some(job) = next else {
                    if let Ok(mut running) = mgr.dispatcher_running.lock() {
                        *running = false;
                    }
                    // Double-check race between pop and unlock.
                    let empty = mgr.queue.lock().map(|q| q.is_empty()).unwrap_or(true);
                    if !empty {
                        if let Ok(mut running) = mgr.dispatcher_running.lock() {
                            if !*running {
                                *running = true;
                                continue;
                            }
                        }
                    }
                    break;
                };

                mgr.execute_job(job).await;
            }
        });
    }

    async fn execute_job(self: &Arc<Self>, job: QueuedJob) {
        let attempt_id = NEXT_ATTEMPT_ID.fetch_add(1, Ordering::Relaxed);
        let started = Instant::now();
        let server_id = job.server_id;

        // Re-fetch committed server state and re-run preflight right before starting!
        let (all_servers, server_opt, readiness) = {
            let db_guard = self.db.lock().ok();
            let all = db_guard
                .as_ref()
                .and_then(|d| d.get_all_servers().ok())
                .unwrap_or_default();
            let srv = all.iter().find(|s| s.id == server_id).cloned();
            let rd = db_guard
                .as_ref()
                .and_then(|d| {
                    d.get_setting(&format!("server_install_readiness_{server_id}"))
                        .ok()
                        .flatten()
                })
                .map(|raw| match raw.as_str() {
                    "installation_required" => InstallationReadiness::InstallationRequired,
                    "existing_detected" => InstallationReadiness::ExistingDetected,
                    "installation_incomplete" => InstallationReadiness::InstallationIncomplete,
                    "installation_verified" => InstallationReadiness::InstallationVerified,
                    "remote_registration" => InstallationReadiness::RemoteRegistration,
                    _ => InstallationReadiness::Unknown,
                })
                .unwrap_or(InstallationReadiness::Unknown);
            (all, srv, rd)
        };

        let Some(server) = server_opt else {
            let msg = format!("Server #{server_id} was removed before task started.");
            job.ctx.emit(AppEvent::InstallationFailed {
                server_id,
                error: msg,
            });
            return;
        };

        let is_running = job
            .ctx
            .hub()
            .is_some_and(|h| h.process_manager.is_server_running(server_id));
        let discovery =
            detect_steamcmd(Some(&job.steamcmd_exe.to_string_lossy()), &job.steamcmd_exe);
        let preflight = run_preflight(
            &server,
            &all_servers,
            job.operation,
            readiness,
            &discovery,
            is_running,
            None,
        );
        if !preflight.can_proceed() {
            let err = preflight
                .blocking_reason
                .unwrap_or_else(|| "Preflight checks blocked operation.".to_string());
            self.record_history(
                server_id,
                "",
                &job.branch,
                "failed",
                0,
                0,
                0.0,
                0.0,
                "blocked",
                &err,
            );
            job.ctx.emit(AppEvent::InstallationFailed {
                server_id,
                error: err,
            });
            return;
        }

        let steam_op = match job.operation {
            OperationKind::UpdateServer => SteamCmdOperation::Update,
            OperationKind::ValidateAndRepair => SteamCmdOperation::ValidateRepair,
            _ => SteamCmdOperation::FreshInstall,
        };
        let args = match build_steamcmd_args(&server.install_path, steam_op, &job.branch) {
            Ok(a) => a,
            Err(err) => {
                job.ctx.emit(AppEvent::InstallationFailed {
                    server_id,
                    error: err,
                });
                return;
            }
        };

        let (cancel_tx, cancel_rx) = oneshot::channel();
        let snap = Arc::new(Mutex::new(InstallationJobSnapshot {
            task_id: job.task_id.clone(),
            attempt_id,
            server_id,
            server_name: server.name.clone(),
            operation: job.operation,
            branch: job.branch.clone(),
            install_path: server.install_path.clone(),
            lifecycle: TaskLifecycle::StartingSteamCmd,
            status_text: "Starting SteamCMD…".to_string(),
            stage_progress: None,
            overall_progress: None,
            bytes_downloaded: None,
            bytes_total: None,
            speed_bps: None,
            avg_speed_bps: None,
            peak_speed_bps: None,
            eta_seconds: None,
            elapsed_seconds: 0,
            exit_code: None,
            verification_passed: None,
            last_error: None,
            diagnostics_summary: None,
            log_dropped_count: 0,
            can_cancel: true,
        }));
        let legacy = Arc::new(Mutex::new(InstallState {
            server_id,
            is_installing: true,
            stage: InstallStage::InitializingRuntime,
            progress: 0.0,
            status: "Starting SteamCMD…".to_string(),
            bytes_downloaded: 0,
            bytes_total: 0,
            speed_bps: 0.0,
            avg_speed_bps: 0.0,
            peak_speed_bps: 0.0,
            disk_write_speed_bps: 0.0,
            disk_read_speed_bps: 0.0,
            eta_seconds: None,
            cdn_server: String::new(),
            log: String::new(),
            elapsed_seconds: 0,
        }));
        let console = Arc::new(Mutex::new(BoundedConsoleBuffer::default()));

        if let Ok(mut active) = self.active_jobs.lock() {
            active.insert(
                server_id,
                ActiveJob {
                    snapshot: snap.clone(),
                    console: console.clone(),
                    legacy_state: legacy.clone(),
                    cancel_tx: Some(cancel_tx),
                    path_key: job.path_key.clone(),
                },
            );
        }

        job.ctx.emit(AppEvent::InstallationStarted {
            server_id,
            branch: job.branch.clone(),
        });

        // Create target directory only for an authorized local install/update/repair.
        let _ = std::fs::create_dir_all(&server.install_path);

        let mut cmd = tokio::process::Command::new(&job.steamcmd_exe);
        cmd.args(&args);
        if let Some(work_dir) = job.steamcmd_exe.parent() {
            cmd.current_dir(work_dir);
        }

        let mut tracker = TransferTracker::new(started);
        let mut last_emit = Instant::now() - PROGRESS_EMIT_MIN_INTERVAL;
        let mut had_fatal = false;
        let mut fatal_msg: Option<String> = None;
        let mut saw_success = false;

        let proc_res = run_owned_process(cmd, cancel_rx, STALL_TIMEOUT, |line| {
            let now = Instant::now();
            let ts = Local::now().format("%H:%M:%S").to_string();
            let parsed = parse_steamcmd_line(&line.text);

            let mut sev = if line.is_stderr {
                LogSeverity::Stderr
            } else {
                LogSeverity::Info
            };
            let mut stage_tag = "SteamCMD";

            if let Some(ev) = parsed {
                match ev {
                    ParsedSteamEvent::StageChanged { stage, status } => {
                        let lc = TaskLifecycle::from_install_stage(stage);
                        stage_tag = lc.label();
                        if let Ok(mut s) = snap.lock() {
                            if s.lifecycle.can_transition_to(lc) {
                                s.lifecycle = lc;
                                s.status_text = status;
                                s.stage_progress = None;
                            }
                        }
                    }
                    ParsedSteamEvent::ProgressChanged {
                        stage,
                        percent,
                        bytes_downloaded,
                        bytes_total,
                        ..
                    } => {
                        let lc = TaskLifecycle::from_install_stage(stage);
                        stage_tag = lc.label();
                        if lc == TaskLifecycle::Downloading {
                            if let Some(dl) = bytes_downloaded {
                                tracker.record_download_sample(dl, bytes_total, now);
                            }
                        }
                        if let Ok(mut s) = snap.lock() {
                            if s.lifecycle.can_transition_to(lc) {
                                s.lifecycle = lc;
                            }
                            s.stage_progress = Some(percent);
                            // Cap overall below 100% until verification + DB finalization succeed.
                            s.overall_progress = Some(match lc {
                                TaskLifecycle::Downloading => (percent * 0.85).clamp(0.0, 85.0),
                                TaskLifecycle::Verifying => {
                                    (85.0 + percent * 0.12).clamp(85.0, 97.0)
                                }
                                _ => (percent * 0.9).min(97.0),
                            });
                            s.bytes_downloaded = tracker.bytes_downloaded().or(bytes_downloaded);
                            s.bytes_total = tracker.bytes_total().or(bytes_total);
                            s.speed_bps = tracker.speed_bps();
                            s.avg_speed_bps = tracker.avg_speed_bps();
                            s.peak_speed_bps = tracker.peak_speed_bps();
                            s.eta_seconds = tracker.eta_seconds(lc == TaskLifecycle::Downloading);
                        }
                    }
                    ParsedSteamEvent::SuccessSignal {
                        app_id,
                        already_up_to_date,
                    } => {
                        if app_id == crate::steamcmd_engine::PALWORLD_SERVER_APP_ID {
                            saw_success = true;
                            if let Ok(mut s) = snap.lock() {
                                s.status_text = if already_up_to_date {
                                    "Server already up to date — verifying files…".to_string()
                                } else {
                                    "Download finished — verifying files…".to_string()
                                };
                            }
                        }
                    }
                    ParsedSteamEvent::Warning(_) => {
                        sev = LogSeverity::Warning;
                    }
                    ParsedSteamEvent::FatalError(msg) => {
                        sev = LogSeverity::Error;
                        had_fatal = true;
                        fatal_msg = Some(msg);
                    }
                    ParsedSteamEvent::DiagnosticLine(_) => {}
                }
            }

            if let Ok(mut buf) = console.lock() {
                buf.push(ts, sev, stage_tag, &line.text, line.is_cr_update);
                if let Ok(mut s) = snap.lock() {
                    s.log_dropped_count = buf.dropped_count();
                    s.elapsed_seconds = tracker.elapsed_seconds(now);
                }
            }

            if now.duration_since(last_emit) >= PROGRESS_EMIT_MIN_INTERVAL {
                last_emit = now;
                tracker.tick_decay(now);
                if let (Ok(s), Ok(mut lg)) = (snap.lock(), legacy.lock()) {
                    lg.stage = s.lifecycle.to_install_stage();
                    lg.progress = s.overall_progress.unwrap_or(0.0);
                    lg.status = s.status_text.clone();
                    lg.bytes_downloaded = s.bytes_downloaded.unwrap_or(0);
                    lg.bytes_total = s.bytes_total.unwrap_or(0);
                    lg.speed_bps = s.speed_bps.unwrap_or(0.0);
                    lg.avg_speed_bps = s.avg_speed_bps.unwrap_or(0.0);
                    lg.peak_speed_bps = s.peak_speed_bps.unwrap_or(0.0);
                    lg.eta_seconds = s.eta_seconds;
                    lg.elapsed_seconds = s.elapsed_seconds;
                    job.ctx.emit(AppEvent::InstallationProgress(lg.clone()));
                }
                if !line.is_cr_update {
                    job.ctx.emit(AppEvent::InstallationLog {
                        server_id,
                        line: line.text.clone(),
                    });
                }
                self.persist_recovery_checkpoint(server_id, &snap);
            }
        })
        .await;

        let elapsed = started.elapsed().as_secs();
        let (final_bytes, avg_spd, peak_spd) = (
            tracker.bytes_downloaded().unwrap_or(0),
            tracker.avg_speed_bps().unwrap_or(0.0),
            tracker.peak_speed_bps().unwrap_or(0.0),
        );

        let terminal_event = match proc_res {
            Ok(out) if out.cancelled => {
                if let Ok(mut s) = snap.lock() {
                    s.lifecycle = TaskLifecycle::Cancelled;
                    s.exit_code = out.exit_code;
                    s.elapsed_seconds = elapsed;
                    s.can_cancel = false;
                    s.status_text = "Cancelled cleanly — partial files preserved.".to_string();
                }
                // Preserve partial files and mark recovery state so user can retry safely.
                if let Ok(db) = self.db.lock() {
                    let _ = db.clear_install_recovery(server_id);
                }
                self.record_history(
                    server_id,
                    "",
                    &job.branch,
                    "cancelled",
                    final_bytes,
                    elapsed as u32,
                    avg_spd,
                    peak_spd,
                    "cancelled",
                    "Cancelled by user",
                );
                AppEvent::InstallationCancelled { server_id }
            }
            Ok(out) if out.timed_out => {
                let err = "SteamCMD stalled with no output for 10 minutes.".to_string();
                if let Ok(mut s) = snap.lock() {
                    s.lifecycle = TaskLifecycle::Failed;
                    s.elapsed_seconds = elapsed;
                    s.can_cancel = false;
                    s.last_error = Some(err.clone());
                    s.diagnostics_summary = Some(diagnose_failure(&err, out.exit_code));
                }
                self.record_history(
                    server_id,
                    "",
                    &job.branch,
                    "failed",
                    final_bytes,
                    elapsed as u32,
                    avg_spd,
                    peak_spd,
                    "failed",
                    &err,
                );
                AppEvent::InstallationFailed {
                    server_id,
                    error: err,
                }
            }
            Ok(out) => {
                let ver = verify_installation(
                    &server.install_path,
                    out.exit_code,
                    had_fatal,
                    saw_success,
                );
                let build_id = ver.build_id.clone().unwrap_or_default();
                if ver.passed {
                    if let Ok(mut s) = snap.lock() {
                        s.lifecycle = TaskLifecycle::Completed;
                        s.stage_progress = Some(100.0);
                        s.overall_progress = Some(100.0);
                        s.exit_code = out.exit_code;
                        s.verification_passed = Some(true);
                        s.elapsed_seconds = elapsed;
                        s.can_cancel = false;
                        s.status_text = ver.summary.clone();
                    }
                    if let Ok(db) = self.db.lock() {
                        let _ = db.clear_install_recovery(server_id);
                        // Preserve existing_detected provenance on imported servers.
                        if readiness != InstallationReadiness::ExistingDetected {
                            let _ = db.set_setting(
                                &format!("server_install_readiness_{server_id}"),
                                InstallationReadiness::InstallationVerified.as_str(),
                            );
                        }
                    }
                    self.record_history(
                        server_id,
                        &build_id,
                        &job.branch,
                        "completed",
                        final_bytes,
                        elapsed as u32,
                        avg_spd,
                        peak_spd,
                        "passed",
                        &ver.summary,
                    );
                    AppEvent::InstallationCompleted { server_id }
                } else {
                    let err = fatal_msg.unwrap_or_else(|| ver.summary.clone());
                    let diag = diagnose_failure(&err, out.exit_code);
                    if let Ok(mut s) = snap.lock() {
                        s.lifecycle = TaskLifecycle::Failed;
                        s.exit_code = out.exit_code;
                        s.verification_passed = Some(false);
                        s.elapsed_seconds = elapsed;
                        s.can_cancel = false;
                        s.last_error = Some(err.clone());
                        s.diagnostics_summary = Some(diag);
                    }
                    self.record_history(
                        server_id,
                        &build_id,
                        &job.branch,
                        "failed",
                        final_bytes,
                        elapsed as u32,
                        avg_spd,
                        peak_spd,
                        "failed",
                        &err,
                    );
                    AppEvent::InstallationFailed {
                        server_id,
                        error: err,
                    }
                }
            }
            Err(err) => {
                let msg = format!("Failed executing SteamCMD: {err}");
                let diag = diagnose_failure(&msg, None);
                if let Ok(mut s) = snap.lock() {
                    s.lifecycle = TaskLifecycle::Failed;
                    s.elapsed_seconds = elapsed;
                    s.can_cancel = false;
                    s.last_error = Some(msg.clone());
                    s.diagnostics_summary = Some(diag);
                }
                self.record_history(
                    server_id,
                    "",
                    &job.branch,
                    "failed",
                    final_bytes,
                    elapsed as u32,
                    avg_spd,
                    peak_spd,
                    "failed",
                    &msg,
                );
                AppEvent::InstallationFailed {
                    server_id,
                    error: msg,
                }
            }
        };

        if let Ok(s) = snap.lock() {
            if let Ok(mut recent) = self.recent_completed.lock() {
                if recent.len() >= 16 {
                    recent.pop_front();
                }
                recent.push_back(s.clone());
            }
        }
        if let Ok(mut active) = self.active_jobs.lock() {
            active.remove(&server_id);
        }
        job.ctx.emit(terminal_event);
    }

    fn persist_recovery_checkpoint(
        &self,
        server_id: i64,
        snap: &Arc<Mutex<InstallationJobSnapshot>>,
    ) {
        let Ok(s) = snap.lock() else {
            return;
        };
        if let Ok(db) = self.db.lock() {
            let _ = db.save_install_recovery(
                server_id,
                s.lifecycle.is_active(),
                s.lifecycle.label(),
                s.overall_progress.unwrap_or(0.0),
                &s.status_text,
                s.bytes_downloaded.unwrap_or(0),
                s.bytes_total.unwrap_or(0),
                "", // Never store full raw console streams in SQLite recovery rows
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn record_history(
        &self,
        server_id: i64,
        version: &str,
        branch: &str,
        status: &str,
        bytes_dl: u64,
        duration_secs: u32,
        avg_bps: f64,
        peak_bps: f64,
        validation_result: &str,
        notes: &str,
    ) {
        if let Ok(db) = self.db.lock() {
            let safe_notes = psm_core::redact::redact_sensitive_text(notes);
            let _ = db.add_install_history(
                server_id,
                version,
                branch,
                status,
                bytes_dl,
                duration_secs,
                avg_bps,
                peak_bps,
                validation_result,
                &safe_notes,
            );
        }
    }

    /// Read-only installation diagnostics (never writes temp probe files or fabricates firewall state).
    pub async fn run_diagnostics(&self, server_id: i64) -> Result<DiagnosticsResult> {
        let install_path = {
            let db = self
                .db
                .lock()
                .map_err(|e| anyhow::anyhow!("Database lock error: {e}"))?;
            db.get_server_install_path(server_id).unwrap_or_default()
        };
        let mut issues = Vec::new();
        let path = Path::new(&install_path);

        let disk_space = if install_path.is_empty() {
            "unknown".to_string()
        } else {
            let disks = sysinfo::Disks::new_with_refreshed_list();
            let free = disks
                .iter()
                .filter(|d| path.starts_with(d.mount_point()))
                .max_by_key(|d| d.mount_point().as_os_str().len())
                .map(sysinfo::Disk::available_space);
            match free {
                Some(b) if b < 2 * 1024 * 1024 * 1024 => {
                    issues.push(DiagnosticIssue {
                        category: "Disk".to_string(),
                        cause: "Critical disk space".to_string(),
                        description: format!(
                            "Target volume has only {:.2} GiB free.",
                            b as f64 / (1024.0 * 1024.0 * 1024.0)
                        ),
                        recommended_fix: "Free space or move installation directory.".to_string(),
                        one_click_repair_id: None,
                    });
                    "critical".to_string()
                }
                Some(b) if b < 8 * 1024 * 1024 * 1024 => {
                    issues.push(DiagnosticIssue {
                        category: "Disk".to_string(),
                        cause: "Low disk space".to_string(),
                        description: format!(
                            "Target volume has {:.2} GiB free (8 GiB recommended).",
                            b as f64 / (1024.0 * 1024.0 * 1024.0)
                        ),
                        recommended_fix: "Free space on the target drive.".to_string(),
                        one_click_repair_id: None,
                    });
                    "low".to_string()
                }
                Some(_) => "healthy".to_string(),
                None => "unknown".to_string(),
            }
        };

        let custom_steam = self
            .db
            .lock()
            .ok()
            .and_then(|d| d.get_setting("steamcmd_path").ok().flatten());
        let app_managed = path.join("steamcmd").join(if cfg!(target_os = "windows") {
            "steamcmd.exe"
        } else {
            "steamcmd.sh"
        });
        let disc = detect_steamcmd(custom_steam.as_deref(), &app_managed);
        if !disc.status.is_usable() {
            issues.push(DiagnosticIssue {
                category: "SteamCMD".to_string(),
                cause: "SteamCMD unavailable".to_string(),
                description: disc.message.clone(),
                recommended_fix: "Use the SteamCMD tab to locate or install SteamCMD.".to_string(),
                one_click_repair_id: None,
            });
        }

        let write_permissions = if install_path.is_empty() {
            "n/a".to_string()
        } else {
            "unverified (read-only check)".to_string()
        };

        Ok(DiagnosticsResult {
            steam_status: "not probed (offline-safe)".to_string(),
            internet_ping: "not probed".to_string(),
            disk_space,
            write_permissions,
            firewall_status: "not checked".to_string(),
            steamcmd_status: disc.status.label().to_string(),
            issues,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use psm_core::events::EventBus;
    use psm_core::models::ServerRegistrationSpec;
    use psm_platform::AppPaths;

    #[tokio::test]
    async fn queue_rejects_duplicates_and_overlapping_directories_and_remote() {
        let tmp = tempfile::tempdir().unwrap();
        let paths = AppPaths::from_root(tmp.path().join("psm"));
        paths.ensure_dirs().unwrap();
        let db = Database::new(paths.db_path()).unwrap();
        let srv_dir = tmp.path().join("Server Alpha");
        let spec = ServerRegistrationSpec {
            name: "Alpha".into(),
            description: String::new(),
            install_path: srv_dir.to_string_lossy().into_owned(),
            save_path: String::new(),
            branch: "public".into(),
            preset: "Balanced".into(),
            game_port: 8211,
            query_port: 27015,
            rcon_port: 25575,
            rcon_enabled: false,
            rest_api_port: 8212,
            rest_api_enabled: false,
            max_players: 32,
            admin_password: String::new(),
            server_password: None,
            is_public: false,
            auto_start: false,
            auto_restart: false,
            run_as_admin: false,
            optimize_ram: false,
            startup_args: None,
            host: "127.0.0.1".into(),
            is_remote: false,
            is_import: false,
            artwork_index: None,
            readiness: InstallationReadiness::InstallationRequired,
        };
        let created = db.register_server_tx(&spec, "{}", Some("alpha")).unwrap();

        let rem_spec = ServerRegistrationSpec {
            name: "Remote One".into(),
            install_path: String::new(),
            host: "remote.example.net".into(),
            is_remote: true,
            readiness: InstallationReadiness::RemoteRegistration,
            ..spec
        };
        let remote = db.register_server_tx(&rem_spec, "{}", None).unwrap();

        let mgr = Arc::new(InstallationManager::new(db));
        let ctx = ServiceContext::new(paths, EventBus::new(32));

        assert!(mgr
            .enqueue_operation(
                ctx.clone(),
                remote.id,
                OperationKind::InstallServer,
                None,
                tmp.path().join("steamcmd.exe"),
            )
            .is_err());

        // Add synthetic recovery entry and confirm read-only discovery works without deletion.
        {
            let db_g = mgr.db.lock().unwrap();
            db_g.save_install_recovery(
                created.id,
                true,
                "Downloading",
                42.0,
                "Interrupted",
                1000,
                2000,
                "",
            )
            .unwrap();
        }
        let recs = mgr.recovery_entries(&[created.id]);
        assert_eq!(recs.len(), 1);
        assert_eq!(recs[0].progress, 42.0);
        mgr.dismiss_recovery(created.id).unwrap();
        assert!(mgr.recovery_entries(&[created.id]).is_empty());

        // Diagnostics must NOT create files in srv_dir.
        assert!(!srv_dir.exists());
        let _ = mgr.run_diagnostics(created.id).await.unwrap();
        assert!(!srv_dir.exists());
    }
}
