//! Strictly read-only preflight checks executed before every install, update, or repair.
//! Never creates directories, writes probe files, or modifies existing installations.

use std::path::PathBuf;

use psm_core::models::{InstallationReadiness, Server};

use crate::directory_validation::{assess_directory, paths_overlap, DirectoryStatus};
use crate::installation_engine::types::OperationKind;
use crate::steamcmd_engine::arguments::validate_branch;
use crate::steamcmd_engine::detection::SteamCmdDiscovery;

/// Conservative minimum free disk space warning threshold (8 GiB; never claimed exact).
pub const RECOMMENDED_MIN_FREE_BYTES: u64 = 8 * 1024 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreflightStatus {
    Ready,
    ReadyWithWarning,
    Blocked,
}

#[derive(Debug, Clone)]
pub struct PreflightCheckItem {
    pub label: &'static str,
    pub passed: bool,
    pub warning: bool,
    pub detail: String,
}

#[derive(Debug, Clone)]
pub struct PreflightReport {
    pub server_id: i64,
    pub server_name: String,
    pub operation: OperationKind,
    pub branch: String,
    pub install_path: PathBuf,
    pub readiness: InstallationReadiness,
    pub status: PreflightStatus,
    pub free_bytes: Option<u64>,
    pub existing_data_protected: bool,
    pub checks: Vec<PreflightCheckItem>,
    pub blocking_reason: Option<String>,
}

impl PreflightReport {
    pub const fn can_proceed(&self) -> bool {
        !matches!(self.status, PreflightStatus::Blocked)
    }
}

