//! Integration tests that exercise a REAL native Palworld dedicated server install
//! for start/stop/crash-detection behavior, instead of only synthetic fixtures.
//!
//! These are deliberately *not* part of the normal `cargo test` run: they're
//! machine-specific (need a real install present), spawn a real, resource-heavy game
//! server process, and are slow. Run them explicitly:
//!
//!     cargo test --test real_install_lifecycle -- --ignored --nocapture
//!
//! By default they look for `~/Games/servers/palworld` (a native Linux dedicated
//! server install -- `Pal/Binaries/Linux/PalServer-Linux-Shipping`). Point
//! `REAL_PALWORLD_INSTALL_PATH` elsewhere to use a different one. Every test skips
//! cleanly (prints a message, does not fail) if no real install is found, so this is
//! safe to leave in the tree for a repo clone or CI run that doesn't have one.
//!
//! Why this isn't wired through `ProcessManager`/`ServerLifecycleService` directly:
//! both require a real `legacy tauri::AppHandle`, which only exists inside a running Tauri
//! app and can't be constructed standalone in a `cargo test` binary. Instead, this
//! spawns the exact same binary, with the exact same setup and reaping, that
//! `process_manager.rs::start_server` actually uses on Linux, and uses the exact same
//! liveness-check mechanism (`kill(pid, 0)`), so it's testing the real underlying
//! mechanism even though it can't go through the orchestration layer itself.
//!
//! This deliberately does NOT launch via the shipped `PalServer.sh` wrapper: that
//! script's last line runs the real binary as a plain child process rather than
//! `exec`ing it, so a PID captured from spawning the script belongs to the shell, not
//! the game server -- signaling it only kills the shell and orphans the real server
//! (reparented to init, keeps running invisibly). Confirmed directly against a real
//! install before this test file was corrected to match. `process_manager.rs` was
//! fixed to launch the native binary directly for the same reason -- see
//! `resolve_server_executable` and `ensure_linux_native_libs_ready`.
//!
//! Safety: every spawned process is wrapped in a `Drop` guard that force-kills it,
//! so a panicking assertion can never leave an orphaned server running. Ports used
//! are chosen well outside this install's actually-registered range (8211/27015/
//! 25575, per its app database entry) specifically so this can never collide with,
//! or be confused for, a real separately-running instance of the same server.

#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn native_binary_path(install_path: &Path) -> PathBuf {
    install_path.join("Pal").join("Binaries").join("Linux").join("PalServer-Linux-Shipping")
}

fn real_install_path() -> Option<PathBuf> {
    let candidate = std::env::var("REAL_PALWORLD_INSTALL_PATH").unwrap_or_else(|_| {
        let home = std::env::var("HOME").unwrap_or_default();
        format!("{}/Games/servers/palworld", home)
    });
    let path = PathBuf::from(candidate);
    if native_binary_path(&path).exists() {
        Some(path)
    } else {
        None
    }
}

/// Mirrors `ensure_linux_native_libs_ready` in process_manager.rs: replicates
/// PalServer.sh's one-time steamclient.so staging step, since we launch the native
/// binary directly instead of going through that wrapper.
fn ensure_linux_native_libs_ready(install_path: &Path) {
    let binaries_dir = install_path.join("Pal").join("Binaries").join("Linux");
    let dest = binaries_dir.join("steamclient.so");
    if !dest.exists() {
        let source = install_path.join("linux64").join("steamclient.so");
        if source.exists() {
            let _ = std::fs::copy(&source, &dest);
        }
    }
}

/// Guarantees the spawned server process is killed even if an assertion panics
/// partway through a test. Holds only the pid (not the `Child`) because the `Child`
/// is moved into a background reaper thread at spawn time -- see `spawn_real_server`.
struct ProcessGuard(i32);

impl Drop for ProcessGuard {
    fn drop(&mut self) {
        unsafe {
            libc::kill(self.0, libc::SIGKILL);
        }
    }
}

/// Mirrors `ProcessManager::is_process_alive`'s actual mechanism on non-Windows
/// exactly: `kill(pid, 0)` sends no signal, just checks whether the process exists
/// and is signalable.
fn is_alive(pid: i32) -> bool {
    unsafe { libc::kill(pid, 0) == 0 }
}

