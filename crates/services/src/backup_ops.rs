/// Backup Service Operations
use psm_core::models::Backup;

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct RestoreProgressPayload<'a> {
    server_id: i64,
    stage: &'a str,
}

// Matches log_watcher.rs's private LogEvent shape exactly (server_id/timestamp/level/
// message, no rename) so it lands on the same "server-log" channel the frontend's
// Logs tab already listens on -- restore breadcrumbs show up live in the same panel
// the user is already watching, right alongside the game server's own log lines,
// instead of only reaching startup.log where nothing in the app can display them.
#[derive(Clone, serde::Serialize)]
struct BackendLogEvent {
    server_id: i64,
    timestamp: String,
    level: String,
    message: String,
}

fn emit_restore_log(
    app_handle: &crate::hub::ServiceContext,
    server_id: i64,
    level: &str,
    message: String,
) {
    log::info!("[RESTORE] server={} {}", server_id, message);
    app_handle.emit_legacy(
        "server-log",
        BackendLogEvent {
            server_id,
            timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
            level: level.to_string(),
            message: format!("[Backend] {}", message),
        },
    );
}

pub async fn create_backup(
    state: &std::sync::Arc<crate::hub::ServiceHub>,
    server_id: i64,
    label: Option<String>,
) -> Result<Backup, String> {
    let (install_path, metadata_json) = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        (
            db.get_server_install_path(server_id)?,
            db.get_server_metadata_json(server_id).ok(),
        )
    };

    let app_dir = Ok::<_, String>(state.ctx.app_data_dir())
        .map_err(|e| format!("Failed to get app dir: {}", e))?;
    let backup_dir = app_dir.join("backups").join(server_id.to_string());

    let (backup_path, size) = crate::backup_service::BackupService::create_backup(
        &install_path,
        backup_dir.to_str().unwrap_or(""),
        label.as_deref(),
        true,
        true,
        metadata_json.as_deref(),
    )?;

    let db = state.db.lock().map_err(|e| e.to_string())?;
    let id = db.create_backup(
        server_id,
        "manual",
        backup_path.to_str().unwrap_or(""),
        size,
        label.as_deref(),
    )?;

    let backups = db.get_backups(server_id)?;
    backups
        .into_iter()
        .find(|b| b.id == id)
        .ok_or_else(|| "Backup created but not found".to_string())
}

pub async fn get_backups(
    state: &std::sync::Arc<crate::hub::ServiceHub>,
    server_id: i64,
) -> Result<Vec<Backup>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_backups(server_id)
}

