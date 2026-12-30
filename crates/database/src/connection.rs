use std::path::Path;

use psm_core::error::{AppError, AppResult};
use rusqlite::Connection;

/// Opens the SQLite file and applies WAL, synchronous, busy timeout, and foreign key pragmas.
pub(crate) fn open_and_configure(db_path: &Path) -> AppResult<Connection> {
    if let Some(parent) = db_path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| {
                AppError::Filesystem(format!(
                    "Failed to create database directory '{}': {}",
                    parent.display(),
                    e
                ))
            })?;
        }
    }

    let conn = Connection::open(db_path).map_err(|e| {
        AppError::Database(format!(
            "Failed to open database '{}': {}",
            db_path.display(),
            e
        ))
    })?;

    // Busy timeout must be configured before journal_mode so concurrent startup contends cleanly.
    conn.pragma_update(None, "busy_timeout", 5000)
        .map_err(|e| {
            AppError::Database(format!(
                "Failed to set busy_timeout on '{}': {}",
                db_path.display(),
                e
            ))
        })?;

    let _mode: String = conn
        .query_row("PRAGMA journal_mode = WAL", [], |row| row.get(0))
        .map_err(|e| {
            AppError::Database(format!(
                "Failed to enable WAL mode on '{}': {}",
                db_path.display(),
                e
            ))
        })?;

    conn.pragma_update(None, "synchronous", "NORMAL")
        .map_err(|e| {
            AppError::Database(format!(
                "Failed to set synchronous=NORMAL on '{}': {}",
                db_path.display(),
                e
            ))
        })?;

    conn.execute("PRAGMA foreign_keys = ON", []).map_err(|e| {
        AppError::Database(format!(
            "Failed to enable foreign_keys on '{}': {}",
            db_path.display(),
            e
        ))
    })?;

    Ok(conn)
}
