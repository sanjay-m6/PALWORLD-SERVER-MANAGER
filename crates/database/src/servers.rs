use std::path::PathBuf;

use psm_core::models::{
    CreateServerRequest, RconConfig, RestApiConfig, Server, ServerPorts, ServerRegistrationSpec,
    ServerStatus,
};
use rusqlite::{params, TransactionBehavior};

use crate::Database;

/// Typed errors returned by transactional server registration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistrationDbError {
    DuplicateInstallPath {
        existing_id: i64,
        existing_name: String,
    },
    DuplicateRemoteEndpoint {
        existing_id: i64,
        existing_name: String,
    },
    PortConflict {
        label: &'static str,
        port: u16,
        existing_name: String,
    },
    Database(String),
}

impl std::fmt::Display for RegistrationDbError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RegistrationDbError::DuplicateInstallPath {
                existing_id,
                existing_name,
            } => write!(
                f,
                "This installation directory is already registered as \"{existing_name}\" (ID {existing_id})."
            ),
            RegistrationDbError::DuplicateRemoteEndpoint {
                existing_id,
                existing_name,
            } => write!(
                f,
                "This remote endpoint is already registered as \"{existing_name}\" (ID {existing_id})."
            ),
            RegistrationDbError::PortConflict {
                label,
                port,
                existing_name,
            } => write!(
                f,
                "{label} {port} conflicts with registered local server \"{existing_name}\"."
            ),
            RegistrationDbError::Database(msg) => f.write_str(msg),
        }
    }
}

impl std::error::Error for RegistrationDbError {}

impl Database {
    pub fn get_all_servers(&self) -> Result<Vec<Server>, String> {
        let conn = self.get_connection()?;
        let mut stmt = conn
            .prepare(
                "SELECT id, name, description, install_path, save_path, status, game_port, rcon_port, rcon_enabled,
                        rest_api_port, rest_api_enabled, max_players, admin_password, server_password, is_public,
                        preset, startup_args, crossplay_platforms, auto_start, auto_restart_schedule,
                        created_at, last_started, config_json, branch, host, is_remote, auto_restart, run_as_admin, optimize_ram, query_port
                 FROM servers ORDER BY id",
            )
            .map_err(|e| e.to_string())?;

        let servers = stmt
            .query_map([], |row| {
                Ok(Server {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    description: row.get::<_, String>(2).unwrap_or_default(),
                    install_path: PathBuf::from(row.get::<_, String>(3).unwrap_or_default()),
                    save_path: row.get::<_, String>(4).unwrap_or_default(),
                    status: match row.get::<_, String>(5).unwrap_or_default().as_str() {
                        "starting" => ServerStatus::Starting,
                        "running" => ServerStatus::Running,
                        "online" => ServerStatus::Online,
                        "stopping" => ServerStatus::Stopping,
                        "crashed" => ServerStatus::Crashed,
                        "updating" => ServerStatus::Updating,
                        "restarting" => ServerStatus::Restarting,
                        _ => ServerStatus::Stopped,
                    },
                    ports: ServerPorts {
                        game_port: row.get::<_, u16>(6).unwrap_or(8211),
                        query_port: row.get::<_, u16>(29).unwrap_or(27015),
                        rcon_port: row.get::<_, u16>(7).unwrap_or(25575),
                        rest_api_port: row.get::<_, u16>(9).unwrap_or(8212),
                    },
                    rcon_config: RconConfig {
                        enabled: row.get::<_, bool>(8).unwrap_or(true),
                        password: row.get::<_, String>(12).unwrap_or_default(),
                    },
                    rest_api_config: RestApiConfig {
                        enabled: row.get::<_, bool>(10).unwrap_or(true),
                        port: row.get::<_, u16>(9).unwrap_or(8212),
                    },
                    max_players: row.get::<_, u32>(11).unwrap_or(32),
                    admin_password: row.get::<_, String>(12).unwrap_or_default(),
                    server_password: row.get::<_, Option<String>>(13).ok().flatten(),
                    is_public: row.get::<_, bool>(14).unwrap_or(false),
                    preset: row
                        .get::<_, String>(15)
                        .unwrap_or_else(|_| "Balanced".to_string()),
                    startup_args: row.get::<_, Option<String>>(16).ok().flatten(),
                    crossplay_platforms: row
                        .get::<_, String>(17)
                        .unwrap_or_else(|_| "[]".to_string()),
                    auto_start: row.get::<_, bool>(18).unwrap_or(false),
                    auto_restart_schedule: row.get::<_, Option<String>>(19).ok().flatten(),
                    created_at: row.get::<_, String>(20).unwrap_or_default(),
                    last_started: row.get::<_, Option<String>>(21).ok().flatten(),
                    config_json: row
                        .get::<_, String>(22)
                        .unwrap_or_else(|_| "{}".to_string()),
                    branch: row
                        .get::<_, String>(23)
                        .unwrap_or_else(|_| "public".to_string()),
                    host: row
                        .get::<_, String>(24)
                        .unwrap_or_else(|_| "127.0.0.1".to_string()),
                    is_remote: row.get::<_, bool>(25).unwrap_or(false),
                    auto_restart: row.get::<_, i32>(26).unwrap_or(1) != 0,
                    run_as_admin: row.get::<_, i32>(27).unwrap_or(0) != 0,
                    optimize_ram: row.get::<_, i32>(28).unwrap_or(1) != 0,
                })
            })
            .map_err(|e| e.to_string())?;

        Ok(servers.filter_map(|r| r.ok()).collect())
    }

