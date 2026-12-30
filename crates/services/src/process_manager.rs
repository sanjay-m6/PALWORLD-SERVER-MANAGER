use crate::hub::ServiceContext;
/// Palworld Server Process Manager
///
/// Handles spawning, monitoring, and stopping PalServer.exe processes.
/// Adapted from ARK SM's ProcessManager with Palworld-specific process names and behavior.
use anyhow::{Context, Result};
use serde::Serialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// Resolves the server executable to launch for a given install directory.
///
/// Windows: prefers the console "shipping cmd" build, falls back to the root
/// PalServer.exe.
///
/// Linux/macOS: resolves directly to the native binary
/// (`Pal/Binaries/Linux/PalServer-Linux-Shipping`) rather than the shipped
/// `PalServer.sh` wrapper. `PalServer.sh`'s last line runs that binary as a plain
/// child process -- it does NOT `exec` it -- so a PID captured from spawning the
/// script is the shell's PID, not the game server's. Sending SIGTERM/SIGKILL to that
/// PID only kills the shell; the real server process is orphaned, gets reparented to
/// init, and keeps running invisibly, holding its ports forever. Confirmed directly
/// against a real install: killing the wrapper's PID left the actual server running
/// with PPID 1 seconds later. `ensure_linux_native_libs_ready` below replicates the
/// wrapper's one-time setup steps (steamclient.so copy + chmod) so we can launch the
/// real binary ourselves and get a PID that actually refers to it.
pub fn resolve_server_executable(install_path: &Path) -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        let shipping_exe = install_path
            .join("Pal")
            .join("Binaries")
            .join("Win64")
            .join("PalServer-Win64-Shipping-Cmd.exe");
        if shipping_exe.exists() {
            return Some(shipping_exe);
        }
        let root_exe = install_path.join("PalServer.exe");
        if root_exe.exists() {
            return Some(root_exe);
        }
        None
    }
    #[cfg(not(target_os = "windows"))]
    {
        let native = install_path
            .join("Pal")
            .join("Binaries")
            .join("Linux")
            .join("PalServer-Linux-Shipping");
        if native.exists() {
            return Some(native);
        }
        None
    }
}

/// Replicates the one-time native-library setup `PalServer.sh` normally performs
/// before running the real binary: copying `linux64/steamclient.so` into
/// `Pal/Binaries/Linux/` if it isn't already there, and ensuring the binary is
/// executable. Needed because we launch the native binary directly instead of going
/// through that wrapper script (see `resolve_server_executable`), so nothing else
/// performs this setup for us.
#[cfg(not(target_os = "windows"))]
fn ensure_linux_native_libs_ready(install_path: &Path) {
    let binaries_dir = install_path.join("Pal").join("Binaries").join("Linux");
    let dest = binaries_dir.join("steamclient.so");
    if !dest.exists() {
        let source = install_path.join("linux64").join("steamclient.so");
        if source.exists() {
            if let Err(e) = std::fs::copy(&source, &dest) {
                log::warn!(
                    "[PROCESS] Failed to stage steamclient.so for native Linux server: {}",
                    e
                );
            }
        }
    }

    let binary = binaries_dir.join("PalServer-Linux-Shipping");
    if let Ok(metadata) = std::fs::metadata(&binary) {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = metadata.permissions();
        if perms.mode() & 0o111 != 0o111 {
            perms.set_mode(perms.mode() | 0o755);
            let _ = std::fs::set_permissions(&binary, perms);
        }
    }
}

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;
#[cfg(target_os = "windows")]
const CREATE_NEW_CONSOLE: u32 = 0x00000010;
#[cfg(target_os = "windows")]
const CREATE_NEW_PROCESS_GROUP: u32 = 0x00000200;

/// Reason why a server stop was initiated
#[derive(Debug, Clone, Serialize)]
pub enum StopReason {
    UserAction,
    ScheduledRestart,
    UpdateRequired,
    CrashDetected,
    StartupTimeout,
    SystemShutdown,
}

