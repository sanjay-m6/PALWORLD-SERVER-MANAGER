use anyhow::{Context, Result};
/// SteamCMD Service
///
/// Downloads, installs, and manages SteamCMD for Palworld Dedicated Server installation.
/// Palworld Dedicated Server Steam App ID: 2394010
use std::io::Cursor;
use std::path::PathBuf;

const PALWORLD_SERVER_APP_ID: &str = "2394010";

#[cfg(target_os = "windows")]
const STEAMCMD_URL: &str = "https://steamcdn-a.akamaihd.net/client/installer/steamcmd.zip";
#[cfg(target_os = "macos")]
const STEAMCMD_URL: &str = "https://steamcdn-a.akamaihd.net/client/installer/steamcmd_osx.tar.gz";
#[cfg(all(unix, not(target_os = "macos")))]
const STEAMCMD_URL: &str = "https://steamcdn-a.akamaihd.net/client/installer/steamcmd_linux.tar.gz";

pub struct SteamCmdService {
    base_dir: PathBuf,
}

impl SteamCmdService {
    pub fn new(base_dir: PathBuf) -> Self {
        Self { base_dir }
    }

    pub fn get_steamcmd_dir(&self) -> PathBuf {
        self.base_dir.join("steamcmd")
    }

    pub fn write_optimization_config(&self) {
        let dir = self.get_steamcmd_dir();
        if let Err(e) = std::fs::create_dir_all(&dir) {
            log::error!(
                "[STEAMCMD] Failed to create SteamCMD directory for optimization config: {}",
                e
            );
            return;
        }
        let cfg_path = dir.join("steam_dev.cfg");
        let cfg_content = "\
@nClientDownloadEnableHTTP2PlatformWindows 1
@fDownloadRateImprovementToAddAnotherConnection 1.1
@cMaxInitialDownloadSources 15
";
        if let Err(e) = std::fs::write(&cfg_path, cfg_content) {
            log::error!(
                "[STEAMCMD] Failed to write steam_dev.cfg optimization: {}",
                e
            );
        } else {
            log::info!("[STEAMCMD] Successfully applied download speed optimization configs");
        }
    }

    pub fn get_steamcmd_exe(&self) -> PathBuf {
        #[cfg(target_os = "windows")]
        {
            self.get_steamcmd_dir().join("steamcmd.exe")
        }
        #[cfg(not(target_os = "windows"))]
        {
            self.get_steamcmd_dir().join("steamcmd.sh")
        }
    }

    pub fn is_installed(&self) -> bool {
        self.get_steamcmd_exe().exists()
    }

    /// Resolves the SteamCMD executable to use, preferring a user-configured custom
    /// path over the app-managed default location. Pure path resolution -- does not
    /// check existence or install anything. Use `ensure_available` when you need a
    /// path that's guaranteed to actually work.
    pub fn resolve_configured_exe(&self, custom_path: Option<String>) -> PathBuf {
        match custom_path
            .map(|p| p.trim().to_string())
            .filter(|p| !p.is_empty())
        {
            Some(p) => PathBuf::from(p),
            None => self.get_steamcmd_exe(),
        }
    }

    /// The single guarded path every caller should use to obtain a working SteamCMD
    /// executable, instead of re-implementing this resolution/auto-install logic.
    ///
    /// - A user-configured custom path is used as-is and is never silently overridden:
    ///   if it doesn't exist, that's a configuration error to report, not a cue to
    ///   auto-download a second copy behind the user's back.
    /// - If no custom path is configured and a known-good (already-existing) default
    ///   install is present, it's used as-is -- no redundant re-download.
    /// - Only when neither applies (no custom path, nothing installed yet) does this
    ///   automatically download and install SteamCMD.
    pub async fn ensure_available(&self, custom_path: Option<String>) -> Result<PathBuf> {
        let custom_path = custom_path
            .map(|p| p.trim().to_string())
            .filter(|p| !p.is_empty());

        if let Some(path) = custom_path {
            let p = PathBuf::from(&path);
            if p.exists() {
                return Ok(p);
            }
            anyhow::bail!(
                "Configured SteamCMD path '{}' does not exist. Please fix it in Settings, or clear it to use the automatically-managed installation.",
                p.display()
            );
        }

        let default_exe = self.get_steamcmd_exe();
        if default_exe.exists() {
            return Ok(default_exe);
        }

        log::info!("[STEAMCMD] No installation found and no custom path configured. Installing automatically...");
        self.install()
            .await
            .context("Failed to automatically install SteamCMD")?;

        if !default_exe.exists() {
            anyhow::bail!(
                "SteamCMD installation finished but the executable still could not be found at '{}'.",
                default_exe.display()
            );
        }

        Ok(default_exe)
    }