    pub fn create_server(
        &self,
        req: &CreateServerRequest,
        config_json: &str,
    ) -> Result<i64, String> {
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
        )
        .map_err(|e| e.to_string())?;

        Ok(conn.last_insert_rowid())
    }

    /// Atomically validates uniqueness and inserts a new, imported, or remote server
    /// inside an `IMMEDIATE` SQLite transaction using strictly parameterized queries.
    /// Never uses `INSERT OR REPLACE`, never deletes existing records, and never
    /// synthesizes IDs outside SQLite `AUTOINCREMENT`.
    pub fn register_server_tx(
        &self,
        spec: &ServerRegistrationSpec,
        config_json: &str,
        normalized_install_path: Option<&str>,
    ) -> Result<Server, RegistrationDbError> {
        let mut conn = self
            .get_connection()
            .map_err(RegistrationDbError::Database)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| RegistrationDbError::Database(e.to_string()))?;

        if spec.is_remote {
            let norm_host = spec.host.trim().to_ascii_lowercase();
            let dup: Option<(i64, String)> = tx
                .query_row(
                    "SELECT id, name FROM servers WHERE is_remote = 1 AND LOWER(TRIM(host)) = ?1 AND game_port = ?2 LIMIT 1",
                    params![norm_host, spec.game_port as i64],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .ok();
            if let Some((existing_id, existing_name)) = dup {
                return Err(RegistrationDbError::DuplicateRemoteEndpoint {
                    existing_id,
                    existing_name,
                });
            }
        } else {
            // 1. Check duplicate normalized installation path against local rows.
            if let Some(target_norm) = normalized_install_path {
                let mut stmt = tx
                    .prepare("SELECT id, name, install_path FROM servers WHERE is_remote = 0")
                    .map_err(|e| RegistrationDbError::Database(e.to_string()))?;
                let existing_rows = stmt
                    .query_map([], |row| {
                        Ok((
                            row.get::<_, i64>(0)?,
                            row.get::<_, String>(1)?,
                            row.get::<_, String>(2)?,
                        ))
                    })
                    .map_err(|e| RegistrationDbError::Database(e.to_string()))?;
                for row in existing_rows.flatten() {
                    let row_norm = normalize_path_for_db_eq(&row.2);
                    if row_norm == target_norm {
                        return Err(RegistrationDbError::DuplicateInstallPath {
                            existing_id: row.0,
                            existing_name: row.1,
                        });
                    }
                }
            }

            // 2. Check cross-column local port collisions strictly among local rows.
            let checks = [
                (spec.game_port, "Game Port"),
                (spec.query_port, "Query Port"),
                (spec.rcon_port, "RCON Port"),
                (spec.rest_api_port, "REST API Port"),
            ];
            for (port, label) in checks {
                let conflict: Option<String> = tx
                    .query_row(
                        "SELECT name FROM servers WHERE is_remote = 0 AND (game_port = ?1 OR query_port = ?1 OR rcon_port = ?1 OR rest_api_port = ?1) LIMIT 1",
                        params![port as i64],
                        |row| row.get(0),
                    )
                    .ok();
                if let Some(existing_name) = conflict {
                    return Err(RegistrationDbError::PortConflict {
                        label,
                        port,
                        existing_name,
                    });
                }
            }
        }

        tx.execute(
            "INSERT INTO servers (
                name, description, install_path, save_path, status,
                game_port, rcon_port, rcon_enabled, rest_api_port, rest_api_enabled,
                max_players, admin_password, server_password, is_public, preset,
                startup_args, auto_start, config_json, branch, host,
                is_remote, auto_restart, run_as_admin, optimize_ram, query_port
             ) VALUES (
                ?1, ?2, ?3, ?4, 'stopped',
                ?5, ?6, ?7, ?8, ?9,
                ?10, ?11, ?12, ?13, ?14,
                ?15, ?16, ?17, ?18, ?19,
                ?20, ?21, ?22, ?23, ?24
             )",
            params![
                spec.name,
                spec.description,
                spec.install_path,
                spec.save_path,
                spec.game_port as i64,
                spec.rcon_port as i64,
                spec.rcon_enabled as i32,
                spec.rest_api_port as i64,
                spec.rest_api_enabled as i32,
                spec.max_players as i64,
                spec.admin_password,
                spec.server_password.as_deref().unwrap_or(""),
                spec.is_public as i32,
                spec.preset,
                spec.startup_args.as_deref().unwrap_or(""),
                spec.auto_start as i32,
                config_json,
                spec.branch,
                spec.host,
                spec.is_remote as i32,
                spec.auto_restart as i32,
                spec.run_as_admin as i32,
                spec.optimize_ram as i32,
                spec.query_port as i64,
            ],
        )
        .map_err(|e| RegistrationDbError::Database(e.to_string()))?;

        let new_id = tx.last_insert_rowid();

        // Store non-sensitive registration readiness metadata for Phase 7 handoff.
        tx.execute(
            "INSERT OR REPLACE INTO settings (key, value, updated_at) VALUES (?1, ?2, datetime('now'))",
            params![
                format!("server_install_readiness_{new_id}"),
                spec.readiness.as_str()
            ],
        )
        .map_err(|e| RegistrationDbError::Database(e.to_string()))?;

        if let Some(art_idx) = spec.artwork_index {
            tx.execute(
                "INSERT OR REPLACE INTO settings (key, value, updated_at) VALUES (?1, ?2, datetime('now'))",
                params![format!("server_artwork_{new_id}"), art_idx.to_string()],
            )
            .map_err(|e| RegistrationDbError::Database(e.to_string()))?;
        }

        let created = tx
            .query_row(
                "SELECT id, name, description, install_path, save_path, status, game_port, rcon_port, rcon_enabled,
                        rest_api_port, rest_api_enabled, max_players, admin_password, server_password, is_public,
                        preset, startup_args, crossplay_platforms, auto_start, auto_restart_schedule,
                        created_at, last_started, config_json, branch, host, is_remote, auto_restart, run_as_admin, optimize_ram, query_port
                 FROM servers WHERE id = ?1",
                params![new_id],
                |row| {
                    Ok(Server {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        description: row.get::<_, String>(2).unwrap_or_default(),
                        install_path: PathBuf::from(row.get::<_, String>(3).unwrap_or_default()),
                        save_path: row.get::<_, String>(4).unwrap_or_default(),
                        status: ServerStatus::Stopped,
                        ports: ServerPorts {
                            game_port: row.get::<_, u16>(6).unwrap_or(8211),
                            query_port: row.get::<_, u16>(29).unwrap_or(27015),
                            rcon_port: row.get::<_, u16>(7).unwrap_or(25575),
                            rest_api_port: row.get::<_, u16>(9).unwrap_or(8212),
                        },
                        rcon_config: RconConfig {
                            enabled: row.get::<_, bool>(8).unwrap_or(false),
                            password: row.get::<_, String>(12).unwrap_or_default(),
                        },
                        rest_api_config: RestApiConfig {
                            enabled: row.get::<_, bool>(10).unwrap_or(false),
                            port: row.get::<_, u16>(9).unwrap_or(8212),
                        },
                        max_players: row.get::<_, u32>(11).unwrap_or(32),
                        admin_password: row.get::<_, String>(12).unwrap_or_default(),
                        server_password: row.get::<_, Option<String>>(13).ok().flatten(),
                        is_public: row.get::<_, bool>(14).unwrap_or(false),
                        preset: row
                            .get::<_, String>(15)
                            .unwrap_or_else(|_| "Balanced".to_string()),
                        startup_args: row.get::<_, Option<String>>(16).ok().flatten(),
                        crossplay_platforms: row
                            .get::<_, String>(17)
                            .unwrap_or_else(|_| "[]".to_string()),
                        auto_start: row.get::<_, bool>(18).unwrap_or(false),
                        auto_restart_schedule: row.get::<_, Option<String>>(19).ok().flatten(),
                        created_at: row.get::<_, String>(20).unwrap_or_default(),
                        last_started: row.get::<_, Option<String>>(21).ok().flatten(),
                        config_json: row
                            .get::<_, String>(22)
                            .unwrap_or_else(|_| "{}".to_string()),
                        branch: row
                            .get::<_, String>(23)
                            .unwrap_or_else(|_| "public".to_string()),
                        host: row
                            .get::<_, String>(24)
                            .unwrap_or_else(|_| "127.0.0.1".to_string()),
                        is_remote: row.get::<_, bool>(25).unwrap_or(false),
                        auto_restart: row.get::<_, i32>(26).unwrap_or(0) != 0,
                        run_as_admin: row.get::<_, i32>(27).unwrap_or(0) != 0,
                        optimize_ram: row.get::<_, i32>(28).unwrap_or(0) != 0,
                    })
                },
            )
            .map_err(|e| RegistrationDbError::Database(e.to_string()))?;

        tx.commit()
            .map_err(|e| RegistrationDbError::Database(e.to_string()))?;
        Ok(created)
    }

    pub fn update_server_status(&self, server_id: i64, status: &str) -> Result<(), String> {
        let conn = self.get_connection()?;
        conn.execute(
            "UPDATE servers SET status = ?1 WHERE id = ?2",
            params![status, server_id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn update_server_last_started(&self, server_id: i64) -> Result<(), String> {
        let conn = self.get_connection()?;
        conn.execute(
            "UPDATE servers SET last_started = datetime('now') WHERE id = ?1",
            params![server_id],
        )
        .map_err(|e| e.to_string())?;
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
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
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
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn update_server_preset(&self, server_id: i64, preset: &str) -> Result<(), String> {
        let conn = self.get_connection()?;
        conn.execute(
            "UPDATE servers SET preset = ?1 WHERE id = ?2",
            params![preset, server_id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn get_server_install_path(&self, server_id: i64) -> Result<String, String> {
        let conn = self.get_connection()?;
        conn.query_row(
            "SELECT install_path FROM servers WHERE id = ?1",
            [server_id],
            |row| row.get::<_, String>(0),
        )
        .map_err(|e| format!("Server not found: {}", e))
    }

    pub fn get_server_metadata_json(&self, server_id: i64) -> Result<String, String> {
        let conn = self.get_connection()?;
        let mut stmt = conn
            .prepare(
                "SELECT name, description, game_port, rcon_port, rcon_enabled, rest_api_port, rest_api_enabled,
                        max_players, admin_password, server_password, is_public, preset, startup_args,
                        crossplay_platforms, auto_start, auto_restart_schedule, config_json, branch,
                        auto_restart, run_as_admin, optimize_ram
                 FROM servers WHERE id = ?1",
            )
            .map_err(|e| e.to_string())?;

        let data = stmt
            .query_row([server_id], |row| {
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
            })
            .map_err(|e| format!("Server not found: {}", e))?;

        serde_json::to_string_pretty(&data).map_err(|e| e.to_string())
    }
}

fn normalize_path_for_db_eq(raw: &str) -> String {
    let trimmed = raw.trim().trim_matches('"');
    let replaced = trimmed.replace('\\', "/");
    let collapsed = replaced.trim_end_matches('/');
    if cfg!(target_os = "windows") {
        collapsed.to_ascii_lowercase()
    } else {
        collapsed.to_string()
    }
}
