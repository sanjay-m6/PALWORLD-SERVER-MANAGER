use crate::config_generator::ConfigGenerator;
/// Config Service Operations — Read/write PalWorldSettings.ini
use psm_core::models::PalworldConfig;

/// One port role's configured value plus whether it's UDP (true) or TCP (false).
type PortCheck<'a> = (&'a str, u16, bool);

/// The port roles that actually get bound for a given config -- REST API is only
/// included when it's enabled, since an unused, disabled port shouldn't block a save
/// just because something else happens to be sitting on that number.
fn active_port_checks(config: &PalworldConfig) -> Vec<PortCheck<'_>> {
    let mut checks: Vec<PortCheck> = vec![
        ("Game Port", config.public_port, true),
        ("Query Port", config.query_port, true),
        ("RCON Port", config.rcon_port, false),
    ];
    if config.rest_api_enabled {
        checks.push(("REST API Port", config.rest_api_port, false));
    }
    checks
}

/// Finds the first pair of this same config's own ports that share a number. Invalid
/// regardless of protocol -- a single server can't bind two different roles to the
/// same port number for itself.
fn find_duplicate_port(checks: &[PortCheck]) -> Option<(String, String, u16)> {
    for i in 0..checks.len() {
        for j in (i + 1)..checks.len() {
            if checks[i].1 == checks[j].1 {
                return Some((
                    checks[i].0.to_string(),
                    checks[j].0.to_string(),
                    checks[i].1,
                ));
            }
        }
    }
    None
}

/// Finds another server in our own database already configured to use `port` on any
/// of its four port roles -- a Game Port colliding with a different server's REST API
/// port still matters even though the protocols differ, because both roles are things
/// we ourselves might bind.
fn find_sibling_port_conflict(
    conn: &rusqlite::Connection,
    server_id: i64,
    port: u16,
) -> Option<String> {
    conn.query_row(
        "SELECT name FROM servers WHERE id != ?2 AND (game_port = ?1 OR query_port = ?1 OR rcon_port = ?1 OR rest_api_port = ?1)",
        rusqlite::params![port as i64, server_id],
        |row| row.get(0),
    ).ok()
}

/// Validates that `config`'s ports are actually safe to use for `server_id`: distinct
/// from each other, not claimed by a different server in our own database, and not
/// already bound by *any* other process on the machine -- another of our own running
/// servers, an unrelated game server, anything. That last check is a real OS-level
/// bind test rather than a database lookup, since this machine may well be running
/// other software our database has no idea about, and a port that's free right now
/// can still be silently stolen by Palworld's own "just pick another one" fallback
/// behavior if we don't catch the conflict ourselves before starting it.
///
/// Only meaningful while server_id's own server is stopped; both callers already
/// require that before reaching here, so no self-conflict special-casing is needed.
fn validate_ports_available(
    state: &crate::hub::ServiceHub,
    server_id: i64,
    config: &PalworldConfig,
) -> Result<(), String> {
    let checks = active_port_checks(config);

    if let Some((a, b, port)) = find_duplicate_port(&checks) {
        return Err(format!(
            "{} and {} cannot both be {}. Each port must be unique.",
            a, b, port
        ));
    }

    let db = state.db.lock().map_err(|e| e.to_string())?;
    let conn = db.get_connection()?;

    for (label, port, is_udp) in &checks {
        if let Some(other_name) = find_sibling_port_conflict(&conn, server_id, *port) {
            return Err(format!(
                "{} {} is already configured on server '{}'. Each server must use distinct ports from one another.",
                label, port, other_name
            ));
        }

        let available = if *is_udp {
            crate::network::NetworkUtils::is_udp_port_available(*port)
        } else {
            crate::network::NetworkUtils::is_tcp_port_available(*port)
        };
        if !available {
            let proto = if *is_udp { "UDP" } else { "TCP" };
            return Err(format!(
                "{} {} ({}) is already in use by another process on this machine (not necessarily one managed by this app -- e.g. another game server). Choose a different port, or stop whatever else is using it, then try again.",
                label, port, proto
            ));
        }
    }

    Ok(())
}

pub async fn get_server_config(
    state: &std::sync::Arc<crate::hub::ServiceHub>,
    server_id: i64,
) -> Result<PalworldConfig, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let conn = db.get_connection()?;

    let config_json: String = conn
        .query_row(
            "SELECT config_json FROM servers WHERE id = ?1",
            [server_id],
            |row| row.get(0),
        )
        .map_err(|e| format!("Server not found: {}", e))?;

    serde_json::from_str(&config_json).map_err(|e| format!("Failed to parse config: {}", e))
}

