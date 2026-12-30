//! OS auto-launch startup registration (Windows HKCU Run key; honest Linux stub).

use psm_core::error::AppResult;

#[cfg(windows)]
const RUN_KEY_PATH: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
#[cfg(windows)]
const RUN_VALUE_NAME: &str = "PalworldServerManager";

/// Trait allowing startup registry integration to be stubbed in automated tests.
pub trait StartupRegistry: Send + Sync {
    fn is_enabled(&self) -> AppResult<bool>;
    fn set_enabled(&self, enabled: bool) -> AppResult<()>;
}

/// Platform startup registry implementation.
#[derive(Debug, Default, Clone, Copy)]
pub struct NativeStartupRegistry;

impl StartupRegistry for NativeStartupRegistry {
    fn is_enabled(&self) -> AppResult<bool> {
        get_startup_enabled()
    }

    fn set_enabled(&self, enabled: bool) -> AppResult<()> {
        set_startup_enabled(enabled)
    }
}

/// Checks whether Palworld Server Manager is registered for launch at OS sign-in.
pub fn get_startup_enabled() -> AppResult<bool> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        use std::process::Command;

        let mut cmd = Command::new("reg");
        cmd.args(["query", RUN_KEY_PATH, "/v", RUN_VALUE_NAME]);
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW

        let output = cmd.output().map_err(|e| {
            psm_core::error::AppError::Platform(format!("Registry query failed: {}", e))
        })?;
        Ok(output.status.success())
    }

    #[cfg(not(windows))]
    {
        Ok(false)
    }
}

/// Enables or disables OS startup auto-launch (Windows only in Phase 1).
pub fn set_startup_enabled(enabled: bool) -> AppResult<()> {
    #[cfg(windows)]
    {
        use psm_core::error::AppError;
        use std::os::windows::process::CommandExt;
        use std::process::Command;

        if enabled {
            let exe_path = std::env::current_exe()
                .map_err(|e| AppError::Platform(format!("Failed to get exe path: {}", e)))?;
            let mut cmd = Command::new("reg");
            cmd.args([
                "add",
                RUN_KEY_PATH,
                "/v",
                RUN_VALUE_NAME,
                "/t",
                "REG_SZ",
                "/d",
                &format!("\"{}\"", exe_path.to_string_lossy()),
                "/f",
            ]);
            cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW

            let output = cmd
                .output()
                .map_err(|e| AppError::Platform(format!("Registry write failed: {}", e)))?;
            if !output.status.success() {
                return Err(AppError::Platform(format!(
                    "Failed to add startup entry: {}",
                    String::from_utf8_lossy(&output.stderr)
                )));
            }
        } else {
            let mut cmd = Command::new("reg");
            cmd.args(["delete", RUN_KEY_PATH, "/v", RUN_VALUE_NAME, "/f"]);
            cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW

            let output = cmd
                .output()
                .map_err(|e| AppError::Platform(format!("Registry delete failed: {}", e)))?;
            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                if !stderr.contains("unable to find")
                    && !stderr.contains("ERROR: The system was unable")
                {
                    return Err(AppError::Platform(format!(
                        "Failed to remove startup entry: {}",
                        stderr
                    )));
                }
            }
        }
        Ok(())
    }

    #[cfg(not(windows))]
    {
        let _ = enabled;
        Err(psm_core::error::AppError::Platform(
            "Startup registration is currently supported on Windows only".to_string(),
        ))
    }
}