impl std::fmt::Display for StopReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StopReason::UserAction => write!(f, "USER_ACTION"),
            StopReason::ScheduledRestart => write!(f, "SCHEDULED_RESTART"),
            StopReason::UpdateRequired => write!(f, "UPDATE_REQUIRED"),
            StopReason::CrashDetected => write!(f, "CRASH_DETECTED"),
            StopReason::StartupTimeout => write!(f, "STARTUP_TIMEOUT"),
            StopReason::SystemShutdown => write!(f, "SYSTEM_SHUTDOWN"),
        }
    }
}

/// Lifecycle event emitted to the frontend
#[derive(Clone, Serialize)]
pub struct ServerLifecycleEvent {
    pub server_id: i64,
    pub event: String,
    pub reason: Option<String>,
    pub exit_code: Option<i32>,
    pub uptime_seconds: Option<u64>,
    pub timestamp: String,
}

/// Tracked server process
struct TrackedProcess {
    pid: u32,
    server_id: i64,
    start_time: std::time::Instant,
    stopping: Arc<AtomicBool>,
    launched_admin_password: String,
}

// Clone is cheap and intentional: every field is itself an Arc (ServiceContext is
// internally Arc-backed) or an Arc<Mutex<..>>, so a clone is just a handle to the
// same shared state. This lets callers move an owned ProcessManager into
// tokio::task::spawn_blocking -- needed because stop_server() below does multi-second
// std::thread::sleep()s waiting for graceful process shutdown, which must never run
// directly on a Tokio async worker thread.
#[derive(Clone)]
pub struct ProcessManager {
    app_handle: ServiceContext,
    processes: Arc<Mutex<HashMap<i64, TrackedProcess>>>,
    crash_history: Arc<Mutex<HashMap<i64, Vec<std::time::Instant>>>>,
}