pub async fn save_server_config(
    state: &std::sync::Arc<crate::hub::ServiceHub>,
    server_id: i64,
    config: PalworldConfig,
) -> Result<(), String> {
    if state.process_manager.get_server_pid(server_id).is_some() {
        return Err("Cannot save configuration while the server is running. Please stop the server first, as Palworld Dedicated Server will overwrite any settings file changes upon shutting down.".to_string());
    }

    validate_ports_available(state, server_id, &config)?;

    let config_json = serde_json::to_string(&config).map_err(|e| e.to_string())?;

    // Save to database and sync columns
    {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        db.update_server_config(server_id, &config_json)?;
        db.update_server_ports_and_settings(
            server_id,
            config.public_port,
            config.query_port,
            config.rcon_port,
            config.rest_api_port,
            config.server_player_max_num,
            &config.admin_password,
            &config.server_password,
        )?;
    }

    // Write to INI file
    let (install_path, optimize_ram) = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        let conn = db.get_connection()?;
        let (path, opt) = conn
            .query_row(
                "SELECT install_path, optimize_ram FROM servers WHERE id = ?1",
                [server_id],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, i32>(1).unwrap_or(1) != 0,
                    ))
                },
            )
            .map_err(|e| e.to_string())?;
        (path, opt)
    };

    ConfigGenerator::write_config(&install_path, &config, optimize_ram)?;

    #[cfg(debug_assertions)]
    {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        config.admin_password.hash(&mut hasher);
        log::debug!(
            "[DEBUG] Write-time admin password length: {}, hash: {:x}",
            config.admin_password.len(),
            hasher.finish()
        );
    }

    Ok(())
}

pub async fn allocate_ports(
    state: &std::sync::Arc<crate::hub::ServiceHub>,
    server_id: i64,
) -> Result<psm_core::models::ServerPorts, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let conn = db.get_connection()?;

    let mut stmt = conn
        .prepare(
            "SELECT game_port, query_port, rcon_port, rest_api_port FROM servers WHERE id != ?1",
        )
        .map_err(|e| e.to_string())?;

    let port_rows = stmt
        .query_map([server_id], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, i64>(3)?,
            ))
        })
        .map_err(|e| e.to_string())?;

    let mut reserved_game_ports = std::collections::HashSet::new();
    let mut reserved_query_ports = std::collections::HashSet::new();
    let mut reserved_rcon_ports = std::collections::HashSet::new();
    let mut reserved_rest_ports = std::collections::HashSet::new();

    for (game, query, rcon, rest) in port_rows.flatten() {
        reserved_game_ports.insert(game as u16);
        reserved_query_ports.insert(query as u16);
        reserved_rcon_ports.insert(rcon as u16);
        reserved_rest_ports.insert(rest as u16);
    }

    let current_ports: Option<(u16, u16, u16, u16)> = conn
        .query_row(
            "SELECT game_port, query_port, rcon_port, rest_api_port FROM servers WHERE id = ?1",
            [server_id],
            |row| {
                Ok((
                    row.get::<_, i64>(0)? as u16,
                    row.get::<_, i64>(1)? as u16,
                    row.get::<_, i64>(2)? as u16,
                    row.get::<_, i64>(3)? as u16,
                ))
            },
        )
        .ok();

    let (cur_game, cur_query, cur_rcon, cur_rest) = current_ports.unwrap_or((0, 0, 0, 0));

    let mut game_port = 8211;
    while reserved_game_ports.contains(&game_port)
        || (game_port != cur_game
            && !crate::network::NetworkUtils::is_udp_port_available(game_port))
    {
        game_port += 1;
    }

    let mut query_port = 27015;
    while reserved_query_ports.contains(&query_port)
        || query_port == game_port
        || (query_port != cur_query
            && !crate::network::NetworkUtils::is_udp_port_available(query_port))
    {
        query_port += 1;
    }

    let mut rcon_port = 25575;
    while reserved_rcon_ports.contains(&rcon_port)
        || (rcon_port != cur_rcon
            && !crate::network::NetworkUtils::is_tcp_port_available(rcon_port))
    {
        rcon_port += 1;
    }

    let mut rest_api_port = 8212;
    while reserved_rest_ports.contains(&rest_api_port)
        || rest_api_port == game_port
        || (rest_api_port != cur_rest
            && !crate::network::NetworkUtils::is_tcp_port_available(rest_api_port))
    {
        rest_api_port += 1;
    }

    Ok(psm_core::models::ServerPorts {
        game_port,
        query_port,
        rcon_port,
        rest_api_port,
    })
}

