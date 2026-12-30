// Split from legacy src-tauri/src/commands/system.rs (extended server details & import parsing).

use psm_core::models::ImportConfigResponse;

pub async fn check_server_installed(install_path: String) -> Result<bool, String> {
    let base = std::path::PathBuf::from(&install_path);
    Ok(crate::process_manager::resolve_server_executable(&base).is_some())
}

pub fn map_build_id_to_version(build_id: &str) -> Option<String> {
    match build_id {
        "13317769" => Some("0.1.2.0".to_string()),
        "13327618" => Some("0.1.3.0".to_string()),
        "13333333" => Some("0.1.4.0".to_string()),
        "13426210" => Some("0.1.4.1".to_string()),
        "13601550" => Some("0.1.5.0".to_string()),
        "13601662" => Some("0.1.5.1".to_string()),
        "13745050" => Some("0.2.0.6".to_string()),
        "13876030" => Some("0.2.1.0".to_string()),
        "13904945" => Some("0.2.2.0".to_string()),
        "14349051" => Some("0.2.4.0".to_string()),
        "14867909" => Some("0.3.1.0".to_string()),
        "24181105" => Some("0.3.2.0".to_string()),
        _ => None,
    }
}

pub async fn get_server_extended_details(
    state: &std::sync::Arc<crate::hub::ServiceHub>,
    server_id: i64,
) -> Result<psm_core::models::ExtendedServerDetails, String> {
    // 1. Fetch server from DB
    let server = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        let servers = db.get_all_servers()?;
        servers
            .into_iter()
            .find(|s| s.id == server_id)
            .ok_or_else(|| "Server not found".to_string())?
    };

    // 2. Get status details conditionally based on whether it is remote or local
    let (is_installed, build_id, install_size_bytes, save_size_bytes) = if server.is_remote {
        (true, "remote".to_string(), 0u64, 0u64)
    } else {
        // Check if installed
        let is_installed =
            check_server_installed(server.install_path.to_string_lossy().to_string())
                .await
                .unwrap_or(false);

        // Read manifest for buildid
        let mut build_id = "—".to_string();
        let manifest_path = server
            .install_path
            .join("steamapps")
            .join("appmanifest_2394010.acf");
        if manifest_path.exists() {
            if let Ok(content) = std::fs::read_to_string(&manifest_path) {
                let re = regex::Regex::new(r#""buildid"\s+"(\d+)""#).unwrap();
                if let Some(caps) = re.captures(&content) {
                    if let Some(m) = caps.get(1) {
                        build_id = m.as_str().to_string();
                    }
                }
            }
        }

        // Calculate directory size of install path and Saved folder
        let install_path = server.install_path.clone();
        let saved_path = install_path.join("Pal").join("Saved");

        let (i_size, s_size) = tokio::task::spawn_blocking(move || {
            let mut i_sz = 0;
            let mut s_sz = 0;

            if install_path.exists() {
                for entry in walkdir::WalkDir::new(&install_path)
                    .into_iter()
                    .filter_map(|e| e.ok())
                {
                    if let Ok(meta) = entry.metadata() {
                        if meta.is_file() {
                            i_sz += meta.len();
                        }
                    }
                }
            }

            if saved_path.exists() {
                for entry in walkdir::WalkDir::new(&saved_path)
                    .into_iter()
                    .filter_map(|e| e.ok())
                {
                    if let Ok(meta) = entry.metadata() {
                        if meta.is_file() {
                            s_sz += meta.len();
                        }
                    }
                }
            }

            (i_sz, s_sz)
        })
        .await
        .unwrap_or((0, 0));

        (is_installed, build_id, i_size, s_size)
    };

    // 5. Query mod count dynamically from filesystem
    let mod_count = crate::mods_local::list_installed_mods(state, server_id)
        .await
        .map(|v| v.len() as u32)
        .unwrap_or(0);

    // 6. Check RCON status and REST API status
    let is_running = server.is_remote || state.process_manager.is_server_running(server_id);
    let host = if server.is_remote {
        &server.host
    } else {
        "127.0.0.1"
    };
    let is_rcon_reachable = if is_running {
        let addr = format!("{}:{}", host, server.ports.rcon_port);
        tokio::time::timeout(
            std::time::Duration::from_millis(200),
            tokio::net::TcpStream::connect(&addr),
        )
        .await
        .map(|res| res.is_ok())
        .unwrap_or(false)
    } else {
        false
    };

    let rcon_status = if !server.rcon_config.enabled {
        "disabled".to_string()
    } else if is_rcon_reachable {
        "connected".to_string()
    } else {
        "disconnected".to_string()
    };

    let is_rest_reachable = if server.is_remote {
        let addr = format!("{}:{}", host, server.rest_api_config.port);
        tokio::time::timeout(
            std::time::Duration::from_millis(200),
            tokio::net::TcpStream::connect(&addr),
        )
        .await
        .map(|res| res.is_ok())
        .unwrap_or(false)
    } else {
        is_running
    };

    let rest_api_status = if !server.rest_api_config.enabled {
        "disabled".to_string()
    } else if is_rest_reachable {
        "active".to_string()
    } else {
        "disabled".to_string()
    };

    // 7. Get Disk space
    let mut disk_free_bytes = 0;
    let mut disk_total_bytes = 0;

    if !server.is_remote {
        let path_to_check = if server.install_path.exists() {
            server.install_path.clone()
        } else {
            std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("C:\\"))
        };

        if let Ok(abs_path) =
            std::fs::canonicalize(&path_to_check).or(Ok::<_, std::io::Error>(path_to_check))
        {
            let disks = sysinfo::Disks::new_with_refreshed_list();
            for disk in &disks {
                if abs_path.starts_with(disk.mount_point()) {
                    disk_free_bytes = disk.available_space();
                    disk_total_bytes = disk.total_space();
                    break;
                }
            }
        }
    }

    // 8. Get Game Version and Server Version
    let mut server_version = "—".to_string();
    let mut game_version = "—".to_string();

    // Load last known version from DB first (sync)
    {
        if let Ok(db) = state.db.lock() {
            if let Ok(Some(last_ver)) = db.get_setting(&format!("last_known_version_{}", server_id))
            {
                server_version = last_ver.clone();
                game_version = if last_ver.starts_with('v') {
                    last_ver.clone()
                } else {
                    format!("v{}", last_ver)
                };
            }
        }
    }

    // Fall back to mapping the Build ID if version is still unknown
    if server_version == "—" && build_id != "—" && !build_id.is_empty() {
        if let Some(mapped) = map_build_id_to_version(&build_id) {
            server_version = mapped.clone();
            game_version = format!("v{}", mapped);
        } else {
            server_version = format!("Build {}", build_id);
            game_version = format!("Build {}", build_id);
        }
    }

    // Fetch dynamically via REST API if running (async)
    if is_running {
        let client = crate::palworld_rest_api::PalworldRestApiClient::new(
            host,
            server.ports.rest_api_port,
            &server.admin_password,
        );
        if let Ok(info) = client.get_server_info().await {
            server_version = info.version.clone();
            game_version = if info.version.starts_with('v') {
                info.version.clone()
            } else {
                format!("v{}", info.version)
            };

            // Save back to DB (sync)
            if let Ok(db) = state.db.lock() {
                let _ = db.set_setting(&format!("last_known_version_{}", server_id), &info.version);
            }
        }
    }

    Ok(psm_core::models::ExtendedServerDetails {
        server_id,
        is_installed,
        build_id,
        branch: server.branch,
        install_size_bytes,
        save_size_bytes,
        mod_count,
        rcon_status,
        rest_api_status,
        disk_free_bytes,
        disk_total_bytes,
        game_version,
        server_version,
    })
}