impl ProcessManager {
    pub fn new(app_handle: ServiceContext) -> Self {
        Self {
            app_handle,
            processes: Arc::new(Mutex::new(HashMap::new())),
            crash_history: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Start a Palworld dedicated server
    #[allow(clippy::too_many_arguments)]
    pub fn start_server(
        &self,
        server_id: i64,
        install_path: &str,
        startup_args: &str,
        game_port: u16,
        query_port: u16,
        _rcon_port: u16,
        admin_password: &str,
    ) -> Result<u32> {
        // Clear crash history for this server since the user is starting/restarting it manually
        {
            let mut history = self.crash_history.lock().unwrap();
            history.remove(&server_id);
        }

        // Check for existing process
        {
            let processes = self.processes.lock().unwrap();
            if processes.contains_key(&server_id) {
                anyhow::bail!("Server {} is already running", server_id);
            }
        }

        let server_exe = resolve_server_executable(Path::new(install_path)).ok_or_else(|| {
            #[cfg(target_os = "windows")]
            let hint = "PalServer.exe (or Pal/Binaries/Win64/PalServer-Win64-Shipping-Cmd.exe)";
            #[cfg(not(target_os = "windows"))]
            let hint = "Pal/Binaries/Linux/PalServer-Linux-Shipping";
            anyhow::anyhow!(
                "PalServer executable not found in {} (expected {})",
                install_path,
                hint
            )
        })?;

        let optimize_ram = {
            if let Some(state) = self.app_handle.hub() {
                if let Ok(db) = state.db.lock() {
                    if let Ok(conn) = db.get_connection() {
                        conn.query_row(
                            "SELECT optimize_ram FROM servers WHERE id = ?1",
                            [server_id],
                            |row| row.get::<_, i32>(0),
                        )
                        .map(|v| v != 0)
                        .unwrap_or(true)
                    } else {
                        true
                    }
                } else {
                    true
                }
            } else {
                true
            }
        };

        // Build command line arguments
        let mut args: Vec<String> = vec![
            format!("-port={}", game_port),
            format!("-queryport={}", query_port),
            "-log".to_string(),
            "-stdout".to_string(),
            "-FORCELOGFLUSH".to_string(),
            "EpicApp=PalServer".to_string(),
            "-publiclobby".to_string(),
        ];

        if optimize_ram {
            args.push("-useperformanceboost".to_string());
            args.push("-NoAsyncLoadingThread".to_string());
        }

        // RCON is configured via PalWorldSettings.ini (RCONEnabled, RCONPort, AdminPassword).
        // No command-line RCON arguments are needed for Palworld.

        // Parse and add custom startup args
        if !startup_args.is_empty() {
            for arg in startup_args.split_whitespace() {
                args.push(arg.to_string());
            }
        }

        log::info!(
            "[PROCESS] Starting PalServer for server {} at {} with args: {:?}",
            server_id,
            install_path,
            args
        );

        #[cfg(debug_assertions)]
        {
            use std::hash::{Hash, Hasher};
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            admin_password.hash(&mut hasher);
            log::debug!(
                "[DEBUG] Launch-time admin password length: {}, hash: {:x}",
                admin_password.len(),
                hasher.finish()
            );
        }

        let run_as_admin = {
            if let Some(state) = self.app_handle.hub() {
                if let Ok(db) = state.db.lock() {
                    if let Ok(conn) = db.get_connection() {
                        conn.query_row(
                            "SELECT run_as_admin FROM servers WHERE id = ?1",
                            [server_id],
                            |row| row.get::<_, i32>(0),
                        )
                        .map(|v| v != 0)
                        .unwrap_or(false)
                    } else {
                        false
                    }
                } else {
                    false
                }
            } else {
                false
            }
        };

        let log_dir = std::path::Path::new(&install_path)
            .join("Pal")
            .join("Saved")
            .join("Logs");
        let _ = std::fs::create_dir_all(&log_dir);

        #[cfg(target_os = "windows")]
        let pid = {
            let escaped_exe = server_exe.to_string_lossy().replace('\'', "''");
            let escaped_args = args
                .iter()
                .map(|a| format!("'{}'", a.replace('\'', "''")))
                .collect::<Vec<_>>()
                .join(", ");

            let verb_part = if run_as_admin && !is_app_elevated() {
                "-Verb RunAs"
            } else {
                ""
            };

            let ps_cmd = format!(
                "Start-Process -FilePath \"{}\" -ArgumentList {} -WorkingDirectory \"{}\" -WindowStyle Normal {} -PassThru | Select-Object -ExpandProperty Id",
                escaped_exe,
                escaped_args,
                install_path.replace('\"', "\\\""),
                verb_part,
            );

            log::info!("[PROCESS] Spawning PalServer on Windows via: {}", ps_cmd);

            let mut cmd = Command::new("powershell");
            cmd.args([
                "-NoProfile",
                "-NonInteractive",
                "-WindowStyle",
                "Hidden",
                "-Command",
                &ps_cmd,
            ]);
            cmd.creation_flags(CREATE_NO_WINDOW);
            cmd.stdout(std::process::Stdio::piped());
            cmd.stderr(std::process::Stdio::piped());

            let mut child = cmd
                .spawn()
                .context("Failed to spawn PalServer via PowerShell")?;

            // Read stdout to get the PID. We only read a small buffer to avoid blocking handles
            let mut stdout_str = String::new();
            if let Some(mut stdout) = child.stdout.take() {
                use std::io::Read;
                let mut buf = [0u8; 512];
                if let Ok(n) = stdout.read(&mut buf) {
                    stdout_str = String::from_utf8_lossy(&buf[..n]).trim().to_string();
                }
            }

            // Wait for the powershell wrapper process to exit (which it should do immediately)
            let status = child
                .wait()
                .context("Failed to wait for PowerShell process")?;
            if status.success() {
                // Parse PID cleanly by searching output lines for the first valid integer
                let parsed_pid = stdout_str
                    .lines()
                    .find_map(|line| line.trim().parse::<u32>().ok());

                if let Some(p) = parsed_pid {
                    p
                } else {
                    anyhow::bail!(
                        "Failed to parse PID from PowerShell output: '{}'",
                        stdout_str
                    );
                }
            } else {
                let mut stderr_str = String::new();
                if let Some(mut stderr) = child.stderr.take() {
                    use std::io::Read;
                    let mut buf = [0u8; 1024];
                    if let Ok(n) = stderr.read(&mut buf) {
                        stderr_str = String::from_utf8_lossy(&buf[..n]).to_string();
                    }
                }
                anyhow::bail!("PowerShell failed to spawn process: {}", stderr_str);
            }
        };

        #[cfg(not(target_os = "windows"))]
        let pid = {
            ensure_linux_native_libs_ready(Path::new(&install_path));

            // "Pal" is a required positional project-name argument -- PalServer.sh
            // passes it as the first arg before "$@" when invoking the real binary.
            let mut native_args: Vec<String> = vec!["Pal".to_string()];
            native_args.extend(args.iter().cloned());

            let console_log_path = log_dir.join("console.log");
            let mut cmd = Command::new(&server_exe);
            cmd.args(&native_args).current_dir(&install_path);

            if let Ok(f) = std::fs::File::create(&console_log_path) {
                if let Ok(f_err) = f.try_clone() {
                    cmd.stdout(std::process::Stdio::from(f));
                    cmd.stderr(std::process::Stdio::from(f_err));
                }
            }

            let mut child = cmd
                .spawn()
                .context("Failed to spawn PalServer executable")?;
            let pid = child.id();

            // We launch the native binary directly (not the PalServer.sh wrapper), so
            // its PID genuinely refers to the real server process -- but nothing reaps
            // it when it exits unless we explicitly wait() on it. Without this, an
            // exited process stays a zombie indefinitely (we never call wait()
            // elsewhere), and a zombie's PID still passes `kill(pid, 0)`, so
            // is_process_alive would report a long-dead server as running forever,
            // breaking both stop-confirmation and crash detection.
            std::thread::spawn(move || {
                let _ = child.wait();
            });

            pid
        };

        log::info!(
            "[PROCESS] PalServer started with PID {} for server {}",
            pid,
            server_id
        );

        // Track the process
        {
            let mut processes = self.processes.lock().unwrap();
            processes.insert(
                server_id,
                TrackedProcess {
                    pid,
                    server_id,
                    start_time: std::time::Instant::now(),
                    stopping: Arc::new(AtomicBool::new(false)),
                    launched_admin_password: admin_password.to_string(),
                },
            );
        }

        // Emit lifecycle event
        self.app_handle.emit_legacy(
            "server-lifecycle",
            ServerLifecycleEvent {
                server_id,
                event: "started".to_string(),
                reason: None,
                exit_code: None,
                uptime_seconds: None,
                timestamp: chrono::Utc::now().to_rfc3339(),
            },
        );

        // Send Discord Start Notification
        let app_handle_clone = self.app_handle.clone();
        tokio::spawn(async move {
            if let Some(state) = app_handle_clone.hub() {
                let server_name = match state.db.lock() {
                    Ok(db) => db
                        .get_all_servers()
                        .unwrap_or_default()
                        .into_iter()
                        .find(|s| s.id == server_id)
                        .map(|s| s.name)
                        .unwrap_or_else(|| format!("Server #{}", server_id)),
                    Err(_) => format!("Server #{}", server_id),
                };
                let _ = crate::discord_webhooks::send_discord_notification(
                    &state,
                    "start".to_string(),
                    server_name,
                    "Palworld server is now starting up!".to_string(),
                )
                .await;
            }
        });

        // Spawn crash monitor
        self.spawn_crash_monitor(server_id, pid);

        Ok(pid)
    }

    /// Stop a running server
    pub fn stop_server(&self, server_id: i64, reason: StopReason) -> Result<()> {
        let pid = {
            let processes = self.processes.lock().unwrap();
            match processes.get(&server_id) {
                Some(p) => {
                    p.stopping.store(true, Ordering::SeqCst);
                    p.pid
                }
                None => anyhow::bail!("Server {} is not running", server_id),
            }
        };

        log::info!(
            "[PROCESS] Stopping server {} (PID {}) reason: {}",
            server_id,
            pid,
            reason
        );

        // Try graceful shutdown first via taskkill
        #[cfg(target_os = "windows")]
        {
            // Try graceful shutdown without elevation first (works if target server has same privileges)
            let _ = Command::new("taskkill")
                .args(["/T", "/PID", &pid.to_string()])
                .creation_flags(CREATE_NO_WINDOW)
                .output();

            // Poll for graceful shutdown (up to 6 seconds, 12 x 500ms)
            for _ in 0..12 {
                if !self.is_process_alive(pid) {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(500));
            }

            // Force kill tree without elevation if still running
            if self.is_process_alive(pid) {
                let _ = Command::new("taskkill")
                    .args(["/F", "/T", "/PID", &pid.to_string()])
                    .creation_flags(CREATE_NO_WINDOW)
                    .output();
                std::thread::sleep(std::time::Duration::from_millis(500));
            }

            // Fallback to elevated force kill tree only if still alive and app is not elevated
            if self.is_process_alive(pid) && !is_app_elevated() {
                log::warn!(
                    "[PROCESS] Process still alive. Attempting elevated taskkill for PID {}",
                    pid
                );
                let ps_cmd = format!("Start-Process taskkill -ArgumentList '/F', '/T', '/PID', '{}' -Verb RunAs -WindowStyle Hidden", pid);
                let _ = Command::new("powershell")
                    .args([
                        "-NoProfile",
                        "-NonInteractive",
                        "-WindowStyle",
                        "Hidden",
                        "-Command",
                        &ps_cmd,
                    ])
                    .creation_flags(CREATE_NO_WINDOW)
                    .output();
                std::thread::sleep(std::time::Duration::from_secs(2));
            }
        }

        #[cfg(not(target_os = "windows"))]
        {
            unsafe {
                libc::kill(pid as i32, libc::SIGTERM);
            }
            std::thread::sleep(std::time::Duration::from_secs(5));
            if self.is_process_alive(pid) {
                unsafe {
                    libc::kill(pid as i32, libc::SIGKILL);
                }
            }
        }

        self.untrack_server(server_id, reason);

        Ok(())
    }

    /// Set the stopping state on a tracked server process to prevent crash detection triggers
    pub fn set_server_stopping(&self, server_id: i64, stopping: bool) {
        let processes = self.processes.lock().unwrap();
        if let Some(p) = processes.get(&server_id) {
            p.stopping.store(stopping, Ordering::SeqCst);
        }
    }

    /// Untrack a server process, emit stopped lifecycle event, and send Discord stop alert
    pub fn untrack_server(&self, server_id: i64, reason: StopReason) {
        let uptime = {
            let mut processes = self.processes.lock().unwrap();
            let uptime = processes
                .get(&server_id)
                .map(|p| p.start_time.elapsed().as_secs());
            processes.remove(&server_id);
            uptime
        };

        let is_restart = matches!(reason, StopReason::ScheduledRestart);

        // Emit lifecycle event
        self.app_handle.emit_legacy(
            "server-lifecycle",
            ServerLifecycleEvent {
                server_id,
                event: "stopped".to_string(),
                reason: Some(reason.to_string()),
                exit_code: Some(0),
                uptime_seconds: uptime,
                timestamp: chrono::Utc::now().to_rfc3339(),
            },
        );

        // Send Discord Stop Notification only if not restarting
        if !is_restart {
            let app_handle_clone = self.app_handle.clone();
            let reason_str = reason.to_string();
            tokio::spawn(async move {
                if let Some(state) = app_handle_clone.hub() {
                    let server_name = match state.db.lock() {
                        Ok(db) => db
                            .get_all_servers()
                            .unwrap_or_default()
                            .into_iter()
                            .find(|s| s.id == server_id)
                            .map(|s| s.name)
                            .unwrap_or_else(|| format!("Server #{}", server_id)),
                        Err(_) => format!("Server #{}", server_id),
                    };
                    let msg = format!("Palworld server has been stopped. Reason: {}.", reason_str);
                    let _ = crate::discord_webhooks::send_discord_notification(
                        &state,
                        "stop".to_string(),
                        server_name,
                        msg,
                    )
                    .await;
                }
            });
        }
    }

    pub fn is_process_alive(&self, pid: u32) -> bool {
        #[cfg(target_os = "windows")]
        {
            use windows_sys::Win32::Foundation::{CloseHandle, FALSE};
            use windows_sys::Win32::System::Threading::{
                GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
            };
            const STILL_ACTIVE: u32 = 259;

            unsafe {
                let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE, pid);
                if handle.is_null() {
                    return false;
                }
                let mut exit_code: u32 = 0;
                let success = GetExitCodeProcess(handle, &mut exit_code);
                CloseHandle(handle);

                if success == FALSE {
                    false
                } else {
                    exit_code == STILL_ACTIVE
                }
            }
        }

        #[cfg(not(target_os = "windows"))]
        {
            unsafe {
                let res = libc::kill(pid as i32, 0);
                if res == 0 {
                    true
                } else {
                    let err = std::io::Error::last_os_error().raw_os_error();
                    err == Some(libc::EPERM)
                }
            }
        }
    }

    /// Check if a server is being tracked
    pub fn is_server_running(&self, server_id: i64) -> bool {
        let processes = self.processes.lock().unwrap();
        if let Some(tracked) = processes.get(&server_id) {
            self.is_process_alive(tracked.pid)
        } else {
            false
        }
    }

    /// Get PID for a server
    pub fn get_server_pid(&self, server_id: i64) -> Option<u32> {
        let processes = self.processes.lock().unwrap();
        processes.get(&server_id).map(|p| p.pid)
    }

    /// Get launched admin password for a server
    pub fn get_launched_admin_password(&self, server_id: i64) -> Option<String> {
        let processes = self.processes.lock().unwrap();
        processes
            .get(&server_id)
            .map(|p| p.launched_admin_password.clone())
    }

    /// Get uptime for a server
    pub fn get_server_uptime(&self, server_id: i64) -> Option<u64> {
        let processes = self.processes.lock().unwrap();
        processes
            .get(&server_id)
            .map(|p| p.start_time.elapsed().as_secs())
    }

    /// Adopt an existing running process on the OS
    pub fn adopt_server_process(&self, server_id: i64, pid: u32, admin_password: &str) {
        if let Some(state) = self.app_handle.hub() {
            if let Ok(db) = state.db.lock() {
                if let Ok(servers) = db.get_all_servers() {
                    if let Some(server) = servers.iter().find(|s| s.id == server_id) {
                        let st = server.status.to_string();
                        if st == "stopping"
                            || st == "restarting"
                            || st == "updating"
                            || st == "stopped"
                            || st == "starting"
                        {
                            log::info!("[PROCESS] Skipping adoption of server {} (PID {}) because status is '{}'", server_id, pid, st);
                            return;
                        }
                    }
                }
            }
        }

        let mut processes = self.processes.lock().unwrap();
        if processes.contains_key(&server_id) {
            return; // Already tracked
        }

        log::info!(
            "[PROCESS] Adopting running server process for server {} with PID {}",
            server_id,
            pid
        );

        processes.insert(
            server_id,
            TrackedProcess {
                pid,
                server_id,
                start_time: std::time::Instant::now(),
                stopping: Arc::new(AtomicBool::new(false)),
                launched_admin_password: admin_password.to_string(),
            },
        );

        // Spawn the crash/lifecycle monitor for the adopted process
        self.spawn_crash_monitor(server_id, pid);
    }

    /// Spawn a background task to monitor for crashes
    fn spawn_crash_monitor(&self, server_id: i64, initial_pid: u32) {
        let processes = self.processes.clone();
        let app_handle = self.app_handle.clone();
        let crash_history = self.crash_history.clone();

        std::thread::spawn(move || {
            let mut pid = initial_pid;

            loop {
                std::thread::sleep(std::time::Duration::from_secs(3));

                let is_stopping = {
                    let procs = processes.lock().unwrap();
                    match procs.get(&server_id) {
                        Some(p) => p.stopping.load(Ordering::SeqCst),
                        None => return, // No longer tracked
                    }
                };

                if is_stopping {
                    return;
                }

                // Check if process is still alive using native check + fallback PID auto-resolution
                let is_alive = if let Some(state) = app_handle.hub() {
                    if state.process_manager.is_process_alive(pid) {
                        true
                    } else if let Ok(db) = state.db.lock() {
                        if let Ok(install_path) = db.get_server_install_path(server_id) {
                            // Safe to block here: this closure already runs on its own
                            // dedicated std::thread (the crash monitor loop), not on a
                            // Tokio worker, so bridging into the async helper via
                            // block_on doesn't starve anything.
                            if let Some(actual_pid) = tokio::runtime::Handle::current().block_on(
                                crate::server_lifecycle::find_os_process_for_install_path(
                                    &state,
                                    &install_path,
                                ),
                            ) {
                                log::info!("[PROCESS] Auto-resolved running server PID for server {} from {} to {}", server_id, pid, actual_pid);
                                pid = actual_pid;
                                {
                                    let mut procs = processes.lock().unwrap();
                                    if let Some(tracked) = procs.get_mut(&server_id) {
                                        tracked.pid = actual_pid;
                                    }
                                }
                                true
                            } else {
                                false
                            }
                        } else {
                            false
                        }
                    } else {
                        false
                    }
                } else {
                    false
                };

                if !is_alive {
                    log::error!("[PROCESS] Server {} (PID {}) has crashed!", server_id, pid);

                    // Remove from tracking
                    let uptime = {
                        let mut procs = processes.lock().unwrap();
                        let uptime = procs
                            .get(&server_id)
                            .map(|p| p.start_time.elapsed().as_secs());
                        procs.remove(&server_id);
                        uptime
                    };

                    let is_rapid = uptime.unwrap_or(0) < 30;
                    let mut should_block_restart = false;

                    if is_rapid {
                        let mut history = crash_history.lock().unwrap();
                        let entry = history.entry(server_id).or_default();
                        entry.push(std::time::Instant::now());

                        // Clean old crash timestamps (older than 2 minutes)
                        entry.retain(|t| t.elapsed() < std::time::Duration::from_secs(120));

                        if entry.len() >= 2 {
                            should_block_restart = true;
                            log::warn!(
                                "[PROCESS] Server {} is crash-looping! Blocking auto-restart.",
                                server_id
                            );

                            // Log server event in SQLite
                            if let Some(state) = app_handle.hub() {
                                if let Ok(db) = state.db.lock() {
                                    let _ = db.insert_server_event(
                                        server_id,
                                        "crash_loop",
                                        "Server is crash-looping and was auto-paused.",
                                        "PalServer process crashed within 30 seconds of starting twice consecutively. Please check your mod compatibility settings.",
                                    );
                                }
                            }

                            // Emit crash-loop event
                            app_handle.emit_legacy("server-crash-loop", server_id);
                        }
                    }

                    // Emit crash event
                    app_handle.emit_legacy(
                        "server-lifecycle",
                        ServerLifecycleEvent {
                            server_id,
                            event: "crashed".to_string(),
                            reason: Some("Process exited unexpectedly".to_string()),
                            exit_code: None,
                            uptime_seconds: uptime,
                            timestamp: chrono::Utc::now().to_rfc3339(),
                        },
                    );

                    // Update DB status, send Discord alert, and handle Auto-Restart
                    let app_handle_clone = app_handle.clone();
                    tokio::spawn(async move {
                        if let Some(state) = app_handle_clone.hub() {
                            if let Ok(db) = state.db.lock() {
                                let _ = db.update_server_status(server_id, "crashed");
                            }
                            let server_name = match state.db.lock() {
                                Ok(db) => db
                                    .get_all_servers()
                                    .unwrap_or_default()
                                    .into_iter()
                                    .find(|s| s.id == server_id)
                                    .map(|s| s.name)
                                    .unwrap_or_else(|| format!("Server #{}", server_id)),
                                Err(_) => format!("Server #{}", server_id),
                            };
                            let _ = crate::discord_webhooks::send_discord_notification(
                                &state.clone(),
                                "crash".to_string(),
                                server_name.clone(),
                                "Palworld server process exited unexpectedly! Server crashed."
                                    .to_string(),
                            )
                            .await;

                            // Read auto_restart option
                            let auto_restart = {
                                if let Ok(db) = state.db.lock() {
                                    if let Ok(conn) = db.get_connection() {
                                        conn.query_row(
                                            "SELECT auto_restart FROM servers WHERE id = ?1",
                                            [server_id],
                                            |row| row.get::<_, i32>(0),
                                        )
                                        .map(|v| v != 0)
                                        .unwrap_or(true)
                                    } else {
                                        true
                                    }
                                } else {
                                    true
                                }
                            };

                            if auto_restart && !should_block_restart {
                                log::info!("[PROCESS] Auto-restart active. Initializing recovery for server {} ({}) in 5 seconds...", server_id, server_name);
                                tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;

                                log::info!(
                                    "[PROCESS] Triggering auto-restart spawn for server {}...",
                                    server_id
                                );
                                // Goes through the same start() orchestrator every other start
                                // path uses, so a crash-recovery restart gets its config
                                // rewritten, firewall configured, and log watcher attached
                                // exactly like any other start -- not a stripped-down subset.
                                match state
                                    .lifecycle
                                    .start(&app_handle_clone, &state, server_id)
                                    .await
                                {
                                    Ok(()) => {
                                        log::info!(
                                            "[PROCESS] Auto-restart successful for server {}",
                                            server_id
                                        );
                                    }
                                    Err(e) => {
                                        log::error!("[PROCESS] Auto-restart failed to spawn for server {}: {}", server_id, e);
                                    }
                                }
                            }
                        }
                    });

                    return;
                }
            }
        });
    }

    /// Check if any PalServer processes are running (for startup recovery)
    pub fn check_for_running_palservers() -> bool {
        let mut sys = sysinfo::System::new();
        sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
        sys.processes().values().any(|p| {
            let name = p.name().to_string_lossy().to_lowercase();
            name.contains("palserver")
        })
    }
}

#[cfg(target_os = "windows")]
fn is_app_elevated() -> bool {
    let output = std::process::Command::new("net")
        .arg("session")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output();
    output.map(|o| o.status.success()).unwrap_or(false)
}

#[cfg(test)]
mod resolve_server_executable_tests {
    use super::*;