/// Spawns the real server the exact same way `process_manager.rs::start_server` does
/// on Linux: the native binary directly (not the PalServer.sh wrapper), with "Pal" as
/// the required first positional argument, and a background thread reaping the child
/// once it exits so `kill(pid, 0)`-based liveness checks stay accurate instead of
/// reporting a zombie as still running.
fn spawn_real_server(install_path: &Path, game_port: u16, query_port: u16) -> ProcessGuard {
    ensure_linux_native_libs_ready(install_path);
    let binary = native_binary_path(install_path);
    let mut child = Command::new(&binary)
        .args([
            "Pal".to_string(),
            format!("-port={}", game_port),
            format!("-queryport={}", query_port),
            "-log".to_string(),
            "-stdout".to_string(),
            "-FORCELOGFLUSH".to_string(),
            "EpicApp=PalServer".to_string(),
            "-publiclobby".to_string(),
        ])
        .current_dir(install_path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("failed to spawn the real native PalServer-Linux-Shipping binary -- the exact command process_manager.rs builds on Linux");
    let pid = child.id() as i32;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    ProcessGuard(pid)
}

#[test]
#[ignore]
fn test_real_server_starts_and_is_detected_alive() {
    let Some(install_path) = real_install_path() else {
        eprintln!("skipped: no real Palworld install found (set REAL_PALWORLD_INSTALL_PATH or install to ~/Games/servers/palworld)");
        return;
    };

    let guard = spawn_real_server(&install_path, 38211, 38212);
    let pid = guard.0;

    std::thread::sleep(Duration::from_secs(2));
    assert!(is_alive(pid), "the real server process should be alive shortly after spawning via the same command process_manager.rs uses");
}

#[test]
#[ignore]
fn test_real_server_stop_via_sigterm_is_detected() {
    let Some(install_path) = real_install_path() else {
        eprintln!("skipped: no real Palworld install found (set REAL_PALWORLD_INSTALL_PATH or install to ~/Games/servers/palworld)");
        return;
    };

    let guard = spawn_real_server(&install_path, 38213, 38214);
    let pid = guard.0;
    std::thread::sleep(Duration::from_secs(2));
    assert!(is_alive(pid), "the real server process should be alive before we stop it");

    // Same graceful-then-forceful signal sequence process_manager.rs::stop_server
    // uses on Linux: SIGTERM first, SIGKILL fallback if it doesn't exit promptly.
    unsafe { libc::kill(pid, libc::SIGTERM) };

    let deadline = Instant::now() + Duration::from_secs(15);
    let mut confirmed_dead = false;
    while Instant::now() < deadline {
        if !is_alive(pid) {
            confirmed_dead = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(300));
    }

    if !confirmed_dead {
        unsafe { libc::kill(pid, libc::SIGKILL) };
        std::thread::sleep(Duration::from_millis(500));
        confirmed_dead = !is_alive(pid);
    }

    assert!(confirmed_dead, "the server process should be detected as stopped (via SIGTERM, or SIGKILL fallback) within 15s");
    let _ = guard;
}

#[test]
#[ignore]
fn test_abrupt_termination_is_detected_as_a_crash() {
    let Some(install_path) = real_install_path() else {
        eprintln!("skipped: no real Palworld install found (set REAL_PALWORLD_INSTALL_PATH or install to ~/Games/servers/palworld)");
        return;
    };

    let guard = spawn_real_server(&install_path, 38215, 38216);
    let pid = guard.0;
    std::thread::sleep(Duration::from_secs(2));
    assert!(is_alive(pid), "the real server process should be alive before being abruptly killed");

    // SIGKILL rather than SIGTERM: this simulates an actual crash (an unexpected,
    // un-negotiated termination) rather than a graceful stop request -- from the
    // OS's perspective, this is indistinguishable from a real segfault/crash, which
    // is exactly what the crash monitor's is_process_alive polling loop has to
    // detect correctly regardless of cause. Deliberately not relying on this
    // specific real server binary happening to crash on its own in whatever
    // environment this runs in -- that would make the test's outcome depend on
    // unrelated environment quirks instead of testing detection itself.
    unsafe { libc::kill(pid, libc::SIGKILL) };

    let deadline = Instant::now() + Duration::from_secs(5);
    let mut detected_dead = false;
    while Instant::now() < deadline {
        if !is_alive(pid) {
            detected_dead = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(200));
    }

    assert!(detected_dead, "an abruptly-killed (crashed) server process must be detected as no longer alive -- this is exactly what the crash monitor's polling relies on to trigger auto-restart");
    let _ = guard;
}