pub async fn restore_backup(
    state: &std::sync::Arc<crate::hub::ServiceHub>,
    server_id: i64,
    backup_id: i64,
) -> Result<(), String> {
    emit_restore_log(
        &state.ctx,
        server_id,
        "info",
        format!("backup={} command received", backup_id),
    );

    emit_restore_log(
        &state.ctx,
        server_id,
        "info",
        "waiting for state.db lock...".to_string(),
    );
    let (backup_path, install_path) = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        emit_restore_log(
            &state.ctx,
            server_id,
            "info",
            "state.db lock acquired".to_string(),
        );

        let conn = db.get_connection()?;
        emit_restore_log(
            &state.ctx,
            server_id,
            "info",
            "db connection acquired (inner conn lock)".to_string(),
        );

        let backup_path: String = conn
            .query_row(
                "SELECT file_path FROM backups WHERE id = ?1",
                [backup_id],
                |row| row.get(0),
            )
            .map_err(|e| format!("Backup not found: {}", e))?;
        emit_restore_log(
            &state.ctx,
            server_id,
            "info",
            format!("backup row found: file_path={}", backup_path),
        );
        // This was the actual deadlock: `conn` is a MutexGuard on Database's own
        // internal `conn: Mutex<Connection>` (see db/mod.rs's get_connection()) --
        // std::sync::Mutex is not reentrant, and db.get_server_install_path() below
        // calls self.get_connection() again internally. With `conn` still alive here,
        // that second lock attempt was made by the same OS thread that already held
        // it, which blocks forever (not a panic, not a timeout -- just silently
        // parked). And since the outer `state.db` guard (`db`) was never dropped
        // either (the whole block never finished), every other command needing
        // state.db -- including the window's own CloseRequested handler checking the
        // "minimize to tray" setting -- would then also hang forever behind it. That
        // explains the whole observed shape of this bug: restore gets stuck with zero
        // further progress events, and the OS close button stops working too, even
        // though the rest of the app (anything not touching the DB) stays responsive.
        drop(conn);

        let install_path = db.get_server_install_path(server_id)?;
        emit_restore_log(
            &state.ctx,
            server_id,
            "info",
            format!("install_path resolved: {}", install_path),
        );
        (backup_path, install_path)
    };
    emit_restore_log(
        &state.ctx,
        server_id,
        "info",
        "state.db lock released".to_string(),
    );

    // Ensure server is stopped
    if state.process_manager.is_server_running(server_id) {
        emit_restore_log(
            &state.ctx,
            server_id,
            "warning",
            "refused: still tracked as running".to_string(),
        );
        return Err("Server must be stopped before restoring a backup".to_string());
    }

    // Check if another process for this server is already running on the OS from the
    // same install directory. Offloaded to the blocking pool -- see AppState.sys's
    // doc comment; this specific check was directly in the path of every restore
    // attempt, contending with whatever else was polling the same lock at the time.
    emit_restore_log(
        &state.ctx,
        server_id,
        "info",
        "starting OS-level running-process check".to_string(),
    );
    let install_path_lower = install_path.to_lowercase();
    let sys_arc = state.sys.clone();
    let is_already_running_on_system = tokio::task::spawn_blocking(move || {
        let mut sys = sys_arc.lock().map_err(|e| e.to_string())?;
        sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
        Ok::<bool, String>(sys.processes().values().any(|p| {
            let exe_path = p
                .exe()
                .map(|path| path.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            let name = p.name().to_string_lossy().to_lowercase();
            // starts_with (via process_belongs_to_install_path), not a raw substring
            // check -- otherwise a running "Pal2" server would falsely be treated as
            // belonging to "Pal" (its path contains "Pal"'s path as a prefix), which
            // would wrongly block restoring a completely unrelated server's backup.
            (name.contains("palserver") || exe_path.contains("palserver"))
                && crate::server_lifecycle::process_belongs_to_install_path(
                    &exe_path,
                    &install_path_lower,
                )
        }))
    })
    .await
    .map_err(|e| e.to_string())??;
    emit_restore_log(
        &state.ctx,
        server_id,
        "info",
        format!(
            "OS-level check complete: already_running={}",
            is_already_running_on_system
        ),
    );
    if is_already_running_on_system {
        emit_restore_log(
            &state.ctx,
            server_id,
            "warning",
            "refused: OS-level process still running".to_string(),
        );
        return Err("Server must be stopped before restoring a backup (another server process is running on the system).".to_string());
    }

    // Relays real step-by-step progress to the UI via events instead of the whole
    // restore being one opaque black-box call -- the frontend can show exactly
    // which phase is happening (and, on failure, exactly which phase it failed in)
    // rather than a single static "Restoring..." with no further information.
    //
    // Offloaded to the blocking pool: this does real, synchronous, potentially slow
    // file I/O (opening/validating a zip archive, recursively clearing directories,
    // extracting -- a real save can be many thousands of files), and previously ran
    // straight on the async command's own worker thread with no spawn_blocking
    // around it at all -- the same class of bug already fixed elsewhere in this pass
    // (see AppState.sys's doc comment), just missed here because it's not a sysinfo
    // scan.
    emit_restore_log(
        &state.ctx,
        server_id,
        "info",
        "invoking BackupService::restore_backup".to_string(),
    );
    let app_handle = state.ctx.clone();
    let backup_path_for_blocking = backup_path.clone();
    let install_path_for_blocking = install_path.clone();
    let result = tokio::task::spawn_blocking(move || {
        crate::backup_service::BackupService::restore_backup(
            &backup_path_for_blocking,
            &install_path_for_blocking,
            |stage| {
                emit_restore_log(&app_handle, server_id, "info", format!("stage={}", stage));
                app_handle.emit_legacy(
                    "restore-progress",
                    RestoreProgressPayload { server_id, stage },
                );
            },
        )
    })
    .await
    .map_err(|e| e.to_string())?;
    match &result {
        Ok(()) => emit_restore_log(
            &state.ctx,
            server_id,
            "info",
            "BackupService::restore_backup returned: ok".to_string(),
        ),
        Err(e) => emit_restore_log(
            &state.ctx,
            server_id,
            "error",
            format!("BackupService::restore_backup returned error: {}", e),
        ),
    }

    match &result {
        Ok(()) => {
            state.ctx.emit_legacy(
                "restore-progress",
                RestoreProgressPayload {
                    server_id,
                    stage: "completed",
                },
            );
        }
        Err(_) => {
            state.ctx.emit_legacy(
                "restore-progress",
                RestoreProgressPayload {
                    server_id,
                    stage: "failed",
                },
            );
        }
    }

    result
}

pub async fn set_backup_protected(
    state: &std::sync::Arc<crate::hub::ServiceHub>,
    backup_id: i64,
    protected: bool,
) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.set_backup_protected(backup_id, protected)
}

