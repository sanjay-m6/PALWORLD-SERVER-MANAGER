//! Safe, non-invasive SteamCMD discovery (never scans full drives or launches binaries).

use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SteamCmdStatus {
    #[default]
    NotConfigured,
    NotFound,
    Detected,
    VerificationRequired,
    Ready,
    Preparing,
    Updating,
    Busy,
    Failed,
    Unsupported,
}

impl SteamCmdStatus {
    pub const fn label(self) -> &'static str {
        match self {
            SteamCmdStatus::NotConfigured => "Not configured",
            SteamCmdStatus::NotFound => "Not found",
            SteamCmdStatus::Detected => "Detected",
            SteamCmdStatus::VerificationRequired => "Verification required",
            SteamCmdStatus::Ready => "Ready",
            SteamCmdStatus::Preparing => "Preparing",
            SteamCmdStatus::Updating => "Updating",
            SteamCmdStatus::Busy => "Busy",
            SteamCmdStatus::Failed => "Failed",
            SteamCmdStatus::Unsupported => "Unsupported",
        }
    }

    pub const fn is_usable(self) -> bool {
        matches!(
            self,
            SteamCmdStatus::Detected | SteamCmdStatus::VerificationRequired | SteamCmdStatus::Ready
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SteamCmdSource {
    CustomConfigured,
    AppManaged,
    WellKnownLocation,
    EnvironmentPath,
    #[default]
    None,
}

impl SteamCmdSource {
    pub const fn label(self) -> &'static str {
        match self {
            SteamCmdSource::CustomConfigured => "Custom path",
            SteamCmdSource::AppManaged => "Application-managed",
            SteamCmdSource::WellKnownLocation => "System location",
            SteamCmdSource::EnvironmentPath => "PATH environment",
            SteamCmdSource::None => "Not located",
        }
    }
}

#[derive(Debug, Clone)]
pub struct SteamCmdDiscovery {
    pub status: SteamCmdStatus,
    pub executable_path: Option<PathBuf>,
    pub working_dir: Option<PathBuf>,
    pub source: SteamCmdSource,
    pub platform: &'static str,
    pub message: String,
    pub supports_auto_bootstrap: bool,
}

impl Default for SteamCmdDiscovery {
    fn default() -> Self {
        Self {
            status: SteamCmdStatus::NotConfigured,
            executable_path: None,
            working_dir: None,
            source: SteamCmdSource::None,
            platform: current_platform_label(),
            message: "SteamCMD has not been located yet.".to_string(),
            supports_auto_bootstrap: cfg!(target_os = "windows"),
        }
    }
}

pub const fn current_platform_label() -> &'static str {
    if cfg!(target_os = "windows") {
        "Windows"
    } else if cfg!(target_os = "macos") {
        "macOS"
    } else if cfg!(target_os = "linux") {
        "Linux"
    } else {
        "Unknown"
    }
}