    /// Download and install SteamCMD
    pub async fn install(&self) -> Result<()> {
        let install_dir = self.get_steamcmd_dir();
        if !install_dir.exists() {
            std::fs::create_dir_all(&install_dir)?;
        }

        log::info!("[STEAMCMD] Downloading SteamCMD from {}", STEAMCMD_URL);
        let response = reqwest::get(STEAMCMD_URL)
            .await
            .context("Failed to download SteamCMD")?;

        let bytes = response
            .bytes()
            .await
            .context("Failed to read SteamCMD download")?;

        let target_dir = install_dir.clone();
        tokio::task::spawn_blocking(move || -> Result<()> {
            #[cfg(target_os = "windows")]
            {
                let mut archive = zip::ZipArchive::new(Cursor::new(bytes))?;
                archive.extract(&target_dir)?;
            }
            #[cfg(not(target_os = "windows"))]
            {
                let decoder = flate2::read::GzDecoder::new(Cursor::new(bytes));
                let mut archive = tar::Archive::new(decoder);
                archive.unpack(&target_dir)?;
            }
            Ok(())
        })
        .await??;

        // Belt-and-suspenders: make sure the launcher script is executable. Archive
        // permission bits aren't always reliably preserved across extraction methods.
        #[cfg(not(target_os = "windows"))]
        {
            let exe = install_dir.join("steamcmd.sh");
            if exe.exists() {
                use std::os::unix::fs::PermissionsExt;
                if let Ok(meta) = std::fs::metadata(&exe) {
                    let mut perms = meta.permissions();
                    perms.set_mode(perms.mode() | 0o111);
                    let _ = std::fs::set_permissions(&exe, perms);
                }
            }
        }

        log::info!("[STEAMCMD] Installed at {:?}", install_dir);
        Ok(())
    }

    /// Install or update Palworld Dedicated Server
    pub async fn install_palworld_server(
        &self,
        app_handle: crate::hub::ServiceContext,
        install_path: &str,
        branch: Option<&str>,
    ) -> Result<String> {
        let state = app_handle.hub();
        let custom_path: Option<String> = state.as_ref().and_then(|s| {
            if let Ok(db) = s.db.lock() {
                db.get_setting("steamcmd_path").unwrap_or(None)
            } else {
                None
            }
        });
        let steamcmd_exe = self.ensure_available(custom_path).await?;

        std::fs::create_dir_all(install_path)?;

        // Cleanup corrupted SteamCMD downloading state if it exists
        let downloading_path = std::path::PathBuf::from(install_path)
            .join("steamapps")
            .join("downloading");
        if downloading_path.exists() {
            log::info!(
                "[STEAMCMD] Cleaning up existing downloading directory to prevent corruption"
            );
            let _ = std::fs::remove_dir_all(&downloading_path);
        }

        log::info!("[STEAMCMD] Installing Palworld server to {}", install_path);

        #[derive(Clone, serde::Serialize)]
        #[serde(rename_all = "camelCase")]
        struct InstallProgressPayload {
            install_path: String,
            status: String,
            progress: f32,
            bytes_downloaded: u64,
            bytes_total: u64,
        }

        #[derive(Clone, serde::Serialize)]
        #[serde(rename_all = "camelCase")]
        struct InstallLogPayload {
            install_path: String,
            line: String,
        }

        self.write_optimization_config();

        let normalized_install_path = install_path.replace("\\", "/");

        let mut args = vec![
            "+force_install_dir".to_string(),
            normalized_install_path,
            "+login".to_string(),
            "anonymous".to_string(),
            "+@nClientDownloadEnableHTTP2PlatformWindows".to_string(),
            "1".to_string(),
            "+@fDownloadRateImprovementToAddAnotherConnection".to_string(),
            "1.1".to_string(),
            "+@cMaxInitialDownloadSources".to_string(),
            "15".to_string(),
            "+app_update".to_string(),
            PALWORLD_SERVER_APP_ID.to_string(),
        ];

        if let Some(branch_name) = branch {
            let trimmed = branch_name.trim();
            if !trimmed.is_empty() && trimmed != "public" {
                args.push("-beta".to_string());
                args.push(trimmed.to_string());
            }
        }

        args.push("validate".to_string());
        args.push("+quit".to_string());

        let mut cmd = tokio::process::Command::new(&steamcmd_exe);
        cmd.args(&args)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());