    #[cfg(not(target_os = "windows"))]
    #[test]
    fn test_resolves_native_linux_binary_when_present() {
        let tmp = tempfile::tempdir().unwrap();
        let binaries_dir = tmp.path().join("Pal").join("Binaries").join("Linux");
        std::fs::create_dir_all(&binaries_dir).unwrap();
        std::fs::write(binaries_dir.join("PalServer-Linux-Shipping"), b"stub").unwrap();

        let resolved = resolve_server_executable(tmp.path());
        assert_eq!(
            resolved,
            Some(binaries_dir.join("PalServer-Linux-Shipping"))
        );
    }

    #[test]
    fn test_returns_none_when_nothing_present() {
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(resolve_server_executable(tmp.path()), None);
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn test_prefers_shipping_cmd_exe_over_root_exe_on_windows() {
        let tmp = tempfile::tempdir().unwrap();
        let shipping_dir = tmp.path().join("Pal").join("Binaries").join("Win64");
        std::fs::create_dir_all(&shipping_dir).unwrap();
        std::fs::write(
            shipping_dir.join("PalServer-Win64-Shipping-Cmd.exe"),
            b"stub",
        )
        .unwrap();
        std::fs::write(tmp.path().join("PalServer.exe"), b"stub").unwrap();

        let resolved = resolve_server_executable(tmp.path());
        assert_eq!(
            resolved,
            Some(shipping_dir.join("PalServer-Win64-Shipping-Cmd.exe"))
        );
    }

    /// Grounds the resolver against a real, known-good native Linux Palworld
    /// dedicated server install rather than only a synthetic fixture, wherever one
    /// happens to be available on the machine running the tests. Skips cleanly
    /// (does not fail) if the fixture isn't present, since this path is specific to
    /// whichever machine has a real install -- set REAL_PALWORLD_INSTALL_PATH to
    /// point elsewhere, or rely on the common default location this checks.
    #[cfg(not(target_os = "windows"))]
    #[test]
    fn test_resolves_real_native_linux_install_if_present() {
        let candidate = std::env::var("REAL_PALWORLD_INSTALL_PATH").unwrap_or_else(|_| {
            let home = std::env::var("HOME").unwrap_or_default();
            format!("{}/Games/servers/palworld", home)
        });
        let path = std::path::Path::new(&candidate);
        let native_binary = path
            .join("Pal")
            .join("Binaries")
            .join("Linux")
            .join("PalServer-Linux-Shipping");

        if !native_binary.exists() {
            eprintln!(
                "test_resolves_real_native_linux_install_if_present: skipped, no real install found at {}",
                candidate
            );
            return;
        }

        let resolved = resolve_server_executable(path);
        assert_eq!(resolved, Some(native_binary));
    }
}
