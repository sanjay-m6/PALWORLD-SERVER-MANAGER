use rusqlite::{Connection, Result, params};
use std::path::PathBuf;
use std::sync::Mutex;

pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    pub fn new(db_path: PathBuf) -> Result<Self> {
        let conn = Connection::open(db_path)?;

        // Enable Write-Ahead Logging (WAL) for concurrency
        let _mode: String = conn.query_row("PRAGMA journal_mode = WAL", [], |row| row.get(0))?;

        // Set synchronous mode to NORMAL (faster in WAL mode)
        conn.pragma_update(None, "synchronous", "NORMAL")?;

        // Set busy timeout to 5 seconds
        conn.pragma_update(None, "busy_timeout", 5000)?;

        // Enable foreign keys
        conn.execute("PRAGMA foreign_keys = ON", [])?;

        // Initialize schema
        let schema = include_str!("schema.sql");
        conn.execute_batch(schema)?;

        // Run migration for branch column if it doesn't exist
        let _ = conn.execute("ALTER TABLE servers ADD COLUMN branch TEXT DEFAULT 'public'", []);
        let _ = conn.execute("ALTER TABLE servers ADD COLUMN host TEXT DEFAULT '127.0.0.1'", []);
        let _ = conn.execute("ALTER TABLE servers ADD COLUMN is_remote INTEGER DEFAULT 0", []);
        let _ = conn.execute("ALTER TABLE servers ADD COLUMN auto_restart INTEGER DEFAULT 1", []);
        let _ = conn.execute("ALTER TABLE servers ADD COLUMN run_as_admin INTEGER DEFAULT 1", []);
        let _ = conn.execute("ALTER TABLE servers ADD COLUMN optimize_ram INTEGER DEFAULT 1", []);
        let _ = conn.execute("ALTER TABLE servers ADD COLUMN query_port INTEGER DEFAULT 27015", []);

        // Migration for installation_history table
        let _ = conn.execute(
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
        );

        // Migration for installation_recovery table
        let _ = conn.execute(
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
        );

        Ok(Database {
            conn: Mutex::new(conn),
        })
    }

    pub fn get_connection(&self) -> Result<std::sync::MutexGuard<'_, Connection>, String> {
        self.conn.lock().map_err(|e| format!("Database lock error: {}", e))
    }

    // ─── Settings CRUD ──────────────────────────────────────────────────────

    pub fn get_setting(&self, key: &str) -> Result<Option<String>, String> {
        let conn = self.get_connection()?;
        match conn.query_row(
            "SELECT value FROM settings WHERE key = ?1",
            [key],
            |row| row.get::<_, String>(0),
        ) {
            Ok(value) => Ok(Some(value)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.to_string()),
        }
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), String> {
        let conn = self.get_connection()?;
        conn.execute(
            "INSERT OR REPLACE INTO settings (key, value, updated_at) VALUES (?1, ?2, datetime('now'))",
            params![key, value],
        ).map_err(|e| e.to_string())?;
        Ok(())
    }

    // ─── Server CRUD ────────────────────────────────────────────────────────

    pub fn get_all_servers(&self) -> Result<Vec<crate::models::Server>, String> {
        let conn = self.get_connection()?;
        let mut stmt = conn.prepare(
            "SELECT id, name, description, install_path, save_path, status, game_port, rcon_port, rcon_enabled,
                    rest_api_port, rest_api_enabled, max_players, admin_password, server_password, is_public,
                    preset, startup_args, crossplay_platforms, auto_start, auto_restart_schedule,
                    created_at, last_started, config_json, branch, host, is_remote, auto_restart, run_as_admin, optimize_ram, query_port
             FROM servers ORDER BY id"
        ).map_err(|e| e.to_string())?;

        let servers = stmt.query_map([], |row| {
            Ok(crate::models::Server {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get::<_, String>(2).unwrap_or_default(),
                install_path: PathBuf::from(row.get::<_, String>(3).unwrap_or_default()),
                save_path: row.get::<_, String>(4).unwrap_or_default(),
                status: match row.get::<_, String>(5).unwrap_or_default().as_str() {
                    "starting" => crate::models::ServerStatus::Starting,
                    "running" => crate::models::ServerStatus::Running,
                    "online" => crate::models::ServerStatus::Online,
                    "stopping" => crate::models::ServerStatus::Stopping,
                    "crashed" => crate::models::ServerStatus::Crashed,
                    "updating" => crate::models::ServerStatus::Updating,
                    "restarting" => crate::models::ServerStatus::Restarting,
                    _ => crate::models::ServerStatus::Stopped,
                },
                ports: crate::models::ServerPorts {
                    game_port: row.get::<_, u16>(6).unwrap_or(8211),
                    query_port: row.get::<_, u16>(29).unwrap_or(27015),
                    rcon_port: row.get::<_, u16>(7).unwrap_or(25575),
                    rest_api_port: row.get::<_, u16>(9).unwrap_or(8212),
                },
                rcon_config: crate::models::RconConfig {
                    enabled: row.get::<_, bool>(8).unwrap_or(true),
                    password: row.get::<_, String>(12).unwrap_or_default(),
                },
                rest_api_config: crate::models::RestApiConfig {
                    enabled: row.get::<_, bool>(10).unwrap_or(true),
                    port: row.get::<_, u16>(9).unwrap_or(8212),
                },
                max_players: row.get::<_, u32>(11).unwrap_or(32),
                admin_password: row.get::<_, String>(12).unwrap_or_default(),
                server_password: row.get::<_, Option<String>>(13).ok().flatten(),
                is_public: row.get::<_, bool>(14).unwrap_or(false),
                preset: row.get::<_, String>(15).unwrap_or_else(|_| "Balanced".to_string()),
                startup_args: row.get::<_, Option<String>>(16).ok().flatten(),
                crossplay_platforms: row.get::<_, String>(17).unwrap_or_else(|_| "[]".to_string()),
                auto_start: row.get::<_, bool>(18).unwrap_or(false),
                auto_restart_schedule: row.get::<_, Option<String>>(19).ok().flatten(),
                created_at: row.get::<_, String>(20).unwrap_or_default(),
                last_started: row.get::<_, Option<String>>(21).ok().flatten(),
                config_json: row.get::<_, String>(22).unwrap_or_else(|_| "{}".to_string()),
                branch: row.get::<_, String>(23).unwrap_or_else(|_| "public".to_string()),
                host: row.get::<_, String>(24).unwrap_or_else(|_| "127.0.0.1".to_string()),
                is_remote: row.get::<_, bool>(25).unwrap_or(false),
                auto_restart: row.get::<_, i32>(26).unwrap_or(1) != 0,
                run_as_admin: row.get::<_, i32>(27).unwrap_or(0) != 0,
                optimize_ram: row.get::<_, i32>(28).unwrap_or(1) != 0,
            })
        }).map_err(|e| e.to_string())?;

        Ok(servers.filter_map(|r| r.ok()).collect())
    }

    pub fn create_server(&self, req: &crate::models::CreateServerRequest, config_json: &str) -> Result<i64, String> {
        let conn = self.get_connection()?;
        conn.execute(
            "INSERT INTO servers (name, description, install_path, preset, game_port, rcon_port,
                                  rest_api_port, max_players, admin_password, server_password,
                                  is_public, auto_start, config_json, host, is_remote, auto_restart, run_as_admin, query_port)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18)",
            params![
                req.name,
                req.description.as_deref().unwrap_or(""),
                req.install_path,
                req.preset,
                req.game_port,
                req.rcon_port,
                req.rest_api_port,
                req.max_players,
                req.admin_password,
                req.server_password.as_deref().unwrap_or(""),
                req.is_public,
                req.auto_start,
                config_json,
                req.host.as_deref().unwrap_or("127.0.0.1"),
                req.is_remote.unwrap_or(false) as i32,
                req.auto_restart.unwrap_or(true) as i32,
                req.run_as_admin.unwrap_or(true) as i32,
                req.query_port,
            ],
        ).map_err(|e| e.to_string())?;

        Ok(conn.last_insert_rowid())
    }

    pub fn update_server_status(&self, server_id: i64, status: &str) -> Result<(), String> {
        let conn = self.get_connection()?;
        conn.execute(
            "UPDATE servers SET status = ?1 WHERE id = ?2",
            params![status, server_id],
        ).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn update_server_last_started(&self, server_id: i64) -> Result<(), String> {
        let conn = self.get_connection()?;
        conn.execute(
            "UPDATE servers SET last_started = datetime('now') WHERE id = ?1",
            params![server_id],
        ).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn delete_server(&self, server_id: i64) -> Result<(), String> {
        let conn = self.get_connection()?;
        conn.execute("DELETE FROM servers WHERE id = ?1", params![server_id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn update_server_config(&self, server_id: i64, config_json: &str) -> Result<(), String> {
        let conn = self.get_connection()?;
        conn.execute(
            "UPDATE servers SET config_json = ?1 WHERE id = ?2",
            params![config_json, server_id],
        ).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn update_server_ports_and_settings(
        &self,
        server_id: i64,
        game_port: u16,
        query_port: u16,
        rcon_port: u16,
        rest_api_port: u16,
        max_players: u32,
        admin_password: &str,
        server_password: &str,
    ) -> Result<(), String> {
        let conn = self.get_connection()?;
        conn.execute(
            "UPDATE servers SET 
                game_port = ?1,
                query_port = ?2,
                rcon_port = ?3,
                rest_api_port = ?4,
                max_players = ?5,
                admin_password = ?6,
                server_password = ?7
             WHERE id = ?8",
            params![
                game_port,
                query_port,
                rcon_port,
                rest_api_port,
                max_players,
                admin_password,
                server_password,
                server_id
            ],
        ).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn update_server_preset(&self, server_id: i64, preset: &str) -> Result<(), String> {
        let conn = self.get_connection()?;
        conn.execute(
            "UPDATE servers SET preset = ?1 WHERE id = ?2",
            params![preset, server_id],
        ).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn get_server_install_path(&self, server_id: i64) -> Result<String, String> {
        let conn = self.get_connection()?;
        conn.query_row(
            "SELECT install_path FROM servers WHERE id = ?1",
            [server_id],
            |row| row.get::<_, String>(0),
        ).map_err(|e| format!("Server not found: {}", e))
    }

    /// Snapshots every DB-only field needed to fully recreate this server entry
    /// (ports, credentials, orchestration settings) as JSON. The game's own settings
    /// are already captured via PalWorldSettings.ini when a backup includes the
    /// Config folder, but this app's own orchestration settings (auto-start,
    /// auto-restart, run-as-admin, preset, etc.) only exist in this database
    /// otherwise -- embedding this snapshot in every backup means a backup is still
    /// self-sufficient for repairing a server even if the database row itself is
    /// ever lost, not just if the install directory is damaged.
    pub fn get_server_metadata_json(&self, server_id: i64) -> Result<String, String> {
        let conn = self.get_connection()?;
        let mut stmt = conn.prepare("SELECT name, description, game_port, rcon_port, rcon_enabled, rest_api_port, rest_api_enabled, max_players, admin_password, server_password, is_public, preset, startup_args, crossplay_platforms, auto_start, auto_restart_schedule, config_json, branch, auto_restart, run_as_admin, optimize_ram FROM servers WHERE id = ?1")
            .map_err(|e| e.to_string())?;

        let data = stmt.query_row([server_id], |row| {
            Ok(serde_json::json!({
                "name": row.get::<_, String>(0)?,
                "description": row.get::<_, String>(1)?,
                "game_port": row.get::<_, i64>(2)?,
                "rcon_port": row.get::<_, i64>(3)?,
                "rcon_enabled": row.get::<_, i64>(4)?,
                "rest_api_port": row.get::<_, i64>(5)?,
                "rest_api_enabled": row.get::<_, i64>(6)?,
                "max_players": row.get::<_, i64>(7)?,
                "admin_password": row.get::<_, String>(8)?,
                "server_password": row.get::<_, String>(9)?,
                "is_public": row.get::<_, i64>(10)?,
                "preset": row.get::<_, String>(11)?,
                "startup_args": row.get::<_, String>(12)?,
                "crossplay_platforms": row.get::<_, String>(13)?,
                "auto_start": row.get::<_, i64>(14)?,
                "auto_restart_schedule": row.get::<_, String>(15)?,
                "config_json": row.get::<_, String>(16)?,
                "branch": row.get::<_, String>(17)?,
                "auto_restart": row.get::<_, i64>(18)?,
                "run_as_admin": row.get::<_, i64>(19)?,
                "optimize_ram": row.get::<_, i64>(20)?,
            }))
        }).map_err(|e| format!("Server not found: {}", e))?;

        serde_json::to_string_pretty(&data).map_err(|e| e.to_string())
    }

    // ─── Backup CRUD ────────────────────────────────────────────────────────

    pub fn create_backup(&self, server_id: i64, backup_type: &str, file_path: &str, size: i64, label: Option<&str>) -> Result<i64, String> {
        let conn = self.get_connection()?;
        conn.execute(
            "INSERT INTO backups (server_id, backup_type, file_path, size, label, status)
             VALUES (?1, ?2, ?3, ?4, ?5, 'completed')",
            params![server_id, backup_type, file_path, size, label],
        ).map_err(|e| e.to_string())?;
        Ok(conn.last_insert_rowid())
    }

    pub fn get_backups(&self, server_id: i64) -> Result<Vec<crate::models::Backup>, String> {
        let conn = self.get_connection()?;
        let mut stmt = conn.prepare(
            "SELECT id, server_id, backup_type, file_path, size, includes_configs, includes_saves,
                    verified, created_at, label, notes, is_protected, status, hash
             FROM backups WHERE server_id = ?1 ORDER BY created_at DESC"
        ).map_err(|e| e.to_string())?;

        let backups = stmt.query_map([server_id], |row| {
            Ok(crate::models::Backup {
                id: row.get(0)?,
                server_id: row.get(1)?,
                backup_type: row.get::<_, String>(2).unwrap_or_default(),
                file_path: PathBuf::from(row.get::<_, String>(3).unwrap_or_default()),
                size: row.get::<_, i64>(4).unwrap_or(0),
                includes_configs: row.get::<_, bool>(5).unwrap_or(true),
                includes_saves: row.get::<_, bool>(6).unwrap_or(true),
                verified: row.get::<_, bool>(7).unwrap_or(false),
                created_at: row.get::<_, String>(8).unwrap_or_default(),
                label: row.get::<_, Option<String>>(9).ok().flatten(),
                notes: row.get::<_, Option<String>>(10).ok().flatten(),
                is_protected: row.get::<_, bool>(11).unwrap_or(false),
                status: row.get::<_, String>(12).unwrap_or_else(|_| "completed".to_string()),
                hash: row.get::<_, Option<String>>(13).ok().flatten(),
            })
        }).map_err(|e| e.to_string())?;

        Ok(backups.filter_map(|r| r.ok()).collect())
    }

    /// Deletes a backup, refusing if it's marked protected. `is_protected` exists in
    /// the schema specifically so a user can mark a backup as "do not delete" -- e.g.
    /// the one pre-update backup they actually trust, or their only backup of a
    /// world they can't afford to lose -- and have that actually enforced here rather
    /// than being just a label. Callers that need to force-delete a protected backup
    /// must unprotect it first via `set_backup_protected`, a deliberate extra step.
    pub fn delete_backup(&self, backup_id: i64) -> Result<String, String> {
        let conn = self.get_connection()?;
        let (file_path, is_protected): (String, bool) = conn.query_row(
            "SELECT file_path, is_protected FROM backups WHERE id = ?1",
            [backup_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        ).map_err(|e| format!("Backup not found: {}", e))?;

        if is_protected {
            return Err("This backup is protected and cannot be deleted. Remove protection first if you're sure you want to delete it.".to_string());
        }

        conn.execute("DELETE FROM backups WHERE id = ?1", params![backup_id])
            .map_err(|e| e.to_string())?;

        Ok(file_path)
    }

    pub fn set_backup_protected(&self, backup_id: i64, protected: bool) -> Result<(), String> {
        let conn = self.get_connection()?;
        let updated = conn.execute(
            "UPDATE backups SET is_protected = ?1 WHERE id = ?2",
            params![protected, backup_id],
        ).map_err(|e| e.to_string())?;
        if updated == 0 {
            return Err("Backup not found".to_string());
        }
        Ok(())
    }

    // ─── Scheduler Tasks ────────────────────────────────────────────────────

    pub fn get_tasks(&self, server_id: i64) -> Result<Vec<crate::models::SchedulerTask>, String> {
        let conn = self.get_connection()?;
        let mut stmt = conn.prepare(
            "SELECT id, server_id, task_name, task_type, cron_expression, enabled, last_run, next_run, created_at
             FROM scheduler_tasks WHERE server_id = ?1 ORDER BY id"
        ).map_err(|e| e.to_string())?;

        let tasks = stmt.query_map([server_id], |row| {
            Ok(crate::models::SchedulerTask {
                id: row.get(0)?,
                server_id: row.get(1)?,
                task_name: row.get::<_, String>(2).unwrap_or_default(),
                task_type: row.get::<_, String>(3).unwrap_or_default(),
                cron_expression: row.get::<_, String>(4).unwrap_or_default(),
                enabled: row.get::<_, bool>(5).unwrap_or(true),
                last_run: row.get::<_, Option<String>>(6).ok().flatten(),
                next_run: row.get::<_, Option<String>>(7).ok().flatten(),
                created_at: row.get::<_, String>(8).unwrap_or_default(),
            })
        }).map_err(|e| e.to_string())?;

        Ok(tasks.filter_map(|r| r.ok()).collect())
    }

    pub fn get_all_enabled_tasks(&self) -> Result<Vec<crate::models::SchedulerTask>, String> {
        let conn = self.get_connection()?;
        let mut stmt = conn.prepare(
            "SELECT id, server_id, task_name, task_type, cron_expression, enabled, last_run, next_run, created_at
             FROM scheduler_tasks WHERE enabled = 1"
        ).map_err(|e| e.to_string())?;

        let tasks = stmt.query_map([], |row| {
            Ok(crate::models::SchedulerTask {
                id: row.get(0)?,
                server_id: row.get(1)?,
                task_name: row.get::<_, String>(2).unwrap_or_default(),
                task_type: row.get::<_, String>(3).unwrap_or_default(),
                cron_expression: row.get::<_, String>(4).unwrap_or_default(),
                enabled: row.get::<_, bool>(5).unwrap_or(true),
                last_run: row.get::<_, Option<String>>(6).ok().flatten(),
                next_run: row.get::<_, Option<String>>(7).ok().flatten(),
                created_at: row.get::<_, String>(8).unwrap_or_default(),
            })
        }).map_err(|e| e.to_string())?;

        Ok(tasks.filter_map(|r| r.ok()).collect())
    }


    pub fn create_task(&self, server_id: i64, task_name: &str, task_type: &str, cron_expression: &str) -> Result<i64, String> {
        let conn = self.get_connection()?;
        conn.execute(
            "INSERT INTO scheduler_tasks (server_id, task_name, task_type, cron_expression)
             VALUES (?1, ?2, ?3, ?4)",
            params![server_id, task_name, task_type, cron_expression],
        ).map_err(|e| e.to_string())?;
        Ok(conn.last_insert_rowid())
    }

    pub fn update_task(&self, task_id: i64, task_name: &str, task_type: &str, cron_expression: &str) -> Result<(), String> {
        let conn = self.get_connection()?;
        conn.execute(
            "UPDATE scheduler_tasks SET task_name = ?1, task_type = ?2, cron_expression = ?3, next_run = NULL WHERE id = ?4",
            params![task_name, task_type, cron_expression, task_id],
        ).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn delete_task(&self, task_id: i64) -> Result<(), String> {
        let conn = self.get_connection()?;
        conn.execute("DELETE FROM scheduler_tasks WHERE id = ?1", params![task_id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn toggle_task(&self, task_id: i64, enabled: bool) -> Result<(), String> {
        let conn = self.get_connection()?;
        conn.execute(
            "UPDATE scheduler_tasks SET enabled = ?1 WHERE id = ?2",
            params![enabled, task_id],
        ).map_err(|e| e.to_string())?;
        Ok(())
    }

    // ─── Installation CRUD ──────────────────────────────────────────────────

    pub fn add_install_history(
        &self,
        server_id: i64,
        version: &str,
        branch: &str,
        status: &str,
        downloaded_size: u64,
        duration_seconds: u32,
        average_speed: f64,
        peak_speed: f64,
        validation_result: &str,
        notes: &str,
    ) -> Result<i64, String> {
        let conn = self.get_connection()?;
        conn.execute(
            "INSERT INTO installation_history (
                server_id, version, branch, status, downloaded_size, 
                duration_seconds, average_speed_bps, peak_speed_bps, 
                validation_result, notes, created_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, datetime('now'))",
            params![
                server_id,
                version,
                branch,
                status,
                downloaded_size as i64,
                duration_seconds,
                average_speed,
                peak_speed,
                validation_result,
                notes
            ],
        ).map_err(|e| e.to_string())?;
        Ok(conn.last_insert_rowid())
    }

    pub fn get_install_history(&self, server_id: i64) -> Result<Vec<crate::models::InstallationHistoryEntry>, String> {
        let conn = self.get_connection()?;
        let mut stmt = conn.prepare(
            "SELECT id, server_id, version, branch, status, downloaded_size, 
                    duration_seconds, average_speed_bps, peak_speed_bps, 
                    validation_result, notes, created_at
             FROM installation_history WHERE server_id = ?1 ORDER BY created_at DESC"
        ).map_err(|e| e.to_string())?;

        let history = stmt.query_map([server_id], |row| {
            Ok(crate::models::InstallationHistoryEntry {
                id: row.get(0)?,
                server_id: row.get(1)?,
                version: row.get::<_, String>(2).unwrap_or_default(),
                branch: row.get::<_, String>(3).unwrap_or_else(|_| "public".to_string()),
                status: row.get::<_, String>(4).unwrap_or_else(|_| "completed".to_string()),
                downloaded_size: row.get::<_, i64>(5).unwrap_or(0) as u64,
                duration_seconds: row.get::<_, u32>(6).unwrap_or(0),
                average_speed_bps: row.get::<_, f64>(7).unwrap_or(0.0),
                peak_speed_bps: row.get::<_, f64>(8).unwrap_or(0.0),
                validation_result: row.get::<_, String>(9).unwrap_or_else(|_| "passed".to_string()),
                notes: row.get::<_, String>(10).unwrap_or_default(),
                created_at: row.get::<_, String>(11).unwrap_or_default(),
            })
        }).map_err(|e| e.to_string())?;

        Ok(history.filter_map(|r| r.ok()).collect())
    }

    pub fn save_install_recovery(
        &self,
        server_id: i64,
        is_installing: bool,
        stage: &str,
        progress: f32,
        status: &str,
        bytes_downloaded: u64,
        bytes_total: u64,
        logs: &str,
    ) -> Result<(), String> {
        let conn = self.get_connection()?;
        conn.execute(
            "INSERT OR REPLACE INTO installation_recovery (
                server_id, is_installing, stage, progress, status, 
                bytes_downloaded, bytes_total, logs, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, datetime('now'))",
            params![
                server_id,
                is_installing as i32,
                stage,
                progress,
                status,
                bytes_downloaded as i64,
                bytes_total as i64,
                logs
            ],
        ).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn get_install_recovery(&self, server_id: i64) -> Result<Option<crate::models::InstallationRecoveryState>, String> {
        let conn = self.get_connection()?;
        match conn.query_row(
            "SELECT server_id, is_installing, stage, progress, status, 
                    bytes_downloaded, bytes_total, logs, updated_at
             FROM installation_recovery WHERE server_id = ?1",
            [server_id],
            |row| {
                Ok(crate::models::InstallationRecoveryState {
                    server_id: row.get(0)?,
                    is_installing: row.get::<_, i32>(1)? != 0,
                    stage: row.get(2)?,
                    progress: row.get(3)?,
                    status: row.get(4)?,
                    bytes_downloaded: row.get::<_, i64>(5)? as u64,
                    bytes_total: row.get::<_, i64>(6)? as u64,
                    logs: row.get(7)?,
                    updated_at: row.get(8)?,
                })
            },
        ) {
            Ok(state) => Ok(Some(state)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.to_string()),
        }
    }

    pub fn clear_install_recovery(&self, server_id: i64) -> Result<(), String> {
        let conn = self.get_connection()?;
        conn.execute(
            "DELETE FROM installation_recovery WHERE server_id = ?1",
            params![server_id],
        ).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn insert_server_event(&self, server_id: i64, event_type: &str, message: &str, details: &str) -> Result<(), String> {
        let conn = self.get_connection()?;
        conn.execute(
            "INSERT INTO server_events (server_id, event_type, message, details, created_at)
             VALUES (?1, ?2, ?3, ?4, datetime('now'))",
            params![server_id, event_type, message, details],
        ).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn get_recent_server_events(&self, server_id: i64, limit: i64) -> Result<Vec<crate::models::ServerEvent>, String> {
        let conn = self.get_connection()?;
        let mut stmt = conn.prepare(
            "SELECT id, server_id, event_type, message, details, created_at
             FROM server_events
             WHERE server_id = ?1
             ORDER BY id DESC
             LIMIT ?2"
        ).map_err(|e| e.to_string())?;

        let rows = stmt.query_map([server_id, limit], |row| {
            Ok(crate::models::ServerEvent {
                id: row.get(0)?,
                server_id: row.get(1)?,
                event_type: row.get(2)?,
                message: row.get(3)?,
                details: row.get(4)?,
                created_at: row.get(5)?,
            })
        }).map_err(|e| e.to_string())?;

        let mut events = Vec::new();
        for r in rows {
            if let Ok(event) = r {
                events.push(event);
            }
        }
        Ok(events)
    }

    // ─── Discord Remote Admin Config CRUD ──────────────────────────────────────────

    pub fn get_server_discord_config(&self, server_id: i64) -> Result<crate::models::ServerDiscordConfig, String> {
        let conn = self.get_connection()?;
        let mut stmt = conn.prepare(
            "SELECT server_id, enabled, dashboard_channel_id, dashboard_message_id, 
                    console_channel_id, chat_channel_id, notifications_channel_id,
                    role_owner_id, role_admin_id, role_moderator_id, role_developer_id
             FROM server_discord_configs
             WHERE server_id = ?1"
        ).map_err(|e| e.to_string())?;

        match stmt.query_row([server_id], |row| {
            Ok(crate::models::ServerDiscordConfig {
                server_id: row.get(0)?,
                enabled: row.get::<_, i32>(1)? != 0,
                dashboard_channel_id: row.get(2)?,
                dashboard_message_id: row.get(3)?,
                console_channel_id: row.get(4)?,
                chat_channel_id: row.get(5)?,
                notifications_channel_id: row.get(6)?,
                role_owner_id: row.get(7)?,
                role_admin_id: row.get(8)?,
                role_moderator_id: row.get(9)?,
                role_developer_id: row.get(10)?,
            })
        }) {
            Ok(config) => Ok(config),
            Err(rusqlite::Error::QueryReturnedNoRows) => {
                // Return default empty config
                Ok(crate::models::ServerDiscordConfig {
                    server_id,
                    enabled: false,
                    dashboard_channel_id: String::new(),
                    dashboard_message_id: String::new(),
                    console_channel_id: String::new(),
                    chat_channel_id: String::new(),
                    notifications_channel_id: String::new(),
                    role_owner_id: String::new(),
                    role_admin_id: String::new(),
                    role_moderator_id: String::new(),
                    role_developer_id: String::new(),
                })
            }
            Err(e) => Err(e.to_string()),
        }
    }

    pub fn save_server_discord_config(&self, config: &crate::models::ServerDiscordConfig) -> Result<(), String> {
        let conn = self.get_connection()?;
        conn.execute(
            "INSERT OR REPLACE INTO server_discord_configs (
                server_id, enabled, dashboard_channel_id, dashboard_message_id,
                console_channel_id, chat_channel_id, notifications_channel_id,
                role_owner_id, role_admin_id, role_moderator_id, role_developer_id
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                config.server_id,
                config.enabled as i32,
                config.dashboard_channel_id,
                config.dashboard_message_id,
                config.console_channel_id,
                config.chat_channel_id,
                config.notifications_channel_id,
                config.role_owner_id,
                config.role_admin_id,
                config.role_moderator_id,
                config.role_developer_id,
            ],
        ).map_err(|e| e.to_string())?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::CreateServerRequest;

    fn test_db() -> (Database, tempfile::TempDir) {
        let tmp = tempfile::tempdir().unwrap();
        let db_path = tmp.path().join("test.db");
        let db = Database::new(db_path).unwrap();
        (db, tmp)
    }

    fn sample_request(name: &str) -> CreateServerRequest {
        CreateServerRequest {
            name: name.to_string(),
            description: Some("A test server".to_string()),
            install_path: "/tmp/does-not-matter".to_string(),
            preset: "Balanced".to_string(),
            game_port: 8211,
            query_port: 27015,
            rcon_port: 25575,
            rest_api_port: 8212,
            max_players: 32,
            admin_password: "changeme".to_string(),
            server_password: None,
            is_public: false,
            auto_start: false,
            host: None,
            is_remote: Some(false),
            is_import: Some(false),
            auto_restart: Some(true),
            run_as_admin: Some(true),
        }
    }

    #[test]
    fn test_new_creates_working_database_with_schema() {
        let (db, _tmp) = test_db();
        // Schema init succeeded and the servers table is queryable and empty.
        let servers = db.get_all_servers().unwrap();
        assert!(servers.is_empty());
    }

    #[test]
    fn test_create_and_get_all_servers_roundtrip() {
        let (db, _tmp) = test_db();
        let req = sample_request("My Test Server");
        let id = db.create_server(&req, "{}").unwrap();
        assert!(id > 0);

        let servers = db.get_all_servers().unwrap();
        assert_eq!(servers.len(), 1);
        assert_eq!(servers[0].id, id);
        assert_eq!(servers[0].name, "My Test Server");
        assert_eq!(servers[0].ports.game_port, 8211);
        assert_eq!(servers[0].ports.rcon_port, 25575);
        assert_eq!(servers[0].admin_password, "changeme");
        // New servers must start stopped, not silently "running" or some other state.
        assert_eq!(servers[0].status, crate::models::ServerStatus::Stopped);
    }

    #[test]
    fn test_create_server_assigns_distinct_ids() {
        let (db, _tmp) = test_db();
        let id1 = db.create_server(&sample_request("Server A"), "{}").unwrap();
        let id2 = db.create_server(&sample_request("Server B"), "{}").unwrap();
        assert_ne!(id1, id2);
    }

    #[test]
    fn test_update_server_status() {
        let (db, _tmp) = test_db();
        let id = db.create_server(&sample_request("Status Test"), "{}").unwrap();

        db.update_server_status(id, "running").unwrap();
        let servers = db.get_all_servers().unwrap();
        assert_eq!(servers[0].status, crate::models::ServerStatus::Running);

        db.update_server_status(id, "crashed").unwrap();
        let servers = db.get_all_servers().unwrap();
        assert_eq!(servers[0].status, crate::models::ServerStatus::Crashed);
    }

    #[test]
    fn test_delete_server_removes_it() {
        let (db, _tmp) = test_db();
        let id = db.create_server(&sample_request("To Delete"), "{}").unwrap();
        assert_eq!(db.get_all_servers().unwrap().len(), 1);

        db.delete_server(id).unwrap();
        assert!(db.get_all_servers().unwrap().is_empty());
    }

    #[test]
    fn test_update_server_config_persists_json() {
        let (db, _tmp) = test_db();
        let id = db.create_server(&sample_request("Config Test"), "{}").unwrap();

        db.update_server_config(id, r#"{"expRate": 3.5}"#).unwrap();
        let servers = db.get_all_servers().unwrap();
        assert_eq!(servers[0].config_json, r#"{"expRate": 3.5}"#);
    }

    #[test]
    fn test_get_setting_returns_none_for_missing_key() {
        let (db, _tmp) = test_db();
        assert_eq!(db.get_setting("does_not_exist_setting").unwrap(), None);
    }

    #[test]
    fn test_set_then_get_setting_roundtrip() {
        let (db, _tmp) = test_db();
        db.set_setting("steamcmd_path", "/opt/steamcmd/steamcmd.sh").unwrap();
        assert_eq!(
            db.get_setting("steamcmd_path").unwrap(),
            Some("/opt/steamcmd/steamcmd.sh".to_string())
        );
    }

    #[test]
    fn test_set_setting_overwrites_existing_value() {
        let (db, _tmp) = test_db();
        db.set_setting("discord_bot_enabled", "false").unwrap();
        db.set_setting("discord_bot_enabled", "true").unwrap();
        assert_eq!(db.get_setting("discord_bot_enabled").unwrap(), Some("true".to_string()));
    }

    #[test]
    fn test_default_settings_seeded_by_schema() {
        // schema.sql seeds an empty steamcmd_path default -- confirms the schema's
        // INSERT OR IGNORE seed rows actually ran during Database::new.
        let (db, _tmp) = test_db();
        assert_eq!(db.get_setting("steamcmd_path").unwrap(), Some(String::new()));
    }

    #[test]
    fn test_delete_backup_refuses_when_protected() {
        let (db, _tmp) = test_db();
        let server_id = db.create_server(&sample_request("Protected Backup Server"), "{}").unwrap();
        let backup_id = db.create_backup(server_id, "manual", "/tmp/fake_backup.zip", 1024, Some("Important")).unwrap();

        db.set_backup_protected(backup_id, true).unwrap();

        let result = db.delete_backup(backup_id);
        assert!(result.is_err(), "a protected backup must not be deletable");

        // Must genuinely still be there, not deleted despite the error.
        let backups = db.get_backups(server_id).unwrap();
        assert!(backups.iter().any(|b| b.id == backup_id));
    }

    #[test]
    fn test_delete_backup_succeeds_after_unprotecting() {
        let (db, _tmp) = test_db();
        let server_id = db.create_server(&sample_request("Unprotect Server"), "{}").unwrap();
        let backup_id = db.create_backup(server_id, "manual", "/tmp/fake_backup.zip", 1024, Some("Temp")).unwrap();

        db.set_backup_protected(backup_id, true).unwrap();
        db.set_backup_protected(backup_id, false).unwrap();

        let result = db.delete_backup(backup_id);
        assert!(result.is_ok(), "deletion must succeed once protection is removed");

        let backups = db.get_backups(server_id).unwrap();
        assert!(!backups.iter().any(|b| b.id == backup_id));
    }

    #[test]
    fn test_delete_backup_unprotected_by_default() {
        // New backups must not accidentally start protected -- that would silently
        // block the normal delete flow for every backup ever created.
        let (db, _tmp) = test_db();
        let server_id = db.create_server(&sample_request("Default Protection Server"), "{}").unwrap();
        let backup_id = db.create_backup(server_id, "manual", "/tmp/fake_backup.zip", 1024, None).unwrap();

        assert!(db.delete_backup(backup_id).is_ok());
    }

    #[test]
    fn test_set_backup_protected_errors_on_unknown_backup() {
        let (db, _tmp) = test_db();
        assert!(db.set_backup_protected(999999, true).is_err());
    }
}
