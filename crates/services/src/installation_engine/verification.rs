//! Independent evidence-based installation verification and actionable failure diagnostics.
//! Never marks completion solely on 100% progress or exit code 0 alone.

use std::path::{Path, PathBuf};

use crate::steamcmd_engine::arguments::PALWORLD_SERVER_APP_ID;
use crate::steamcmd_engine::parser::parse_manifest_build_id;

#[derive(Debug, Clone)]
pub struct VerificationResult {
    pub passed: bool,
    pub executable_path: Option<PathBuf>,
    pub config_present: bool,
    pub world_present: bool,
    pub build_id: Option<String>,
    pub app_id_matches: Option<bool>,
    pub checks: Vec<String>,
    pub summary: String,
}

/// Verifies an installation on disk using read-only evidence (never executes `PalServer`).
/// Missing optional first-run `PalWorldSettings.ini` or `SaveGames` does NOT fail verification.
pub fn verify_installation(
    install_dir: &Path,
    exit_code: Option<i32>,
    had_fatal_error: bool,
    saw_authoritative_success: bool,
) -> VerificationResult {
    let mut checks = Vec::new();
    let exe = crate::process_manager::resolve_server_executable(install_dir);
    let config_present = install_dir
        .join("Pal")
        .join("Saved")
        .join("Config")
        .join("WindowsServer")
        .join("PalWorldSettings.ini")
        .is_file()
        || install_dir
            .join("Pal")
            .join("Saved")
            .join("Config")
            .join("LinuxServer")
            .join("PalWorldSettings.ini")
            .is_file();
    let world_present = install_dir
        .join("Pal")
        .join("Saved")
        .join("SaveGames")
        .is_dir();

    let manifest_path = install_dir
        .join("steamapps")
        .join(format!("appmanifest_{PALWORLD_SERVER_APP_ID}.acf"));
    let (build_id, app_id_matches) = if let Ok(text) = std::fs::read_to_string(&manifest_path) {
        let id = parse_manifest_build_id(&text);
        let matches = text.contains(&format!("\"appid\"\t\t\"{PALWORLD_SERVER_APP_ID}\""))
            || text.contains(&format!("\"appid\" \"{PALWORLD_SERVER_APP_ID}\""))
            || text.contains(PALWORLD_SERVER_APP_ID);
        (id, Some(matches))
    } else {
        (None, None)
    };

    if let Some(ref p) = exe {
        checks.push(format!("Dedicated executable found: {}", p.display()));
    } else {
        checks.push("Dedicated server executable (PalServer) is missing.".to_string());
    }

    if let Some(code) = exit_code {
        checks.push(format!("SteamCMD exit code: {code}"));
    }
    if had_fatal_error {
        checks.push("Contradictory fatal error detected in SteamCMD output.".to_string());
    }
    if saw_authoritative_success {
        checks.push("Authoritative App 2394010 completion signal observed.".to_string());
    }
    if let Some(ref bid) = build_id {
        checks.push(format!("Manifest buildid: {bid}"));
    }
    if !config_present {
        checks.push(
            "First-run PalWorldSettings.ini not yet generated (expected before first launch)."
                .to_string(),
        );
    }
    if world_present {
        checks.push("Existing SaveGames folder preserved.".to_string());
    }

    let exit_ok = exit_code.is_none_or(|c| c == 0);
    let manifest_ok = app_id_matches.unwrap_or(true);
    let passed = exe.is_some() && exit_ok && !had_fatal_error && manifest_ok;

    let summary = if passed {
        if config_present {
            "Installation structurally verified and ready.".to_string()
        } else {
            "Installation verified (first-run config pending initial launch).".to_string()
        }
    } else if exe.is_none() {
        "Verification failed: PalServer executable was not found in target folder.".to_string()
    } else if had_fatal_error || !exit_ok {
        "Verification failed: SteamCMD reported errors despite files existing.".to_string()
    } else {
        "Verification failed: Steam manifest metadata mismatch.".to_string()
    };

    VerificationResult {
        passed,
        executable_path: exe,
        config_present,
        world_present,
        build_id,
        app_id_matches,
        checks,
        summary,
    }
}

/// Maps raw technical failure text into actionable, user-readable diagnostics.
pub fn diagnose_failure(error: &str, exit_code: Option<i32>) -> String {
    let lower = error.to_ascii_lowercase();
    if lower.contains("steamcmd") && (lower.contains("not found") || lower.contains("missing")) {
        "SteamCMD is unavailable. Open the SteamCMD tab to detect or install it explicitly."
            .to_string()
    } else if lower.contains("permission denied") || lower.contains("access is denied") {
        "Write access denied on the target directory. Check folder permissions or choose a user-writable folder.".to_string()
    } else if lower.contains("disk space")
        || lower.contains("no space left")
        || lower.contains("insufficient storage")
    {
        "Insufficient disk space on target volume. Free space or choose another drive.".to_string()
    } else if lower.contains("branch") || lower.contains("cannot find beta") {
        "Selected Steam branch could not be found or requires restricted access. Confirm the branch key without switching automatically.".to_string()
    } else if lower.contains("invalid password")
        || lower.contains("no subscription")
        || lower.contains("login")
    {
        "Steam authentication failed. Palworld Dedicated Server (2394010) uses anonymous login for public builds.".to_string()
    } else if lower.contains("timeout")
        || lower.contains("connection")
        || lower.contains("steam api")
        || lower.contains("network")
    {
        "Unable to reach Steam servers. Verify internet connectivity, DNS, proxy, or Steam status."
            .to_string()
    } else if lower.contains("running") {
        "Server process is currently active. Stop the server gracefully before updating or repairing files.".to_string()
    } else if lower.contains("locked") || lower.contains("busy") || lower.contains("in use") {
        "A file or database lock blocked the operation. Wait for other tasks to finish and retry."
            .to_string()
    } else if lower.contains("cancel") {
        "Operation cancelled cleanly. Partial files and existing worlds were preserved.".to_string()
    } else if lower.contains("verification failed") || lower.contains("executable") {
        "Installed files failed verification. Inspect diagnostics and run Retry or Validate & Repair.".to_string()
    } else if let Some(code) = exit_code {
        format!("SteamCMD exited unexpectedly (code {code}). Expand technical logs for details.")
    } else {
        format!(
            "Operation failed: {}",
            psm_core::redact::redact_sensitive_text(error)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_dir_and_contradictory_fatal_error_and_accepts_fresh_install() {
        let tmp = tempfile::tempdir().unwrap();
        let empty = verify_installation(tmp.path(), Some(0), false, true);
        assert!(!empty.passed, "missing executable must fail even at exit 0");

        let srv = tmp.path().join("FreshPal");
        std::fs::create_dir_all(&srv).unwrap();
        std::fs::write(srv.join("PalServer.exe"), b"MZ-synthetic").unwrap();

        let bad_exit = verify_installation(&srv, Some(8), false, true);
        assert!(!bad_exit.passed, "nonzero exit must fail");

        let fatal = verify_installation(&srv, Some(0), true, true);
        assert!(!fatal.passed, "contradictory fatal error must fail");

        let ok = verify_installation(&srv, Some(0), false, true);
        assert!(ok.passed, "fresh install without INI yet must pass");
        assert!(!ok.config_present);
    }
}
