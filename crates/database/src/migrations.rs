use psm_core::error::{AppError, AppResult};
use rusqlite::Connection;

const BASE_SCHEMA: &str = include_str!("schema.sql");

const SERVER_COLUMN_MIGRATIONS: &[(&str, &str)] = &[
    ("branch", "TEXT DEFAULT 'public'"),
    ("host", "TEXT DEFAULT '127.0.0.1'"),
    ("is_remote", "INTEGER DEFAULT 0"),
    ("auto_restart", "INTEGER DEFAULT 1"),
    ("run_as_admin", "INTEGER DEFAULT 1"),
    ("optimize_ram", "INTEGER DEFAULT 1"),
    ("query_port", "INTEGER DEFAULT 27015"),
];

/// Runs idempotent schema initialization and legacy v1.11.0 migrations.
/// Checks `PRAGMA table_info` before issuing `ALTER TABLE` so unexpected SQL errors surface.
pub(crate) fn run_migrations(conn: &Connection) -> AppResult<()> {
    conn.execute_batch(BASE_SCHEMA)
        .map_err(|e| AppError::Database(format!("Base schema migration failed: {}", e)))?;

    let existing_cols = table_columns(conn, "servers")?;
    for (col_name, col_def) in SERVER_COLUMN_MIGRATIONS {
        if !existing_cols.iter().any(|c| c == col_name) {
            let sql = format!("ALTER TABLE servers ADD COLUMN {} {}", col_name, col_def);
            conn.execute(&sql, []).map_err(|e| {
                AppError::Database(format!(
                    "Failed to add legacy column 'servers.{}': {}",
                    col_name, e
                ))
            })?;
        }
    }

    conn.execute(
        "CREATE TABLE IF NOT EXISTS installation_history (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            server_id INTEGER NOT NULL,
            version TEXT DEFAULT '',
            branch TEXT DEFAULT 'public',
            status TEXT DEFAULT 'completed',
            downloaded_size INTEGER DEFAULT 0,
            duration_seconds INTEGER DEFAULT 0,
            average_speed_bps REAL DEFAULT 0.0,
            peak_speed_bps REAL DEFAULT 0.0,
            validation_result TEXT DEFAULT 'passed',
            notes TEXT DEFAULT '',
            created_at TEXT DEFAULT (datetime('now')),
            FOREIGN KEY (server_id) REFERENCES servers(id) ON DELETE CASCADE
        )",
        [],
    )
    .map_err(|e| AppError::Database(format!("installation_history migration failed: {}", e)))?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS installation_recovery (
            server_id INTEGER PRIMARY KEY,
            is_installing INTEGER DEFAULT 0,
            stage TEXT DEFAULT '',
            progress REAL DEFAULT 0.0,
            status TEXT DEFAULT '',
            bytes_downloaded INTEGER DEFAULT 0,
            bytes_total INTEGER DEFAULT 0,
            logs TEXT DEFAULT '',
            updated_at TEXT DEFAULT (datetime('now')),
            FOREIGN KEY (server_id) REFERENCES servers(id) ON DELETE CASCADE
        )",
        [],
    )
    .map_err(|e| AppError::Database(format!("installation_recovery migration failed: {}", e)))?;

    Ok(())
}

fn table_columns(conn: &Connection, table: &str) -> AppResult<Vec<String>> {
    let sql = format!("PRAGMA table_info({})", table);
    let mut stmt = conn
        .prepare(&sql)
        .map_err(|e| AppError::Database(format!("Failed to inspect table '{}': {}", table, e)))?;
    let cols = stmt
        .query_map([], |row| row.get::<_, String>(1))
        .map_err(|e| AppError::Database(format!("Failed to read columns of '{}': {}", table, e)))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| {
            AppError::Database(format!("Failed to decode columns of '{}': {}", table, e))
        })?;
    Ok(cols)
}
