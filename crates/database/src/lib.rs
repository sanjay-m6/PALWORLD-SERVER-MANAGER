//! SQLite persistence layer compatible with legacy v1.11.0 `palworld_manager.db`.
//!
//! Opening a corrupted or locked database NEVER deletes, renames, or replaces it.

mod backups;
mod connection;
mod discord;
mod events;
mod installations;
mod migrations;
mod scheduler;
mod servers;
mod settings;

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use psm_core::error::{AppError, AppResult};
use rusqlite::Connection;
pub use servers::RegistrationDbError;

/// Read-only diagnostic snapshot of the active SQLite connection.
#[derive(Debug, Clone)]
pub struct DatabaseInfo {
    pub path: PathBuf,
    pub journal_mode: String,
    pub foreign_keys_enabled: bool,
    pub schema_version: i64,
}

/// Thread-safe handle to the SQLite database.
pub struct Database {
    path: PathBuf,
    conn: Mutex<Connection>,
}

impl Database {
    /// Opens `db_path`, creating parent directories when missing, configures WAL mode,
    /// foreign keys, and busy timeout, and runs idempotent schema migrations.
    ///
    /// Returns an error without modifying or replacing the file if initialization fails.
    pub fn new(db_path: PathBuf) -> AppResult<Self> {
        let db = Self::open_only(db_path)?;
        db.run_migrations()?;
        Ok(db)
    }

    /// Opens and configures `db_path` (WAL, busy timeout, synchronous, foreign keys)
    /// without running schema migrations yet. Allows staged startup progress reporting.
    ///
    /// Never deletes, renames, or replaces an existing database file on failure.
    pub fn open_only(db_path: PathBuf) -> AppResult<Self> {
        let conn = connection::open_and_configure(&db_path)?;
        Ok(Self {
            path: db_path,
            conn: Mutex::new(conn),
        })
    }

    /// Opens a secondary connection to an already-migrated SQLite database under WAL mode
    /// without repeating migration passes.
    pub fn open_secondary(db_path: PathBuf) -> AppResult<Self> {
        Self::open_only(db_path)
    }

    /// Runs idempotent schema creation and legacy v1.11.0 column/table migrations.
    pub fn run_migrations(&self) -> AppResult<()> {
        let conn = self.get_connection().map_err(AppError::Database)?;
        migrations::run_migrations(&conn)
    }

    /// Returns true if the database contains existing user records or configured preferences
    /// indicating a prior installation (even if zero servers are currently registered).
    pub fn has_existing_user_data(&self) -> AppResult<bool> {
        let conn = self.get_connection().map_err(AppError::Database)?;
        for table in ["servers", "backups", "installed_mods", "scheduler_tasks"] {
            let sql = format!("SELECT EXISTS(SELECT 1 FROM {table} LIMIT 1)");
            let exists: i64 = conn
                .query_row(&sql, [], |r| r.get(0))
                .map_err(|e| AppError::Database(format!("Failed to inspect '{table}': {e}")))?;
            if exists != 0 {
                return Ok(true);
            }
        }
        let configured: i64 = conn
            .query_row(
                "SELECT EXISTS(
                    SELECT 1 FROM settings
                    WHERE (key = 'first_launch_completed' AND value = 'true')
                       OR (key IN ('steamcmd_path','default_install_dir','discord_bot_token','discord_webhook_url','nexus_api_key','curseforge_api_key')
                           AND TRIM(value) <> '')
                    LIMIT 1
                )",
                [],
                |r| r.get(0),
            )
            .map_err(|e| AppError::Database(format!("Failed to inspect settings metadata: {e}")))?;
        Ok(configured != 0)
    }

    /// Returns the filesystem path of the opened database.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Acquires the inner SQLite connection lock.
    pub fn get_connection(&self) -> Result<MutexGuard<'_, Connection>, String> {
        self.conn
            .lock()
            .map_err(|e| format!("Database lock error: {}", e))
    }

    /// Returns diagnostic information about the opened database.
    pub fn info(&self) -> AppResult<DatabaseInfo> {
        let conn = self.get_connection().map_err(AppError::Database)?;
        let journal_mode: String = conn
            .query_row("PRAGMA journal_mode", [], |r| r.get(0))
            .map_err(|e| AppError::Database(e.to_string()))?;
        let fk: i64 = conn
            .query_row("PRAGMA foreign_keys", [], |r| r.get(0))
            .map_err(|e| AppError::Database(e.to_string()))?;
        let schema_version: i64 = conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(DatabaseInfo {
            path: self.path.clone(),
            journal_mode,
            foreign_keys_enabled: fk != 0,
            schema_version,
        })
    }

    /// Performs a consistent WAL-safe snapshot using the SQLite Online Backup API.
    pub fn backup_to(&self, dest_path: &Path) -> AppResult<()> {
        if let Some(parent) = dest_path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| {
                AppError::Filesystem(format!(
                    "Failed to create snapshot parent directory '{}': {}",
                    parent.display(),
                    e
                ))
            })?;
        }
        let guard = self.get_connection().map_err(AppError::Database)?;
        let mut dest = Connection::open(dest_path).map_err(|e| {
            AppError::Database(format!(
                "Failed to open snapshot target '{}': {}",
                dest_path.display(),
                e
            ))
        })?;
        let backup = rusqlite::backup::Backup::new(&guard, &mut dest).map_err(|e| {
            AppError::Database(format!("Failed to initialize SQLite backup: {}", e))
        })?;
        backup
            .run_to_completion(5, std::time::Duration::from_millis(50), None)
            .map_err(|e| AppError::Database(format!("SQLite backup failed: {}", e)))?;
        Ok(())
    }
}