pub async fn open_firewall_ports(
    server_name: String,
    game_port: u16,
    query_port: u16,
    rcon_port: u16,
    rest_api_port: u16,
) -> Result<(), String> {
    crate::firewall::FirewallService::open_ports(
        &server_name,
        game_port,
        query_port,
        rcon_port,
        rest_api_port,
    )
    .await
}

pub use psm_core::models::FirewallStatus;

pub async fn check_firewall_status(
    server_name: String,
    game_port: u16,
    query_port: u16,
    rcon_port: u16,
    rest_api_port: u16,
) -> Result<FirewallStatus, String> {
    crate::firewall::FirewallService::check_status(
        &server_name,
        game_port,
        query_port,
        rcon_port,
        rest_api_port,
    )
    .await
}

pub async fn get_raw_config(
    state: &std::sync::Arc<crate::hub::ServiceHub>,
    server_id: i64,
) -> Result<String, String> {
    let install_path = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        db.get_server_install_path(server_id)?
    };

    let settings_path = ConfigGenerator::get_settings_path(&install_path);
    std::fs::read_to_string(&settings_path)
        .map_err(|e| format!("Failed to read config file: {}", e))
}

pub async fn save_raw_config(
    state: &std::sync::Arc<crate::hub::ServiceHub>,
    server_id: i64,
    content: String,
) -> Result<(), String> {
    if state.process_manager.get_server_pid(server_id).is_some() {
        return Err("Cannot save configuration while the server is running. Please stop the server first, as Palworld Dedicated Server will overwrite any settings file changes upon shutting down.".to_string());
    }

    let install_path = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        db.get_server_install_path(server_id)?
    };

    let settings_path = ConfigGenerator::get_settings_path(&install_path);

    if let Some(parent) = settings_path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create config directory: {}", e))?;
    }

    std::fs::write(&settings_path, &content)
        .map_err(|e| format!("Failed to write config: {}", e))?;

    // Parse raw content
    let settings_map = crate::ini_parser::parse_palworld_settings(&content);

    // Get current config from db to preserve any unmapped settings
    let mut config = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        let conn = db.get_connection()?;
        let config_json: Option<String> = conn
            .query_row(
                "SELECT config_json FROM servers WHERE id = ?1",
                [server_id],
                |row| row.get(0),
            )
            .ok();

        config_json
            .and_then(|json| serde_json::from_str::<PalworldConfig>(&json).ok())
            .unwrap_or_default()
    };

    // Update config struct with the parsed values
    config.update_from_map(&settings_map);

    validate_ports_available(state, server_id, &config)?;

    let config_json = serde_json::to_string(&config).map_err(|e| e.to_string())?;

    // Save back to db and sync columns
    {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        db.update_server_config(server_id, &config_json)?;
        db.update_server_ports_and_settings(
            server_id,
            config.public_port,
            config.query_port,
            config.rcon_port,
            config.rest_api_port,
            config.server_player_max_num,
            &config.admin_password,
            &config.server_password,
        )?;
    }

    Ok(())
}

pub async fn get_config_presets() -> Result<Vec<serde_json::Value>, String> {
    Ok(vec![
        serde_json::json!({ "id": "casual", "name": "Casual", "description": "Relaxed gameplay with boosted rates, no death penalty, reduced difficulty", "category": "PvE" }),
        serde_json::json!({ "id": "balanced", "name": "Balanced", "description": "Default Palworld settings — the intended experience", "category": "PvE" }),
        serde_json::json!({ "id": "pvp", "name": "PvP", "description": "Player vs Player enabled with competitive settings", "category": "PvP" }),
        serde_json::json!({ "id": "hardcore", "name": "Hardcore", "description": "Maximum challenge — reduced rates, full death penalty, PvP enabled", "category": "PvP" }),
        serde_json::json!({ "id": "performance", "name": "Performance", "description": "Optimized for low-spec servers — reduced spawn rates and limits", "category": "Utility" }),
    ])
}