pub async fn delete_backup(
    state: &std::sync::Arc<crate::hub::ServiceHub>,
    backup_id: i64,
) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let file_path = db.delete_backup(backup_id)?;

    // Delete the actual file
    if std::path::Path::new(&file_path).exists() {
        let _ = std::fs::remove_file(&file_path);
    }

    Ok(())
}

pub fn default_export_extension() -> String {
    crate::backup_service::BackupService::default_export_extension().to_string()
}

pub async fn export_backup(
    state: &std::sync::Arc<crate::hub::ServiceHub>,
    backup_id: i64,
    dest_path: String,
) -> Result<(), String> {
    let file_path: String = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        let conn = db.get_connection()?;
        conn.query_row(
            "SELECT file_path FROM backups WHERE id = ?1",
            [backup_id],
            |row| row.get(0),
        )
        .map_err(|e| format!("Backup not found: {}", e))?
    };

    if !std::path::Path::new(&file_path).exists() {
        return Err("Source backup file does not exist".to_string());
    }

    crate::backup_service::BackupService::export_backup(&file_path, &dest_path)
}

pub async fn import_backup(
    state: &std::sync::Arc<crate::hub::ServiceHub>,
    server_id: i64,
    source_path: String,
    label: Option<String>,
) -> Result<Backup, String> {
    let src = std::path::Path::new(&source_path);
    if !src.exists() {
        return Err("Source file does not exist".to_string());
    }

    let app_dir = Ok::<_, String>(state.ctx.app_data_dir())
        .map_err(|e| format!("Failed to get app dir: {}", e))?;
    let backup_dir = app_dir.join("backups").join(server_id.to_string());
    std::fs::create_dir_all(&backup_dir)
        .map_err(|e| format!("Failed to create backup directory: {}", e))?;

    let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S").to_string();
    let filename = if let Some(ref l) = label {
        format!("backup_imported_{}_{}.zip", l.replace(' ', "_"), timestamp)
    } else {
        format!("backup_imported_{}.zip", timestamp)
    };
    let dest_path = backup_dir.join(filename);

    std::fs::copy(src, &dest_path)
        .map_err(|e| format!("Failed to copy file to backup directory: {}", e))?;

    let size = std::fs::metadata(&dest_path)
        .map(|m| m.len() as i64)
        .unwrap_or(0);

    let db = state.db.lock().map_err(|e| e.to_string())?;
    let id = db.create_backup(
        server_id,
        "manual",
        dest_path.to_str().unwrap_or(""),
        size,
        label.as_deref().or(Some("Imported Migration Save")),
    )?;

    let backups = db.get_backups(server_id)?;
    backups
        .into_iter()
        .find(|b| b.id == id)
        .ok_or_else(|| "Imported backup created but not found".to_string())
}

fn add_dir_to_zip_helper(
    zip: &mut zip::ZipWriter<std::fs::File>,
    source_dir: &std::path::Path,
    prefix: &str,
    options: zip::write::SimpleFileOptions,
) -> Result<(), String> {
    for entry in walkdir::WalkDir::new(source_dir)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let path = entry.path();
        let relative = path.strip_prefix(source_dir).unwrap_or(path);
        let archive_path = format!(
            "{}/{}",
            prefix,
            relative.to_string_lossy().replace('\\', "/")
        );

        if path.is_dir() {
            let _ = zip.add_directory(&archive_path, options);
        } else {
            let _ = zip.start_file(&archive_path, options);
            if let Ok(mut file) = std::fs::File::open(path) {
                let _ = std::io::copy(&mut file, zip);
            }
        }
    }
    Ok(())
}

pub async fn export_server_migration(
    state: &std::sync::Arc<crate::hub::ServiceHub>,
    server_id: i64,
    dest_path: String,
) -> Result<(), String> {
    let metadata_str = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        db.get_server_metadata_json(server_id)?
    };

    let install_path = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        db.get_server_install_path(server_id)?
    };

    let install_dir = std::path::Path::new(&install_path);
    if !install_dir.exists() {
        return Err("Server installation directory does not exist".to_string());
    }

    let file = std::fs::File::create(&dest_path)
        .map_err(|e| format!("Failed to create destination zip file: {}", e))?;

    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .compression_level(Some(6));

    zip.start_file("server_metadata.json", options)
        .map_err(|e| format!("Failed to start server_metadata.json in zip: {}", e))?;
    use std::io::Write;
    zip.write_all(metadata_str.as_bytes())
        .map_err(|e| format!("Failed to write metadata to zip: {}", e))?;

    let saved_dir = install_dir.join("Pal").join("Saved");
    if saved_dir.exists() {
        add_dir_to_zip_helper(&mut zip, &saved_dir, "Saved", options)?;
    }

    let mods_dir = install_dir.join("Mods");
    if mods_dir.exists() {
        add_dir_to_zip_helper(&mut zip, &mods_dir, "Mods", options)?;
    }

    zip.finish()
        .map_err(|e| format!("Failed to finalize migration package: {}", e))?;
    Ok(())
}