        #[cfg(target_os = "windows")]
        {
            cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
        }

        let mut child = cmd.spawn().context("Failed to spawn SteamCMD")?;

        use tokio::io::AsyncReadExt;
        let mut stdout = child.stdout.take().context("Failed to get stdout")?;
        let mut stderr = child.stderr.take().context("Failed to get stderr")?;

        // Spawn a background task to drain stderr to prevent deadlock
        let stderr_handle = tokio::spawn(async move {
            let mut err_buffer = [0u8; 1024];
            let mut accumulated_err = Vec::new();
            while let Ok(n) = stderr.read(&mut err_buffer).await {
                if n == 0 {
                    break;
                }
                accumulated_err.extend_from_slice(&err_buffer[..n]);
            }
            accumulated_err
        });

        let mut buffer = [0u8; 1024];
        let mut accumulated = Vec::new();
        let mut full_stdout = String::new();
        let mut last_progress_pct = -1.0f32;

        // e.g. "Update state (0x61) downloading, progress: 1.25 (1254321 / 100000000)"
        let progress_re = regex::Regex::new(
            r"Update state \((0x[0-9a-fA-F]+)\) ([^,]+), progress: ([0-9.]+)\s+\((\d+)\s+/\s+(\d+)\)"
        ).unwrap();
        let percent_re = regex::Regex::new(
            r"\[\s*([0-9.]+)%\]\s*(.*?)(?:\s*\(([\d,]+)\s+of\s+([\d,]+)\s*(?:KB|MB|B)?\))?$",
        )
        .unwrap();

        while let Ok(n) = stdout.read(&mut buffer).await {
            if n == 0 {
                break;
            }

            for &byte in &buffer[..n] {
                if byte == b'\n' || byte == b'\r' {
                    if !accumulated.is_empty() {
                        let line_str = String::from_utf8_lossy(&accumulated).to_string();
                        let trimmed = line_str.trim();
                        if !trimmed.is_empty() {
                            log::info!("[STEAMCMD] {}", trimmed);
                            full_stdout.push_str(trimmed);
                            full_stdout.push('\n');

                            if let Some(caps) = progress_re.captures(trimmed) {
                                let status = caps.get(2).map_or("", |m| m.as_str());
                                let progress: f32 = caps
                                    .get(3)
                                    .map_or(0.0, |m| m.as_str().parse().unwrap_or(0.0));
                                let downloaded: u64 =
                                    caps.get(4).map_or(0, |m| m.as_str().parse().unwrap_or(0));
                                let total: u64 =
                                    caps.get(5).map_or(0, |m| m.as_str().parse().unwrap_or(0));

                                // Throttle progress log and IPC events to prevent UI freezing
                                let should_emit = (progress - last_progress_pct).abs() >= 0.5
                                    || progress >= 100.0;
                                if should_emit {
                                    last_progress_pct = progress;

                                    app_handle.emit_legacy(
                                        "install-log",
                                        InstallLogPayload {
                                            install_path: install_path.to_string(),
                                            line: format!("{}\n", trimmed),
                                        },
                                    );

                                    app_handle.emit_legacy(
                                        "install-progress",
                                        InstallProgressPayload {
                                            install_path: install_path.to_string(),
                                            status: status.to_string(),
                                            progress,
                                            bytes_downloaded: downloaded,
                                            bytes_total: total,
                                        },
                                    );
                                }
                            } else if let Some(caps) = percent_re.captures(trimmed) {
                                let progress: f32 = caps
                                    .get(1)
                                    .map_or(0.0, |m| m.as_str().parse().unwrap_or(0.0));
                                let status = caps.get(2).map_or("", |m| m.as_str().trim());
                                let dl_val: u64 = caps.get(3).map_or(0, |m| {
                                    m.as_str().replace(',', "").parse().unwrap_or(0)
                                }) * 1024;
                                let tot_val: u64 = caps.get(4).map_or(0, |m| {
                                    m.as_str().replace(',', "").parse().unwrap_or(0)
                                }) * 1024;

                                let should_emit = (progress - last_progress_pct).abs() >= 0.5
                                    || progress >= 100.0;
                                if should_emit {
                                    last_progress_pct = progress;

                                    app_handle.emit_legacy(
                                        "install-log",
                                        InstallLogPayload {
                                            install_path: install_path.to_string(),
                                            line: format!("{}\n", trimmed),
                                        },
                                    );

                                    app_handle.emit_legacy(
                                        "install-progress",
                                        InstallProgressPayload {
                                            install_path: install_path.to_string(),
                                            status: status.to_string(),
                                            progress,
                                            bytes_downloaded: dl_val,
                                            bytes_total: tot_val,
                                        },
                                    );
                                }
                            } else {
                                // Always emit non-progress lines immediately
                                app_handle.emit_legacy(
                                    "install-log",
                                    InstallLogPayload {
                                        install_path: install_path.to_string(),
                                        line: format!("{}\n", trimmed),
                                    },
                                );
                            }
                        }
                        accumulated.clear();
                    }
                } else {
                    accumulated.push(byte);
                }
            }
        }