/// Validates a single explicit SteamCMD candidate path without executing it.
pub fn validate_candidate(candidate: &Path, source: SteamCmdSource) -> SteamCmdDiscovery {
    let platform = current_platform_label();
    let supports_auto_bootstrap = cfg!(target_os = "windows");

    let meta = match std::fs::symlink_metadata(candidate) {
        Ok(m) => m,
        Err(err) => {
            return SteamCmdDiscovery {
                status: SteamCmdStatus::NotFound,
                executable_path: None,
                working_dir: None,
                source,
                platform,
                message: format!("Candidate path unavailable: {err}"),
                supports_auto_bootstrap,
            };
        }
    };

    // Resolve symlinks safely (rejecting broken links).
    let resolved = if meta.file_type().is_symlink() {
        match std::fs::canonicalize(candidate) {
            Ok(p) => p,
            Err(err) => {
                return SteamCmdDiscovery {
                    status: SteamCmdStatus::Failed,
                    executable_path: None,
                    working_dir: None,
                    source,
                    platform,
                    message: format!("Broken symlink at selected SteamCMD path: {err}"),
                    supports_auto_bootstrap,
                };
            }
        }
    } else {
        candidate.to_path_buf()
    };

    let target_meta = match std::fs::metadata(&resolved) {
        Ok(m) => m,
        Err(err) => {
            return SteamCmdDiscovery {
                status: SteamCmdStatus::NotFound,
                executable_path: None,
                working_dir: None,
                source,
                platform,
                message: format!("Cannot inspect SteamCMD binary: {err}"),
                supports_auto_bootstrap,
            };
        }
    };

    if !target_meta.is_file() {
        return SteamCmdDiscovery {
            status: SteamCmdStatus::Unsupported,
            executable_path: None,
            working_dir: None,
            source,
            platform,
            message: "Selected path is a directory, not a SteamCMD executable.".to_string(),
            supports_auto_bootstrap,
        };
    }

    let fname = resolved
        .file_name()
        .map(|n| n.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();

    let name_ok = if cfg!(target_os = "windows") {
        fname == "steamcmd.exe"
    } else {
        fname == "steamcmd.sh" || fname == "steamcmd"
    };

    if !name_ok {
        return SteamCmdDiscovery {
            status: SteamCmdStatus::Unsupported,
            executable_path: Some(resolved),
            working_dir: None,
            source,
            platform,
            message: if cfg!(target_os = "windows") {
                "Expected steamcmd.exe on Windows.".to_string()
            } else {
                "Expected steamcmd or steamcmd.sh on Unix systems.".to_string()
            },
            supports_auto_bootstrap,
        };
    }

    let Some(working_dir) = resolved.parent().map(Path::to_path_buf) else {
        return SteamCmdDiscovery {
            status: SteamCmdStatus::Failed,
            executable_path: Some(resolved),
            working_dir: None,
            source,
            platform,
            message: "Unable to determine SteamCMD working directory.".to_string(),
            supports_auto_bootstrap,
        };
    };

    if !working_dir.is_dir() {
        return SteamCmdDiscovery {
            status: SteamCmdStatus::Failed,
            executable_path: Some(resolved),
            working_dir: None,
            source,
            platform,
            message: "SteamCMD working directory is missing or inaccessible.".to_string(),
            supports_auto_bootstrap,
        };
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if target_meta.permissions().mode() & 0o111 == 0 {
            return SteamCmdDiscovery {
                status: SteamCmdStatus::Failed,
                executable_path: Some(resolved),
                working_dir: Some(working_dir),
                source,
                platform,
                message: "SteamCMD launcher is missing execute permission.".to_string(),
                supports_auto_bootstrap,
            };
        }
    }

    SteamCmdDiscovery {
        status: SteamCmdStatus::Detected,
        executable_path: Some(resolved),
        working_dir: Some(working_dir),
        source,
        platform,
        message: "Executable located and structurally valid. Verify setup or start an install to confirm runtime readiness.".to_string(),
        supports_auto_bootstrap,
    }
}

/// Discovers SteamCMD from configured path, app-managed folder, well-known locations, and `PATH`.
/// Never recursively scans drives and never spawns SteamCMD.
pub fn detect_steamcmd(custom_path: Option<&str>, app_managed_exe: &Path) -> SteamCmdDiscovery {
    // 1. Honor explicit user-configured path strictly (never silently fall back over a bad custom path).
    if let Some(raw) = custom_path
        .map(|s| s.trim().trim_matches('"'))
        .filter(|s| !s.is_empty())
    {
        return validate_candidate(Path::new(raw), SteamCmdSource::CustomConfigured);
    }

    // 2. Application-managed directory.
    if app_managed_exe.exists() {
        let res = validate_candidate(app_managed_exe, SteamCmdSource::AppManaged);
        if res.status.is_usable() {
            return res;
        }
    }

    // 3. Well-known platform locations (targeted checks only; zero full-drive recursion).
    for candidate in well_known_locations() {
        if candidate.exists() {
            let res = validate_candidate(&candidate, SteamCmdSource::WellKnownLocation);
            if res.status.is_usable() {
                return res;
            }
        }
    }

    // 4. `PATH` lookup.
    if let Some(path_var) = std::env::var_os("PATH") {
        let bin_names: &[&str] = if cfg!(target_os = "windows") {
            &["steamcmd.exe"]
        } else {
            &["steamcmd", "steamcmd.sh"]
        };
        for dir in std::env::split_paths(&path_var) {
            for bin in bin_names {
                let candidate = dir.join(bin);
                if candidate.exists() {
                    let res = validate_candidate(&candidate, SteamCmdSource::EnvironmentPath);
                    if res.status.is_usable() {
                        return res;
                    }
                }
            }
        }
    }

    SteamCmdDiscovery {
        status: SteamCmdStatus::NotFound,
        executable_path: None,
        working_dir: None,
        source: SteamCmdSource::None,
        platform: current_platform_label(),
        message: "SteamCMD is required to download and update local Palworld dedicated servers."
            .to_string(),
        supports_auto_bootstrap: cfg!(target_os = "windows"),
    }
}

fn well_known_locations() -> Vec<PathBuf> {
    if cfg!(target_os = "windows") {
        vec![
            PathBuf::from(r"C:\steamcmd\steamcmd.exe"),
            PathBuf::from(r"D:\steamcmd\steamcmd.exe"),
            PathBuf::from(r"C:\Program Files (x86)\SteamCMD\steamcmd.exe"),
        ]
    } else {
        let mut list = vec![
            PathBuf::from("/usr/games/steamcmd"),
            PathBuf::from("/usr/bin/steamcmd"),
            PathBuf::from("/opt/steamcmd/steamcmd.sh"),
        ];
        if let Some(home) = std::env::var_os("HOME") {
            let h = PathBuf::from(home);
            list.push(h.join(".steam").join("steamcmd").join("steamcmd.sh"));
            list.push(h.join("steamcmd").join("steamcmd.sh"));
        }
        list
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_spaces_unicode_and_rejects_directories_and_wrong_names() {
        let tmp = tempfile::tempdir().unwrap();
        let good_dir = tmp.path().join("Steam Tools データ");
        std::fs::create_dir_all(&good_dir).unwrap();
        let exe_name = if cfg!(target_os = "windows") {
            "steamcmd.exe"
        } else {
            "steamcmd.sh"
        };
        let exe = good_dir.join(exe_name);
        std::fs::write(&exe, b"synthetic").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = std::fs::metadata(&exe).unwrap().permissions();
            perms.set_mode(0o755);
            let _ = std::fs::set_permissions(&exe, perms);
        }

        let ok = detect_steamcmd(Some(&exe.to_string_lossy()), Path::new("unused"));
        assert_eq!(ok.status, SteamCmdStatus::Detected);
        assert_eq!(ok.source, SteamCmdSource::CustomConfigured);
        assert_eq!(ok.working_dir.as_deref(), Some(good_dir.as_path()));

        let dir_err = validate_candidate(&good_dir, SteamCmdSource::CustomConfigured);
        assert_eq!(dir_err.status, SteamCmdStatus::Unsupported);

        let wrong = good_dir.join("not_steam.exe");
        std::fs::write(&wrong, b"x").unwrap();
        assert_eq!(
            validate_candidate(&wrong, SteamCmdSource::CustomConfigured).status,
            SteamCmdStatus::Unsupported
        );

        let missing = tmp.path().join("nope").join(exe_name);
        assert_eq!(
            detect_steamcmd(Some(&missing.to_string_lossy()), &exe).status,
            SteamCmdStatus::NotFound,
            "invalid custom path must never silently fall back to app-managed copy"
        );
    }
}
