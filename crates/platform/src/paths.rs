//! Tauri-compatible application data path resolution.
//!
//! Legacy Tauri v2 stored `palworld_manager.db` directly under
//! `BaseDirs::data_dir().join("com.palworld.servermanager")`.
//! We deliberately use `BaseDirs::data_dir()` rather than `ProjectDirs`,
//! because `ProjectDirs` adds extra vendor/data segments on Windows.

use std::path::{Path, PathBuf};

use directories::BaseDirs;
use psm_core::error::{AppError, AppResult};

pub const APP_IDENTIFIER: &str = "com.palworld.servermanager";
pub const DATABASE_FILENAME: &str = "palworld_manager.db";
pub const LEGACY_LOG_DIR_NAME: &str = "palworld-server-manager";

/// Resolved filesystem layout for application state, logs, SteamCMD, and backups.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppPaths {
    data_dir: PathBuf,
    legacy_log_dir: Option<PathBuf>,
}

impl AppPaths {
    /// Resolves the canonical Tauri-compatible application data directory for the current OS.
    pub fn resolve() -> AppResult<Self> {
        let base_dirs = BaseDirs::new().ok_or_else(|| {
            AppError::Platform("Could not resolve OS user data directory".to_string())
        })?;
        let data_root = base_dirs.data_dir();
        Ok(Self {
            data_dir: data_root.join(APP_IDENTIFIER),
            legacy_log_dir: Some(data_root.join(LEGACY_LOG_DIR_NAME)),
        })
    }

    /// Creates an `AppPaths` rooted at an explicit directory (for tests and synthetic fixtures).
    pub fn from_root(root: impl Into<PathBuf>) -> Self {
        Self {
            data_dir: root.into(),
            legacy_log_dir: None,
        }
    }

    /// Root application data directory (`com.palworld.servermanager`).
    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    /// Full path to `palworld_manager.db`.
    pub fn db_path(&self) -> PathBuf {
        self.data_dir.join(DATABASE_FILENAME)
    }

    /// Directory containing SteamCMD binaries.
    pub fn steamcmd_dir(&self) -> PathBuf {
        self.data_dir.join("steamcmd")
    }

    /// Default root directory for server backups.
    pub fn backups_dir(&self) -> PathBuf {
        self.data_dir.join("backups")
    }

    /// Native diagnostic logs directory (`<app_data_dir>/logs`).
    pub fn logs_dir(&self) -> PathBuf {
        self.data_dir.join("logs")
    }

    /// Historical v1.11.0 `startup.log` / `app.lock` directory (`palworld-server-manager`).
    pub fn legacy_log_dir(&self) -> Option<&Path> {
        self.legacy_log_dir.as_deref()
    }

    /// Ensures the application data and logs directories exist.
    pub fn ensure_dirs(&self) -> AppResult<()> {
        std::fs::create_dir_all(&self.data_dir).map_err(|e| {
            AppError::Filesystem(format!(
                "Failed to create application data directory '{}': {}",
                self.data_dir.display(),
                e
            ))
        })?;
        std::fs::create_dir_all(self.logs_dir()).map_err(|e| {
            AppError::Filesystem(format!(
                "Failed to create logs directory '{}': {}",
                self.logs_dir().display(),
                e
            ))
        })?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_tauri_compatible_identifier() {
        let paths = AppPaths::resolve().expect("OS data dir should resolve");
        assert_eq!(
            paths.data_dir().file_name().and_then(|s| s.to_str()),
            Some(APP_IDENTIFIER)
        );
        assert_eq!(
            paths.db_path().file_name().and_then(|s| s.to_str()),
            Some(DATABASE_FILENAME)
        );
    }

    #[test]
    fn supports_unicode_and_spaces_in_root() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let root = tmp.path().join("My Palworld 日本語 Data");
        let paths = AppPaths::from_root(&root);
        paths.ensure_dirs().expect("ensure dirs");
        assert!(paths.data_dir().exists());
        assert!(paths.logs_dir().exists());
        assert_eq!(paths.db_path(), root.join(DATABASE_FILENAME));
    }
}