        if !accumulated.is_empty() {
            let line_str = String::from_utf8_lossy(&accumulated).to_string();
            let trimmed = line_str.trim();
            if !trimmed.is_empty() {
                log::info!("[STEAMCMD] {}", trimmed);
                full_stdout.push_str(trimmed);
                full_stdout.push('\n');

                app_handle.emit_legacy(
                    "install-log",
                    InstallLogPayload {
                        install_path: install_path.to_string(),
                        line: format!("{}\n", trimmed),
                    },
                );
            }
        }

        let status = child.wait().await?;
        if !status.success() {
            let stderr_bytes = stderr_handle.await.unwrap_or_default();
            let stderr_str = String::from_utf8_lossy(&stderr_bytes).into_owned();
            log::error!("[STEAMCMD] Install failed: {}", stderr_str);
            anyhow::bail!(
                "SteamCMD failed with exit code {:?}. stderr: {}",
                status.code(),
                stderr_str
            );
        }

        log::info!("[STEAMCMD] Palworld server installed successfully");

        // Emit final success event
        app_handle.emit_legacy(
            "install-progress",
            InstallProgressPayload {
                install_path: install_path.to_string(),
                status: "finished".to_string(),
                progress: 100.0,
                bytes_downloaded: 0,
                bytes_total: 0,
            },
        );