/// Overlays the parts of `existing` that a gameplay preset must never silently
/// discard -- this server's own identity, network ports, and credentials -- onto
/// `preset`, in place. `server_player_max_num` is deliberately left untouched (as the
/// preset's own value): it's legitimately preset-differentiated, e.g. the Performance
/// preset intentionally caps it at 16.
fn preserve_identity_fields(preset: &mut PalworldConfig, existing: &PalworldConfig) {
    preset.server_name = existing.server_name.clone();
    preset.server_description = existing.server_description.clone();
    preset.admin_password = existing.admin_password.clone();
    preset.server_password = existing.server_password.clone();
    preset.public_port = existing.public_port;
    preset.query_port = existing.query_port;
    preset.public_ip = existing.public_ip.clone();
    preset.rcon_enabled = existing.rcon_enabled;
    preset.rcon_port = existing.rcon_port;
    preset.region = existing.region.clone();
    preset.useauth = existing.useauth;
    preset.ban_list_url = existing.ban_list_url.clone();
    preset.rest_api_enabled = existing.rest_api_enabled;
    preset.rest_api_port = existing.rest_api_port;
}

pub async fn apply_preset(
    state: &std::sync::Arc<crate::hub::ServiceHub>,
    server_id: i64,
    preset: String,
) -> Result<PalworldConfig, String> {
    if state.process_manager.get_server_pid(server_id).is_some() {
        return Err("Cannot apply preset while the server is running. Please stop the server first, as Palworld Dedicated Server will overwrite any settings file changes upon shutting down.".to_string());
    }

    let mut config = ConfigGenerator::from_preset(&preset);

    // from_preset() builds a whole new PalworldConfig from PalworldConfig::default()
    // with only a handful of gameplay/difficulty fields overridden -- everything else
    // came back as hardcoded defaults. Presets are meant to be gameplay templates,
    // not a way to silently wipe a server's own identity, network ports, or
    // credentials, so pull those back from whatever's already configured for this
    // server before saving. (server_player_max_num is deliberately NOT preserved --
    // e.g. the Performance preset intentionally caps it at 16.)
    let existing_config_json: Option<String> = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        let conn = db.get_connection()?;
        conn.query_row(
            "SELECT config_json FROM servers WHERE id = ?1",
            [server_id],
            |row| row.get(0),
        )
        .ok()
    };
    if let Some(existing) =
        existing_config_json.and_then(|json| serde_json::from_str::<PalworldConfig>(&json).ok())
    {
        preserve_identity_fields(&mut config, &existing);
    }

    let config_json = serde_json::to_string(&config).map_err(|e| e.to_string())?;

    let (db, install_path, optimize_ram) = {
        let db_lock = state.db.lock().map_err(|e| e.to_string())?;
        db_lock.update_server_config(server_id, &config_json)?;
        db_lock.update_server_preset(server_id, &preset)?;
        db_lock.update_server_ports_and_settings(
            server_id,
            config.public_port,
            config.query_port,
            config.rcon_port,
            config.rest_api_port,
            config.server_player_max_num,
            &config.admin_password,
            &config.server_password,
        )?;
        let path = db_lock.get_server_install_path(server_id)?;
        let opt = {
            let conn = db_lock.get_connection()?;
            conn.query_row(
                "SELECT optimize_ram FROM servers WHERE id = ?1",
                [server_id],
                |row| row.get::<_, i32>(0),
            )
            .map(|v| v != 0)
            .unwrap_or(true)
        };
        (db_lock, path, opt)
    };
    drop(db);

    ConfigGenerator::write_config(&install_path, &config, optimize_ram)?;

    Ok(config)
}

pub fn serialize_config(config: PalworldConfig) -> Result<String, String> {
    let map = crate::ini_parser::config_to_map(&config);
    Ok(crate::ini_parser::serialize_palworld_settings(&map))
}

pub fn deserialize_config(content: String) -> Result<PalworldConfig, String> {
    let settings_map = crate::ini_parser::parse_palworld_settings(&content);
    let mut config = PalworldConfig::default();
    config.update_from_map(&settings_map);
    Ok(config)
}

#[cfg(test)]
mod port_validation_tests {
    use super::*;
    use psm_core::models::CreateServerRequest;
    use psm_database::Database;

    fn test_db() -> (Database, tempfile::TempDir) {
        let tmp = tempfile::tempdir().unwrap();
        let db_path = tmp.path().join("test.db");
        let db = Database::new(db_path).unwrap();
        (db, tmp)
    }