/// Evaluates all safety preconditions against committed server state (zero filesystem writes).
#[allow(clippy::too_many_arguments)]
pub fn run_preflight(
    server: &Server,
    all_servers: &[Server],
    operation: OperationKind,
    readiness: InstallationReadiness,
    steamcmd: &SteamCmdDiscovery,
    server_is_running: bool,
    conflicting_job_owner: Option<&str>,
) -> PreflightReport {
    let mut checks = Vec::new();
    let mut blocked: Option<String> = None;
    let mut has_warning = false;
    let mut existing_data_protected = false;

    let mut block = |msg: String| {
        if blocked.is_none() {
            blocked = Some(msg);
        }
    };

    // 1. Remote server restriction.
    if server.is_remote || readiness == InstallationReadiness::RemoteRegistration {
        let msg =
            "Local SteamCMD operations are disabled for remote server registrations.".to_string();
        checks.push(PreflightCheckItem {
            label: "Server Type",
            passed: false,
            warning: false,
            detail: msg.clone(),
        });
        block(msg);
    } else {
        checks.push(PreflightCheckItem {
            label: "Server Type",
            passed: true,
            warning: false,
            detail: "Local server registration.".to_string(),
        });
    }

    // 2. Branch validation (never silently replaces custom branch).
    let branch_clean = match validate_branch(&server.branch) {
        Ok(b) => {
            checks.push(PreflightCheckItem {
                label: "Branch",
                passed: true,
                warning: false,
                detail: format!("Steam branch '{b}' validated."),
            });
            b
        }
        Err(err) => {
            checks.push(PreflightCheckItem {
                label: "Branch",
                passed: false,
                warning: false,
                detail: err.clone(),
            });
            block(err);
            server.branch.clone()
        }
    };

    // 3. SteamCMD availability.
    if operation.modifies_server_files() {
        if steamcmd.status.is_usable() && steamcmd.executable_path.is_some() {
            checks.push(PreflightCheckItem {
                label: "SteamCMD",
                passed: true,
                warning: false,
                detail: format!(
                    "Detected via {} ({}).",
                    steamcmd.source.label(),
                    steamcmd
                        .executable_path
                        .as_ref()
                        .map(|p| p.display().to_string())
                        .unwrap_or_default()
                ),
            });
        } else {
            let msg = steamcmd.message.clone();
            checks.push(PreflightCheckItem {
                label: "SteamCMD",
                passed: false,
                warning: false,
                detail: msg.clone(),
            });
            block(msg);
        }
    }

    // 4. Conflicting operation / active server check.
    if let Some(owner) = conflicting_job_owner {
        let msg = format!("Another operation already owns this installation ({owner}).");
        checks.push(PreflightCheckItem {
            label: "Operation Lock",
            passed: false,
            warning: false,
            detail: msg.clone(),
        });
        block(msg);
    } else {
        checks.push(PreflightCheckItem {
            label: "Operation Lock",
            passed: true,
            warning: false,
            detail: "No conflicting installation task active.".to_string(),
        });
    }

    if server_is_running && operation.modifies_server_files() {
        let msg =
            "Server is currently running. Stop it before updating or repairing files.".to_string();
        checks.push(PreflightCheckItem {
            label: "Server Process",
            passed: false,
            warning: false,
            detail: msg.clone(),
        });
        block(msg);
    } else {
        checks.push(PreflightCheckItem {
            label: "Server Process",
            passed: true,
            warning: false,
            detail: "Server is stopped.".to_string(),
        });
    }

    // 5. Target directory & overlap validation (reuses Phase 6 read-only assessment).
    let others: Vec<Server> = all_servers
        .iter()
        .filter(|s| s.id != server.id)
        .cloned()
        .collect();
    let dir_str = server.install_path.to_string_lossy();
    let dir = assess_directory(&dir_str, &others);

    let overlaps_other = others
        .iter()
        .filter(|s| !s.is_remote)
        .any(|s| paths_overlap(&server.install_path, &s.install_path));

    if overlaps_other {
        let msg = "Installation directory overlaps another managed server.".to_string();
        checks.push(PreflightCheckItem {
            label: "Target Folder",
            passed: false,
            warning: false,
            detail: msg.clone(),
        });
        block(msg);
    } else {
        match dir.status {
            DirectoryStatus::FilesystemRoot
            | DirectoryStatus::IsFile
            | DirectoryStatus::EmptyPath => {
                checks.push(PreflightCheckItem {
                    label: "Target Folder",
                    passed: false,
                    warning: false,
                    detail: dir.message.clone(),
                });
                block(dir.message.clone());
            }
            DirectoryStatus::NonEmptyUnrelated if operation == OperationKind::InstallServer => {
                let msg = "Target folder contains unrelated files. Choose a dedicated folder before installing.".to_string();
                checks.push(PreflightCheckItem {
                    label: "Target Folder",
                    passed: false,
                    warning: false,
                    detail: msg.clone(),
                });
                block(msg);
            }
            DirectoryStatus::ExistingInstallation => {
                existing_data_protected = true;
                if operation == OperationKind::InstallServer {
                    let msg = "Existing installation detected. Use Update or Validate & Repair instead of a fresh install.".to_string();
                    checks.push(PreflightCheckItem {
                        label: "Existing Files",
                        passed: false,
                        warning: true,
                        detail: msg.clone(),
                    });
                    block(msg);
                } else {
                    has_warning = true;
                    checks.push(PreflightCheckItem {
                        label: "Existing Files",
                        passed: true,
                        warning: true,
                        detail: "Existing installation detected; worlds and INI configs are protected from automatic overwrite.".to_string(),
                    });
                }
            }
            DirectoryStatus::MissingParent | DirectoryStatus::PermissionDenied => {
                checks.push(PreflightCheckItem {
                    label: "Target Folder",
                    passed: false,
                    warning: false,
                    detail: dir.message.clone(),
                });
                block(dir.message.clone());
            }
            _ => {
                checks.push(PreflightCheckItem {
                    label: "Target Folder",
                    passed: true,
                    warning: false,
                    detail: "Path validated read-only.".to_string(),
                });
            }
        }
    }

    // 6. Readiness protection (Phase 6 -> Phase 7 contract).
    if readiness == InstallationReadiness::ExistingDetected
        && operation == OperationKind::InstallServer
    {
        existing_data_protected = true;
        let msg = "Server was imported as existing_detected. Fresh install is blocked to protect worlds and configuration.".to_string();
        checks.push(PreflightCheckItem {
            label: "Readiness Guard",
            passed: false,
            warning: true,
            detail: msg.clone(),
        });
        block(msg);
    } else if readiness == InstallationReadiness::InstallationIncomplete {
        has_warning = true;
        checks.push(PreflightCheckItem {
            label: "Readiness Guard",
            passed: true,
            warning: true,
            detail: "Incomplete installation detected — partial files will be preserved for retry."
                .to_string(),
        });
    }

    // 7. Storage space check (unknown stays unknown — never treated as 0).
    let free_bytes = dir.disk_available_bytes;
    match free_bytes {
        Some(free) if free < RECOMMENDED_MIN_FREE_BYTES => {
            has_warning = true;
            let gib = free as f64 / (1024.0 * 1024.0 * 1024.0);
            let msg = format!(
                "Low storage: {gib:.2} GiB free. At least 8 GiB recommended for download and staging overhead."
            );
            checks.push(PreflightCheckItem {
                label: "Disk Space",
                passed: false,
                warning: true,
                detail: msg.clone(),
            });
            if free < 2 * 1024 * 1024 * 1024 && operation.modifies_server_files() {
                block(format!(
                    "Insufficient storage ({gib:.2} GiB free; minimum 2 GiB required to start)."
                ));
            }
        }
        Some(free) => {
            let gib = free as f64 / (1024.0 * 1024.0 * 1024.0);
            checks.push(PreflightCheckItem {
                label: "Disk Space",
                passed: true,
                warning: false,
                detail: format!("{gib:.1} GiB available on target volume."),
            });
        }
        None => {
            has_warning = true;
            checks.push(PreflightCheckItem {
                label: "Disk Space",
                passed: true,
                warning: true,
                detail: "Available storage could not be measured (not treated as zero)."
                    .to_string(),
            });
        }
    }

    let status = if blocked.is_some() {
        PreflightStatus::Blocked
    } else if has_warning {
        PreflightStatus::ReadyWithWarning
    } else {
        PreflightStatus::Ready
    };

    PreflightReport {
        server_id: server.id,
        server_name: server.name.clone(),
        operation,
        branch: branch_clean,
        install_path: server.install_path.clone(),
        readiness,
        status,
        free_bytes,
        existing_data_protected,
        checks,
        blocking_reason: blocked,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::steamcmd_engine::detection::{SteamCmdSource, SteamCmdStatus};
    use psm_core::models::{RconConfig, RestApiConfig, ServerPorts, ServerStatus};

    fn make_server(id: i64, path: PathBuf, is_remote: bool, branch: &str) -> Server {
        Server {
            id,
            name: format!("Server {id}"),
            description: String::new(),
            install_path: path,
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
            preset: "Balanced".into(),
            startup_args: None,
            crossplay_platforms: String::new(),
            auto_start: false,
            auto_restart_schedule: None,
            created_at: String::new(),
            last_started: None,
            config_json: "{}".into(),
            branch: branch.into(),
            host: "127.0.0.1".into(),
            is_remote,
            auto_restart: false,
            run_as_admin: false,
            optimize_ram: false,
        }
    }

    fn ready_steamcmd() -> SteamCmdDiscovery {
        SteamCmdDiscovery {
            status: SteamCmdStatus::Ready,
            executable_path: Some(PathBuf::from(r"C:\steamcmd\steamcmd.exe")),
            working_dir: Some(PathBuf::from(r"C:\steamcmd")),
            source: SteamCmdSource::AppManaged,
            platform: "Windows",
            message: "Ready".into(),
            supports_auto_bootstrap: true,
        }
    }

    #[test]
    fn blocks_remote_existing_detected_running_and_bad_branch() {
        let tmp = tempfile::tempdir().unwrap();
        let target = tmp.path().join("SrvA");

        // Remote blocked.
        let remote = make_server(1, PathBuf::new(), true, "public");
        let r = run_preflight(
            &remote,
            &[],
            OperationKind::InstallServer,
            InstallationReadiness::RemoteRegistration,
            &ready_steamcmd(),
            false,
            None,
        );
        assert_eq!(r.status, PreflightStatus::Blocked);

        // Existing detected blocks blind fresh install, permits update.
        let local = make_server(2, target.clone(), false, "public");
        let fresh = run_preflight(
            &local,
            &[],
            OperationKind::InstallServer,
            InstallationReadiness::ExistingDetected,
            &ready_steamcmd(),
            false,
            None,
        );
        assert_eq!(fresh.status, PreflightStatus::Blocked);
        assert!(fresh.existing_data_protected);

        // Running server blocks modifying operation.
        let running = run_preflight(
            &local,
            &[],
            OperationKind::UpdateServer,
            InstallationReadiness::ExistingDetected,
            &ready_steamcmd(),
            true,
            None,
        );
        assert_eq!(running.status, PreflightStatus::Blocked);

        // Invalid branch blocked without rewriting to public.
        let bad_branch = make_server(3, target, false, "+quit");
        let bb = run_preflight(
            &bad_branch,
            &[],
            OperationKind::InstallServer,
            InstallationReadiness::InstallationRequired,
            &ready_steamcmd(),
            false,
            None,
        );
        assert_eq!(bb.status, PreflightStatus::Blocked);
    }
}
