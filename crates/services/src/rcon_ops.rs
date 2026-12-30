/// RCON Service Operations
use psm_core::models::{Player, RconResponse};
use serde::Serialize;

pub struct RconStateRef(pub std::sync::Arc<crate::rcon::RconService>);
impl std::ops::Deref for RconStateRef {
    type Target = crate::rcon::RconService;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Clone, Serialize)]
pub struct RconStatusEvent {
    pub server_id: i64,
    pub connected: bool,
}

async fn ensure_connected(
    state: &crate::rcon::RconService,
    app_state: &crate::hub::ServiceHub,
    app_handle: &crate::hub::ServiceContext,
    server_id: i64,
) -> Result<(), String> {
    if state.is_connected(server_id).await {
        return Ok(());
    }

    let (host, rcon_port, admin_password) = {
        let db = app_state.db.lock().map_err(|e| e.to_string())?;
        let conn = db.get_connection()?;
        conn.query_row(
            "SELECT host, rcon_port, admin_password FROM servers WHERE id = ?1",
            [server_id],
            |row| {
                Ok((
                    row.get::<_, String>(0)
                        .unwrap_or_else(|_| "127.0.0.1".to_string()),
                    row.get::<_, u16>(1).unwrap_or(25575),
                    row.get::<_, String>(2).unwrap_or_default(),
                ))
            },
        )
        .map_err(|e| format!("Server not found: {}", e))?
    };

    // Check if the admin password was changed while the server is running
    if let Some(launched_password) = app_state
        .process_manager
        .get_launched_admin_password(server_id)
    {
        if launched_password != admin_password {
            app_handle.emit_legacy(
                "rcon-status",
                RconStatusEvent {
                    server_id,
                    connected: false,
                },
            );
            return Err("A server restart is required to apply the new admin password. Please restart the server.".to_string());
        }
    }

    match state
        .connect(server_id, &host, rcon_port, &admin_password)
        .await
    {
        Ok(_) => {
            app_handle.emit_legacy(
                "rcon-status",
                RconStatusEvent {
                    server_id,
                    connected: true,
                },
            );
            Ok(())
        }
        Err(e) => {
            app_handle.emit_legacy(
                "rcon-status",
                RconStatusEvent {
                    server_id,
                    connected: false,
                },
            );
            Err(e)
        }
    }
}

pub async fn rcon_connect(
    state: &crate::rcon::RconService,
    app_state: &std::sync::Arc<crate::hub::ServiceHub>,
    app_handle: crate::hub::ServiceContext,
    server_id: i64,
) -> Result<RconResponse, String> {
    let (host, rcon_port, admin_password) = {
        let db = app_state.db.lock().map_err(|e| e.to_string())?;
        let conn = db.get_connection()?;
        conn.query_row(
            "SELECT host, rcon_port, admin_password FROM servers WHERE id = ?1",
            [server_id],
            |row| {
                Ok((
                    row.get::<_, String>(0)
                        .unwrap_or_else(|_| "127.0.0.1".to_string()),
                    row.get::<_, u16>(1).unwrap_or(25575),
                    row.get::<_, String>(2).unwrap_or_default(),
                ))
            },
        )
        .map_err(|e| format!("Server not found: {}", e))?
    };

    // Check if the server is running (if it is a local server)
    let (is_remote, status) = {
        let db = app_state.db.lock().map_err(|e| e.to_string())?;
        let conn = db.get_connection()?;
        conn.query_row(
            "SELECT is_remote, status FROM servers WHERE id = ?1",
            [server_id],
            |row| {
                Ok((
                    row.get::<_, i32>(0).unwrap_or(0) != 0,
                    row.get::<_, String>(1)
                        .unwrap_or_else(|_| "stopped".to_string()),
                ))
            },
        )
        .map_err(|e| format!("Server not found: {}", e))?
    };

    if !is_remote {
        let is_running = app_state.process_manager.is_server_running(server_id);
        if !is_running || (status != "running" && status != "starting" && status != "online") {
            return Err("Cannot connect to RCON console because the server is not running. Please start the server first.".to_string());
        }
    }

    // Check if the admin password was changed while the server is running
    if let Some(launched_password) = app_state
        .process_manager
        .get_launched_admin_password(server_id)
    {
        if launched_password != admin_password {
            app_handle.emit_legacy(
                "rcon-status",
                RconStatusEvent {
                    server_id,
                    connected: false,
                },
            );
            return Ok(RconResponse {
                success: false,
                message: "A server restart is required to apply the new admin password. Please restart the server.".to_string(),
                data: None,
            });
        }
    }

    match state
        .connect(server_id, &host, rcon_port, &admin_password)
        .await
    {
        Ok(msg) => {
            app_handle.emit_legacy(
                "rcon-status",
                RconStatusEvent {
                    server_id,
                    connected: true,
                },
            );
            Ok(RconResponse {
                success: true,
                message: msg,
                data: None,
            })
        }
        Err(e) => {
            app_handle.emit_legacy(
                "rcon-status",
                RconStatusEvent {
                    server_id,
                    connected: false,
                },
            );
            Ok(RconResponse {
                success: false,
                message: e,
                data: None,
            })
        }
    }
}