    fn sample_request(
        name: &str,
        game_port: u16,
        query_port: u16,
        rcon_port: u16,
        rest_api_port: u16,
    ) -> CreateServerRequest {
        CreateServerRequest {
            name: name.to_string(),
            description: None,
            install_path: "/tmp/does-not-matter".to_string(),
            preset: "Balanced".to_string(),
            game_port,
            query_port,
            rcon_port,
            rest_api_port,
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

    fn config_with_ports(
        game: u16,
        query: u16,
        rcon: u16,
        rest: u16,
        rest_enabled: bool,
    ) -> PalworldConfig {
        PalworldConfig {
            public_port: game,
            query_port: query,
            rcon_port: rcon,
            rest_api_port: rest,
            rest_api_enabled: rest_enabled,
            ..PalworldConfig::default()
        }
    }

    #[test]
    fn test_active_port_checks_excludes_rest_api_when_disabled() {
        let config = config_with_ports(8211, 27015, 25575, 8212, false);
        let checks = active_port_checks(&config);
        assert_eq!(checks.len(), 3);
        assert!(!checks.iter().any(|(label, _, _)| *label == "REST API Port"));
    }

    #[test]
    fn test_active_port_checks_includes_rest_api_when_enabled() {
        let config = config_with_ports(8211, 27015, 25575, 8212, true);
        let checks = active_port_checks(&config);
        assert_eq!(checks.len(), 4);
        assert!(checks
            .iter()
            .any(|(label, port, is_udp)| *label == "REST API Port" && *port == 8212 && !*is_udp));
    }

    #[test]
    fn test_find_duplicate_port_detects_game_and_query_collision() {
        let config = config_with_ports(8211, 8211, 25575, 8212, true);
        let checks = active_port_checks(&config);
        let dup = find_duplicate_port(&checks);
        assert!(dup.is_some());
        assert_eq!(dup.unwrap().2, 8211);
    }

    #[test]
    fn test_find_duplicate_port_none_when_all_distinct() {
        let config = config_with_ports(8211, 27015, 25575, 8212, true);
        let checks = active_port_checks(&config);
        assert!(find_duplicate_port(&checks).is_none());
    }

    #[test]
    fn test_find_sibling_port_conflict_detects_cross_column_collision() {
        // The exact bug this guards against: one server's port colliding numerically
        // with a DIFFERENT port role on another server must still be caught, even
        // though the two fields are different database columns (and often different
        // protocols) -- e.g. Server A's Game Port and Server B's REST API port.
        let (db, _tmp) = test_db();
        let server_a_id = db
            .create_server(&sample_request("Server A", 8211, 27015, 25575, 8212), "{}")
            .unwrap();
        let server_b_id = db
            .create_server(&sample_request("Server B", 9000, 9001, 9002, 9003), "{}")
            .unwrap();

        let conn = db.get_connection().unwrap();

        // Server B wants 8211 for its REST API port -- already claimed by Server A's Game Port.
        let conflict = find_sibling_port_conflict(&conn, server_b_id, 8211);
        assert_eq!(conflict.as_deref(), Some("Server A"));

        // A server checking a port it already owns itself must not conflict with itself.
        assert_eq!(find_sibling_port_conflict(&conn, server_a_id, 8211), None);

        // A genuinely unclaimed port has no conflict.
        assert_eq!(find_sibling_port_conflict(&conn, server_b_id, 12345), None);
    }

    #[test]
    fn test_preserve_identity_fields_keeps_ports_and_credentials_from_existing() {
        let mut preset = config_with_ports(8211, 27015, 25575, 8212, false);
        preset.admin_password = String::new();
        preset.server_name = "Default Name".to_string();

        let mut existing = config_with_ports(9500, 9501, 9502, 9503, true);
        existing.admin_password = "supersecret".to_string();
        existing.server_name = "My Real Server".to_string();

        preserve_identity_fields(&mut preset, &existing);

        assert_eq!(preset.public_port, 9500);
        assert_eq!(preset.query_port, 9501);
        assert_eq!(preset.rcon_port, 9502);
        assert_eq!(preset.rest_api_port, 9503);
        assert!(preset.rest_api_enabled);
        assert_eq!(preset.admin_password, "supersecret");
        assert_eq!(preset.server_name, "My Real Server");
    }

    #[test]
    fn test_preserve_identity_fields_does_not_touch_preset_specific_gameplay_fields() {
        // server_player_max_num is intentionally preset-differentiated (e.g. the
        // Performance preset caps it at 16) and must be left as the preset's own
        // value, not silently pulled back from the server's previous config.
        let mut preset = config_with_ports(8211, 27015, 25575, 8212, false);
        preset.server_player_max_num = 16;
        preset.exp_rate = 0.5;

        let mut existing = config_with_ports(8211, 27015, 25575, 8212, false);
        existing.server_player_max_num = 32;
        existing.exp_rate = 2.0;

        preserve_identity_fields(&mut preset, &existing);

        assert_eq!(preset.server_player_max_num, 16);
        assert_eq!(preset.exp_rate, 0.5);
    }
}