        Ok(full_stdout)
    }

    /// Update an existing Palworld server installation
    pub async fn update_server(
        &self,
        app_handle: crate::hub::ServiceContext,
        install_path: &str,
        branch: Option<&str>,
    ) -> Result<String> {
        self.install_palworld_server(app_handle, install_path, branch)
            .await
    }

    /// Validate server files
    pub async fn validate_server(
        &self,
        app_handle: crate::hub::ServiceContext,
        install_path: &str,
        branch: Option<&str>,
    ) -> Result<String> {
        self.install_palworld_server(app_handle, install_path, branch)
            .await
    }

    /// Repair SteamCMD installation
    pub async fn repair(&self) -> Result<()> {
        let install_dir = self.get_steamcmd_dir();

        // Remove exe and cache but keep steamapps
        let exe_path = self.get_steamcmd_exe();
        if exe_path.exists() {
            let _ = std::fs::remove_file(&exe_path);
        }

        for subdir in ["appcache", "package"] {
            let dir = install_dir.join(subdir);
            if dir.exists() {
                let _ = std::fs::remove_dir_all(&dir);
            }
        }

        log::info!("[STEAMCMD] Repairing - re-downloading...");
        self.install().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn service_in(dir: &std::path::Path) -> SteamCmdService {
        SteamCmdService::new(dir.to_path_buf())
    }

    #[test]
    fn test_get_steamcmd_exe_uses_platform_correct_name() {
        let tmp = tempfile::tempdir().unwrap();
        let svc = service_in(tmp.path());
        let exe = svc.get_steamcmd_exe();

        #[cfg(target_os = "windows")]
        assert_eq!(exe.file_name().unwrap(), "steamcmd.exe");
        #[cfg(not(target_os = "windows"))]
        assert_eq!(exe.file_name().unwrap(), "steamcmd.sh");
    }

    #[test]
    fn test_is_installed_false_when_nothing_on_disk() {
        let tmp = tempfile::tempdir().unwrap();
        let svc = service_in(tmp.path());
        assert!(!svc.is_installed());
    }

    #[test]
    fn test_is_installed_true_once_exe_exists() {
        let tmp = tempfile::tempdir().unwrap();
        let svc = service_in(tmp.path());
        let exe = svc.get_steamcmd_exe();
        std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
        std::fs::write(&exe, b"fake").unwrap();
        assert!(svc.is_installed());
    }

    #[test]
    fn test_resolve_configured_exe_prefers_custom_path() {
        let tmp = tempfile::tempdir().unwrap();
        let svc = service_in(tmp.path());
        let custom = "/some/custom/steamcmd".to_string();
        let resolved = svc.resolve_configured_exe(Some(custom.clone()));
        assert_eq!(resolved, PathBuf::from(custom));
    }

    #[test]
    fn test_resolve_configured_exe_falls_back_to_default_when_custom_empty_or_whitespace() {
        let tmp = tempfile::tempdir().unwrap();
        let svc = service_in(tmp.path());
        assert_eq!(
            svc.resolve_configured_exe(Some("".to_string())),
            svc.get_steamcmd_exe()
        );
        assert_eq!(
            svc.resolve_configured_exe(Some("   ".to_string())),
            svc.get_steamcmd_exe()
        );
        assert_eq!(svc.resolve_configured_exe(None), svc.get_steamcmd_exe());
    }

    #[tokio::test]
    async fn test_ensure_available_uses_existing_custom_path_as_is() {
        let tmp = tempfile::tempdir().unwrap();
        let svc = service_in(tmp.path());

        let custom_exe = tmp.path().join("my_custom_steamcmd");
        std::fs::write(&custom_exe, b"fake").unwrap();

        let resolved = svc
            .ensure_available(Some(custom_exe.to_string_lossy().to_string()))
            .await
            .unwrap();
        assert_eq!(resolved, custom_exe);
    }

    #[tokio::test]
    async fn test_ensure_available_errors_on_invalid_custom_path_without_auto_installing() {
        let tmp = tempfile::tempdir().unwrap();
        let svc = service_in(tmp.path());

        let missing_custom = tmp.path().join("does_not_exist_steamcmd");
        let result = svc
            .ensure_available(Some(missing_custom.to_string_lossy().to_string()))
            .await;

        assert!(
            result.is_err(),
            "an invalid custom path must be reported, not silently replaced"
        );
        // Must NOT have fallen back to downloading into the default location.
        assert!(
            !svc.get_steamcmd_exe().exists(),
            "an invalid custom path must never trigger auto-install to the default location"
        );
    }

    #[tokio::test]
    async fn test_ensure_available_uses_existing_default_without_reinstalling() {
        let tmp = tempfile::tempdir().unwrap();
        let svc = service_in(tmp.path());

        let default_exe = svc.get_steamcmd_exe();
        std::fs::create_dir_all(default_exe.parent().unwrap()).unwrap();
        std::fs::write(&default_exe, b"already here").unwrap();
        let original_contents = std::fs::read(&default_exe).unwrap();

        let resolved = svc.ensure_available(None).await.unwrap();
        assert_eq!(resolved, default_exe);
        // Must not have been touched/redownloaded -- same bytes as before.
        assert_eq!(std::fs::read(&default_exe).unwrap(), original_contents);
    }
}
