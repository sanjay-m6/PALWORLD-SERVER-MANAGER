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
        let conn = connection::open_and_configure(&db_path)?;
        migrations::run_migrations(&conn)?;
        Ok(Self {
            path: db_path,
            conn: Mutex::new(conn),
        })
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