pub async fn rcon_disconnect(
    state: &crate::rcon::RconService,
    app_handle: crate::hub::ServiceContext,
    server_id: i64,
) -> Result<(), String> {
    let res = state.disconnect(server_id).await;
    app_handle.emit_legacy(
        "rcon-status",
        RconStatusEvent {
            server_id,
            connected: false,
        },
    );
    res
}

pub async fn rcon_send_command(
    state: &crate::rcon::RconService,
    app_state: &std::sync::Arc<crate::hub::ServiceHub>,
    app_handle: crate::hub::ServiceContext,
    server_id: i64,
    command: String,
) -> Result<RconResponse, String> {
    if let Err(e) = ensure_connected(state, app_state, &app_handle, server_id).await {
        return Ok(RconResponse {
            success: false,
            message: format!("RCON auto-connect failed: {}", e),
            data: None,
        });
    }

    match state.send_command(server_id, &command).await {
        Ok(response) => {
            app_handle.emit_legacy(
                "rcon-status",
                RconStatusEvent {
                    server_id,
                    connected: true,
                },
            );
            Ok(RconResponse {
                success: true,
                message: response.clone(),
                data: Some(response),
            })
        }
        Err(e) => {
            app_handle.emit_legacy(
                "rcon-status",
                RconStatusEvent {
                    server_id,
                    connected: false,
                },
            );
            Ok(RconResponse {
                success: false,
                message: e,
                data: None,
            })
        }
    }
}

pub async fn get_player_list(
    state: &crate::rcon::RconService,
    app_state: &std::sync::Arc<crate::hub::ServiceHub>,
    app_handle: crate::hub::ServiceContext,
    server_id: i64,
) -> Result<Vec<Player>, String> {
    ensure_connected(state, app_state, &app_handle, server_id).await?;
    let response = state.send_command(server_id, "ShowPlayers").await?;
    Ok(crate::rcon::RconService::parse_player_list(&response))
}

pub async fn kick_player(
    state: &crate::rcon::RconService,
    app_state: &std::sync::Arc<crate::hub::ServiceHub>,
    app_handle: crate::hub::ServiceContext,
    server_id: i64,
    steam_id: String,
) -> Result<RconResponse, String> {
    ensure_connected(state, app_state, &app_handle, server_id).await?;
    let cmd = format!("KickPlayer {}", steam_id);
    match state.send_command(server_id, &cmd).await {
        Ok(msg) => Ok(RconResponse {
            success: true,
            message: msg,
            data: None,
        }),
        Err(e) => {
            app_handle.emit_legacy(
                "rcon-status",
                RconStatusEvent {
                    server_id,
                    connected: false,
                },
            );
            Ok(RconResponse {
                success: false,
                message: e,
                data: None,
            })
        }
    }
}

pub async fn ban_player(
    state: &crate::rcon::RconService,
    app_state: &std::sync::Arc<crate::hub::ServiceHub>,
    app_handle: crate::hub::ServiceContext,
    server_id: i64,
    steam_id: String,
) -> Result<RconResponse, String> {
    ensure_connected(state, app_state, &app_handle, server_id).await?;
    let cmd = format!("BanPlayer {}", steam_id);
    match state.send_command(server_id, &cmd).await {
        Ok(msg) => Ok(RconResponse {
            success: true,
            message: msg,
            data: None,
        }),
        Err(e) => {
            app_handle.emit_legacy(
                "rcon-status",
                RconStatusEvent {
                    server_id,
                    connected: false,
                },
            );
            Ok(RconResponse {
                success: false,
                message: e,
                data: None,
            })
        }
    }
}

pub async fn broadcast_message(
    state: &crate::rcon::RconService,
    app_state: &std::sync::Arc<crate::hub::ServiceHub>,
    app_handle: crate::hub::ServiceContext,
    server_id: i64,
    message: String,
) -> Result<RconResponse, String> {
    ensure_connected(state, app_state, &app_handle, server_id).await?;
    let cmd = format!("Broadcast {}", message);
    match state.send_command(server_id, &cmd).await {
        Ok(msg) => Ok(RconResponse {
            success: true,
            message: msg,
            data: None,
        }),
        Err(e) => {
            app_handle.emit_legacy(
                "rcon-status",
                RconStatusEvent {
                    server_id,
                    connected: false,
                },
            );
            Ok(RconResponse {
                success: false,
                message: e,
                data: None,
            })
        }
    }
}