pub async fn import_server_migration(
    state: &std::sync::Arc<crate::hub::ServiceHub>,
    zip_path: String,
    new_install_path: String,
) -> Result<(), String> {
    let zip_file = std::fs::File::open(&zip_path)
        .map_err(|e| format!("Failed to open migration zip: {}", e))?;

    let mut archive = zip::ZipArchive::new(zip_file)
        .map_err(|e| format!("Invalid migration zip archive: {}", e))?;

    let metadata: serde_json::Value = {
        let mut metadata_entry = archive
            .by_name("server_metadata.json")
            .map_err(|e| format!("Migration zip is missing server_metadata.json: {}", e))?;

        let mut metadata_content = String::new();
        use std::io::Read;
        metadata_entry
            .read_to_string(&mut metadata_content)
            .map_err(|e| format!("Failed to read server_metadata.json: {}", e))?;

        serde_json::from_str(&metadata_content)
            .map_err(|e| format!("Invalid server_metadata.json: {}", e))?
    };

    let name = metadata["name"].as_str().unwrap_or("Migrated Server");
    let description = metadata["description"].as_str().unwrap_or("");
    let game_port = metadata["game_port"].as_i64().unwrap_or(8211);
    let rcon_port = metadata["rcon_port"].as_i64().unwrap_or(25575);
    let rcon_enabled = metadata["rcon_enabled"].as_i64().unwrap_or(1);
    let rest_api_port = metadata["rest_api_port"].as_i64().unwrap_or(8212);
    let rest_api_enabled = metadata["rest_api_enabled"].as_i64().unwrap_or(1);
    let max_players = metadata["max_players"].as_i64().unwrap_or(32);
    let admin_password = metadata["admin_password"].as_str().unwrap_or("");
    let server_password = metadata["server_password"].as_str().unwrap_or("");
    let is_public = metadata["is_public"].as_i64().unwrap_or(0);
    let preset = metadata["preset"].as_str().unwrap_or("Balanced");
    let startup_args = metadata["startup_args"].as_str().unwrap_or("");
    let crossplay_platforms = metadata["crossplay_platforms"].as_str().unwrap_or("[]");
    let auto_start = metadata["auto_start"].as_i64().unwrap_or(0);
    let auto_restart_schedule = metadata["auto_restart_schedule"].as_str().unwrap_or("");
    let config_json = metadata["config_json"].as_str().unwrap_or("{}");
    let branch = metadata["branch"].as_str().unwrap_or("public");
    let auto_restart = metadata["auto_restart"].as_i64().unwrap_or(1);
    let run_as_admin = metadata["run_as_admin"].as_i64().unwrap_or(1);
    let optimize_ram = metadata["optimize_ram"].as_i64().unwrap_or(1);

    let dest_dir = std::path::Path::new(&new_install_path);
    std::fs::create_dir_all(dest_dir)
        .map_err(|e| format!("Failed to create destination directory: {}", e))?;

    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| format!("Failed to read archive entry: {}", e))?;
        let entry_name = entry.name().replace('\\', "/");

        if entry_name == "server_metadata.json" {
            continue;
        }

        let out_path = dest_dir.join(&entry_name);
        if entry.is_dir() {
            std::fs::create_dir_all(&out_path)
                .map_err(|e| format!("Failed to create directory in destination: {}", e))?;
        } else {
            if let Some(parent) = out_path.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("Failed to create parent directory: {}", e))?;
            }
            let mut outfile = std::fs::File::create(&out_path)
                .map_err(|e| format!("Failed to create file: {}", e))?;
            std::io::copy(&mut entry, &mut outfile)
                .map_err(|e| format!("Failed to write file: {}", e))?;
        }
    }

    let db = state.db.lock().map_err(|e| e.to_string())?;
    let conn = db.get_connection()?;
    conn.execute(
        "INSERT INTO servers (
            name, description, install_path, game_port, rcon_port, rcon_enabled,
            rest_api_port, rest_api_enabled, max_players, admin_password, server_password,
            is_public, preset, startup_args, crossplay_platforms, auto_start,
            auto_restart_schedule, config_json, branch, auto_restart, run_as_admin, optimize_ram
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22)",
        rusqlite::params![
            name, description, new_install_path, game_port, rcon_port, rcon_enabled,
            rest_api_port, rest_api_enabled, max_players, admin_password, server_password,
            is_public, preset, startup_args, crossplay_platforms, auto_start,
            auto_restart_schedule, config_json, branch, auto_restart, run_as_admin, optimize_ram
        ]
    ).map_err(|e| format!("Failed to insert server node into database: {}", e))?;

    Ok(())
}