/// Forwards a frontend debug-mode trace message into the same log file the backend
/// itself writes to (see main.rs's setup_logging -- startup.log in the app data
/// dir). The frontend's own console is invisible on a production build (no devtools
/// open by default), so without this, "turn on debug mode and see what's happening"
/// only ever worked for a dev build with devtools open. Logged at `info` level
/// deliberately -- the configured log level filter is Info, so anything logged at
/// `debug` level here would be silently dropped and defeat the whole point.
pub fn path_exists(path: String) -> bool {
    std::path::Path::new(&path).exists()
}

pub async fn parse_existing_server_config(
    install_path: String,
) -> Result<ImportConfigResponse, String> {
    use crate::config_generator::ConfigGenerator;
    use crate::ini_parser;
    use std::path::PathBuf;

    use crate::process_manager::resolve_server_executable;

    let base = PathBuf::from(&install_path);
    let mut detected_path = base.clone();
    let mut exe_found = false;

    // 1. Check if the directory itself has the exe
    if resolve_server_executable(&detected_path).is_some() {
        exe_found = true;
    }

    // 2. If not, scan immediate subdirectories for it (e.g. if pointing to a common folder)
    if !exe_found {
        if let Ok(entries) = std::fs::read_dir(&base) {
            for entry in entries.flatten() {
                if let Ok(file_type) = entry.file_type() {
                    if file_type.is_dir() {
                        let sub_dir = entry.path();
                        if resolve_server_executable(&sub_dir).is_some() {
                            detected_path = sub_dir;
                            exe_found = true;
                            break;
                        }
                    }
                }
            }
        }
    }

    // 3. What if they selected a subfolder of the server (like "Pal", "Binaries", etc.)? Traverse upwards.
    if !exe_found {
        let mut current = base.clone();
        for _ in 0..4 {
            if resolve_server_executable(&current).is_some() {
                detected_path = current;
                exe_found = true;
                break;
            }
            if let Some(parent) = current.parent() {
                current = parent.to_path_buf();
            } else {
                break;
            }
        }
    }

    if !exe_found {
        return Err("The selected directory does not appear to contain a Palworld server installation (no PalServer executable found).".to_string());
    }

    let install_path_str = detected_path.to_string_lossy().to_string();
    let settings_path = ConfigGenerator::get_settings_path(&install_path_str);
    let default_settings_path = detected_path.join("DefaultPalWorldSettings.ini");

    let mut import_resp = ImportConfigResponse {
        name: "Imported Server".to_string(),
        description: "".to_string(),
        install_path: install_path_str.clone(),
        game_port: 8211,
        query_port: 27015,
        rcon_port: 25575,
        rest_api_port: 8212,
        max_players: 32,
        admin_password: "admin".to_string(),
        server_password: None,
        public_ip: None,
    };

    let final_settings_path = if settings_path.exists() {
        Some(settings_path)
    } else if default_settings_path.exists() {
        Some(default_settings_path)
    } else {
        None
    };

    if let Some(path) = final_settings_path {
        if let Ok(settings_map) = ini_parser::read_settings_file(&path) {
            if let Some(v) = settings_map.get("ServerName") {
                import_resp.name = v.trim_matches('"').to_string();
            }
            if let Some(v) = settings_map.get("ServerDescription") {
                import_resp.description = v.trim_matches('"').to_string();
            }
            if let Some(v) = settings_map.get("PublicPort") {
                if let Ok(port) = v.parse::<u16>() {
                    import_resp.game_port = port;
                }
            }
            if let Some(v) = settings_map.get("QueryPort") {
                if let Ok(port) = v.parse::<u16>() {
                    import_resp.query_port = port;
                }
            }
            if let Some(v) = settings_map.get("RCONPort") {
                if let Ok(port) = v.parse::<u16>() {
                    import_resp.rcon_port = port;
                }
            }
            if let Some(v) = settings_map.get("RESTAPIPort") {
                if let Ok(port) = v.parse::<u16>() {
                    import_resp.rest_api_port = port;
                }
            }
            if let Some(v) = settings_map.get("ServerPlayerMaxNum") {
                if let Ok(players) = v.parse::<u32>() {
                    import_resp.max_players = players;
                }
            }
            if let Some(v) = settings_map.get("AdminPassword") {
                let pass = v.trim_matches('"').to_string();
                if !pass.is_empty() {
                    import_resp.admin_password = pass;
                }
            }
            if let Some(v) = settings_map.get("ServerPassword") {
                let pass = v.trim_matches('"').to_string();
                if !pass.is_empty() {
                    import_resp.server_password = Some(pass);
                }
            }
            if let Some(v) = settings_map.get("PublicIP") {
                let ip = v.trim_matches('"').to_string();
                if !ip.is_empty() {
                    import_resp.public_ip = Some(ip);
                }
            }
        }
    }

    Ok(import_resp)
}
