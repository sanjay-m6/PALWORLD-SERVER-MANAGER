// Split from legacy src-tauri/src/commands/system.rs and commands/startup.rs.

use crate::network::NetworkUtils;
use crate::system_analyzer::SystemAnalyzer;
/// System & Settings Service Operations — Hardware info, SteamCMD, port checking
use psm_core::models::SystemInfo;

pub use psm_platform::startup::{get_startup_enabled, set_startup_enabled};

pub async fn get_system_info(
    state: &std::sync::Arc<crate::hub::ServiceHub>,
) -> Result<SystemInfo, String> {
    // Offloaded to the blocking pool: this is polled continuously for the dashboard's
    // CPU/RAM chart, and holds the same app-wide `sys` lock every other command that
    // touches process/system info shares -- see AppState.sys's doc comment.
    let sys_arc = state.sys.clone();
    tokio::task::spawn_blocking(move || {
        let mut sys = sys_arc.lock().map_err(|e| e.to_string())?;
        sys.refresh_cpu_all();
        sys.refresh_memory();

        Ok(SystemInfo {
            cpu_name: sys
                .cpus()
                .first()
                .map(|c| c.brand().to_string())
                .unwrap_or_default(),
            cpu_cores: sys.cpus().len() as u32,
            cpu_usage: sys.global_cpu_usage(),
            total_memory_mb: sys.total_memory() / 1024 / 1024,
            used_memory_mb: sys.used_memory() / 1024 / 1024,
            available_memory_mb: sys.available_memory() / 1024 / 1024,
            os_name: sysinfo::System::name().unwrap_or_else(|| "Unknown".to_string()),
            os_version: sysinfo::System::os_version().unwrap_or_else(|| "Unknown".to_string()),
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

pub async fn get_process_stats(
    state: &std::sync::Arc<crate::hub::ServiceHub>,
    server_id: i64,
) -> Result<serde_json::Value, String> {
    let pid = state
        .process_manager
        .get_server_pid(server_id)
        .ok_or_else(|| "Server is not running".to_string())?;

    let sys_arc = state.sys.clone();
    let stats = tokio::task::spawn_blocking(move || {
        let mut sys = sys_arc.lock().map_err(|e| e.to_string())?;
        SystemAnalyzer::get_process_stats(&mut sys, pid)
            .ok_or_else(|| "Process not found".to_string())
    })
    .await
    .map_err(|e| e.to_string())??;

    serde_json::to_value(stats).map_err(|e| e.to_string())
}

pub async fn check_port_available(port: u16) -> Result<bool, String> {
    Ok(NetworkUtils::is_port_available(port))
}

pub async fn get_public_ip() -> Result<String, String> {
    NetworkUtils::get_public_ip().await
}

pub async fn get_local_ip() -> Result<String, String> {
    NetworkUtils::get_local_ip()
}

pub async fn check_steamcmd_installed(
    state: &std::sync::Arc<crate::hub::ServiceHub>,
) -> Result<bool, String> {
    let custom_path: Option<String> = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        db.get_setting("steamcmd_path").unwrap_or(None)
    };
    Ok(state.steamcmd.resolve_configured_exe(custom_path).exists())
}

pub async fn detect_steamcmd(
    state: &std::sync::Arc<crate::hub::ServiceHub>,
) -> Result<Option<String>, String> {
    // 1. Search the PATH environment variable
    if let Some(path_var) = std::env::var_os("PATH") {
        for path_dir in std::env::split_paths(&path_var) {
            let exe_path = path_dir.join("steamcmd.exe");
            if exe_path.exists() {
                return Ok(Some(exe_path.to_string_lossy().to_string()));
            }
            let exe_path_no_ext = path_dir.join("steamcmd");
            if exe_path_no_ext.exists() {
                return Ok(Some(exe_path_no_ext.to_string_lossy().to_string()));
            }
        }
    }

    // 2. Check common OS-specific installation paths
    #[cfg(target_os = "windows")]
    let common_paths: Vec<std::path::PathBuf> = vec![
        "C:\\steamcmd\\steamcmd.exe".into(),
        "C:\\Program Files (x86)\\SteamCMD\\steamcmd.exe".into(),
        "C:\\Program Files\\SteamCMD\\steamcmd.exe".into(),
    ];
    #[cfg(not(target_os = "windows"))]
    let common_paths: Vec<std::path::PathBuf> = vec![
        "/usr/games/steamcmd".into(), // Debian/Ubuntu package
        "/usr/bin/steamcmd".into(),   // Various distro packages
        "/usr/local/bin/steamcmd".into(),
        "/opt/steamcmd/steamcmd.sh".into(),
    ];

    for p in &common_paths {
        if p.exists() {
            return Ok(Some(p.to_string_lossy().to_string()));
        }
    }

    // 3. Check user profile / home directory paths
    #[cfg(target_os = "windows")]
    let user_dir = std::env::var_os("USERPROFILE").map(std::path::PathBuf::from);
    #[cfg(not(target_os = "windows"))]
    let user_dir = std::env::var_os("HOME").map(std::path::PathBuf::from);

    if let Some(profile_path) = user_dir {
        #[cfg(target_os = "windows")]
        let user_common_paths = vec![
            profile_path.join("steamcmd").join("steamcmd.exe"),
            profile_path
                .join("Downloads")
                .join("steamcmd")
                .join("steamcmd.exe"),
            profile_path.join("Downloads").join("steamcmd.exe"),
            profile_path
                .join("AppData")
                .join("Local")
                .join("SteamCMD")
                .join("steamcmd.exe"),
        ];
        #[cfg(not(target_os = "windows"))]
        let user_common_paths = vec![
            profile_path.join("steamcmd").join("steamcmd.sh"),
            profile_path
                .join(".steam")
                .join("steamcmd")
                .join("steamcmd.sh"),
            profile_path
                .join(".local")
                .join("share")
                .join("Steam")
                .join("steamcmd")
                .join("steamcmd.sh"),
            profile_path
                .join("Downloads")
                .join("steamcmd")
                .join("steamcmd.sh"),
        ];

        for p in user_common_paths {
            if p.exists() {
                return Ok(Some(p.to_string_lossy().to_string()));
            }
        }
    }

    // 4. Default app-managed location
    let default_exe = state.steamcmd.get_steamcmd_exe();
    if default_exe.exists() {
        return Ok(Some(default_exe.to_string_lossy().to_string()));
    }

    Ok(None)
}

pub async fn install_steamcmd(
    state: &std::sync::Arc<crate::hub::ServiceHub>,
) -> Result<(), String> {
    state.steamcmd.install().await.map_err(|e| e.to_string())
}

pub async fn install_palworld_server(
    state: &std::sync::Arc<crate::hub::ServiceHub>,
    app_handle: crate::hub::ServiceContext,
    install_path: String,
    branch: Option<String>,
) -> Result<String, String> {
    state
        .steamcmd
        .install_palworld_server(app_handle, &install_path, branch.as_deref())
        .await
        .map_err(|e| e.to_string())
}

pub async fn update_palworld_server(
    state: &std::sync::Arc<crate::hub::ServiceHub>,
    app_handle: crate::hub::ServiceContext,
    install_path: String,
    branch: Option<String>,
) -> Result<String, String> {
    state
        .steamcmd
        .update_server(app_handle, &install_path, branch.as_deref())
        .await
        .map_err(|e| e.to_string())
}

pub async fn get_setting(
    state: &std::sync::Arc<crate::hub::ServiceHub>,
    key: String,
) -> Result<Option<String>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_setting(&key)
}

pub async fn set_setting(
    state: &std::sync::Arc<crate::hub::ServiceHub>,
    key: String,
    value: String,
) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.set_setting(&key, &value)
}

pub async fn setup_firewall_rules(
    state: &std::sync::Arc<crate::hub::ServiceHub>,
    server_id: i64,
) -> Result<(), String> {
    let (game_port, rcon_port, rcon_enabled) = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        let conn = db.get_connection()?;
        conn.query_row(
            "SELECT game_port, rcon_port, rcon_enabled FROM servers WHERE id = ?1",
            [server_id],
            |row| {
                Ok((
                    row.get::<_, u16>(0).unwrap_or(8211),
                    row.get::<_, u16>(1).unwrap_or(25575),
                    row.get::<_, i64>(2).unwrap_or(1),
                ))
            },
        )
        .map_err(|e| format!("Server not found: {}", e))?
    };

    #[cfg(target_os = "windows")]
    {
        // Add UDP port for game server
        let game_rule_name = format!("Palworld Game Server Port {}", game_port);

        let mut del_game = std::process::Command::new("netsh");
        del_game
            .args([
                "advfirewall",
                "firewall",
                "delete",
                "rule",
                &format!("name={}", game_rule_name),
            ])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            del_game.creation_flags(0x08000000); // CREATE_NO_WINDOW
        }
        let _ = del_game.status();

        let mut add_game = std::process::Command::new("netsh");
        add_game
            .args([
                "advfirewall",
                "firewall",
                "add",
                "rule",
                &format!("name={}", game_rule_name),
                "dir=in",
                "action=allow",
                "protocol=UDP",
                &format!("localport={}", game_port),
            ])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            add_game.creation_flags(0x08000000); // CREATE_NO_WINDOW
        }

        let status_game = add_game.status();
        if let Ok(s) = status_game {
            if !s.success() {
                return Err("Access Denied: Windows Firewall rules require Administrator privileges. Please run the manager as Administrator.".to_string());
            }
        }

        // Add TCP port for RCON if enabled
        if rcon_enabled == 1 {
            let rcon_rule_name = format!("Palworld Server RCON {}", rcon_port);

            let mut del_rcon = std::process::Command::new("netsh");
            del_rcon
                .args([
                    "advfirewall",
                    "firewall",
                    "delete",
                    "rule",
                    &format!("name={}", rcon_rule_name),
                ])
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null());
            #[cfg(target_os = "windows")]
            {
                use std::os::windows::process::CommandExt;
                del_rcon.creation_flags(0x08000000); // CREATE_NO_WINDOW
            }
            let _ = del_rcon.status();

            let mut add_rcon = std::process::Command::new("netsh");
            add_rcon
                .args([
                    "advfirewall",
                    "firewall",
                    "add",
                    "rule",
                    &format!("name={}", rcon_rule_name),
                    "dir=in",
                    "action=allow",
                    "protocol=TCP",
                    &format!("localport={}", rcon_port),
                ])
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null());
            #[cfg(target_os = "windows")]
            {
                use std::os::windows::process::CommandExt;
                add_rcon.creation_flags(0x08000000); // CREATE_NO_WINDOW
            }

            let status_rcon = add_rcon.status();
            if let Ok(s) = status_rcon {
                if !s.success() {
                    return Err("Access Denied: Windows Firewall rules require Administrator privileges. Please run the manager as Administrator.".to_string());
                }
            }
        }
    }

    Ok(())
}

pub async fn auto_start_servers(
    state: &std::sync::Arc<crate::hub::ServiceHub>,
) -> Result<u32, String> {
    let server_ids: Vec<i64> = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        let conn = db.get_connection()?;

        let mut stmt = conn.prepare(
            "SELECT id FROM servers WHERE auto_start = 1 AND status = 'stopped' AND is_remote = 0"
        ).map_err(|e| format!("Query failed: {}", e))?;

        let rows = stmt
            .query_map([], |row| row.get::<_, i64>(0))
            .map_err(|e| format!("Query failed: {}", e))?;

        rows.filter_map(|r| r.ok()).collect()
    };

    let mut started = 0u32;
    let app_handle = state.ctx.clone();
    for server_id in server_ids {
        match state.lifecycle.start(&app_handle, state, server_id).await {
            Ok(()) => {
                started += 1;
                log::info!("[STARTUP] Auto-started server ID {}", server_id);
            }
            Err(e) => {
                log::error!(
                    "[STARTUP] Failed to auto-start server ID {}: {}",
                    server_id,
                    e
                );
            }
        }
    }

    Ok(started)
}
