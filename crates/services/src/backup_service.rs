use chrono::Local;
/// Backup Service
///
/// Manages backup creation, restoration, and retention for Palworld server saves.
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;
use zip::write::SimpleFileOptions;

pub struct BackupService;

impl BackupService {
    /// Create a backup of a server's save data and config. `metadata_json`, when
    /// given, is embedded as a top-level `server_metadata.json` entry (this app's
    /// own DB-only settings for the server -- see `Database::get_server_metadata_json`)
    /// so the archive is self-sufficient for repairing a server even if the database
    /// row itself is ever lost, not just if the install directory is damaged.
    pub fn create_backup(
        install_path: &str,
        backup_dir: &str,
        label: Option<&str>,
        include_configs: bool,
        include_saves: bool,
        metadata_json: Option<&str>,
    ) -> Result<(PathBuf, i64), String> {
        let timestamp = Local::now().format("%Y%m%d_%H%M%S").to_string();
        let backup_name = if let Some(label) = label {
            format!("backup_{}_{}.zip", label.replace(' ', "_"), timestamp)
        } else {
            format!("backup_{}.zip", timestamp)
        };

        let backup_path = PathBuf::from(backup_dir).join(&backup_name);
        fs::create_dir_all(backup_dir)
            .map_err(|e| format!("Failed to create backup directory: {}", e))?;

        let file = fs::File::create(&backup_path)
            .map_err(|e| format!("Failed to create backup file: {}", e))?;

        let mut zip = zip::ZipWriter::new(file);
        let options = SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .compression_level(Some(6));

        let install = PathBuf::from(install_path);

        // Backup save files
        if include_saves {
            let save_dir = install.join("Pal").join("Saved").join("SaveGames");
            if save_dir.exists() {
                Self::add_directory_to_zip(&mut zip, &save_dir, "SaveGames", options)?;
            }
        }

        // Backup config files
        if include_configs {
            let config_dir = install.join("Pal").join("Saved").join("Config");
            if config_dir.exists() {
                Self::add_directory_to_zip(&mut zip, &config_dir, "Config", options)?;
            }
        }

        if let Some(metadata) = metadata_json {
            use std::io::Write;
            zip.start_file("server_metadata.json", options)
                .map_err(|e| format!("Failed to start server_metadata.json in zip: {}", e))?;
            zip.write_all(metadata.as_bytes())
                .map_err(|e| format!("Failed to write server_metadata.json: {}", e))?;
        }

        zip.finish()
            .map_err(|e| format!("Failed to finalize backup: {}", e))?;

        let size = fs::metadata(&backup_path)
            .map(|m| m.len() as i64)
            .unwrap_or(0);

        log::info!(
            "[BACKUP] Created backup at {:?} ({} bytes)",
            backup_path,
            size
        );
        Ok((backup_path, size))
    }

    /// Restore a backup to a server. `on_progress` is called once per phase
    /// (`"validating"`, `"clearing"`, `"extracting"`) so a caller with access to an
    /// EventBus (see backup orchestration) can relay real step-by-step progress to
    /// the UI instead of the whole restore being one opaque black-box call with no
    /// visibility into which part is actually happening.
    pub fn restore_backup(
        backup_path: &str,
        install_path: &str,
        on_progress: impl Fn(&str),
    ) -> Result<(), String> {
        let backup_file =
            fs::File::open(backup_path).map_err(|e| format!("Failed to open backup: {}", e))?;

        let mut archive = zip::ZipArchive::new(backup_file)
            .map_err(|e| format!("Invalid backup archive: {}", e))?;

        let target = PathBuf::from(install_path).join("Pal").join("Saved");

        on_progress("validating");

        // Single pass: validate every entry (zip-slip guard -- Import Backup accepts
        // any .zip a user points it at with no validation, and that imported backup
        // can later be restored, so a backup archive is not fully trusted input) and
        // collect which top-level directories the backup actually contains, at the
        // same time. This used to be two separate full scans over the archive; large
        // backups (a real world save can be many thousands of files) made that
        // noticeably slow with nothing telling the user it was still working.
        let mut top_level_dirs: std::collections::HashSet<String> =
            std::collections::HashSet::new();
        for i in 0..archive.len() {
            let entry = archive
                .by_index(i)
                .map_err(|e| format!("Failed to read archive entry: {}", e))?;
            let entry_name = entry.name().replace('\\', "/");
            if Path::new(&entry_name).components().any(|c| {
                matches!(
                    c,
                    std::path::Component::ParentDir
                        | std::path::Component::RootDir
                        | std::path::Component::Prefix(_)
                )
            }) {
                return Err(format!(
                    "Refusing to restore unsafe archive entry: {}",
                    entry_name
                ));
            }
            // Only entries with a "/" count -- top-level files like
            // server_metadata.json are single files, not a directory tree, and
            // clearing them doesn't make sense (nor is it safe to fs::remove_dir_all
            // a path that's actually a file).
            if let Some(dir_name) = entry_name
                .contains('/')
                .then(|| entry_name.split('/').next().unwrap_or("").to_string())
            {
                if !dir_name.is_empty() {
                    top_level_dirs.insert(dir_name);
                }
            }
        }

        // A restore must put things back exactly as the backup captured them, not
        // merge with whatever's currently on disk -- otherwise files that exist now
        // but weren't in the backup (e.g. a player who joined after the backup was
        // taken) survive the "restore" mixed in with the older snapshot, leaving the
        // server in a state that never actually existed at any point in time. Clear
        // each top-level directory the backup actually contains (e.g. "SaveGames",
        // "Config") before extracting into it; anything not represented in the
        // backup (e.g. Logs) is left untouched.
        on_progress("clearing");
        for dir_name in &top_level_dirs {
            let existing = target.join(dir_name);
            if existing.exists() {
                fs::remove_dir_all(&existing).map_err(|e| {
                    format!(
                        "Failed to clear existing {} before restore: {}",
                        dir_name, e
                    )
                })?;
            }
        }

        on_progress("extracting");
        for i in 0..archive.len() {
            let mut entry = archive
                .by_index(i)
                .map_err(|e| format!("Failed to read archive entry: {}", e))?;

            let mut entry_name = entry.name().replace('\\', "/");
            if entry_name.is_empty() || entry_name == "server_metadata.json" {
                continue;
            }

            if entry_name.starts_with('/') {
                entry_name = entry_name[1..].to_string();
            }

            // Normalize path prefixes (e.g. Pal/Saved/..., Saved/..., 0/...)
            let relative_path = if let Some(stripped) = entry_name.strip_prefix("Pal/Saved/") {
                stripped.to_string()
            } else if let Some(stripped) = entry_name.strip_prefix("Saved/") {
                stripped.to_string()
            } else if entry_name.starts_with("0/") {
                format!("SaveGames/{}", entry_name)
            } else {
                entry_name.clone()
            };

            if relative_path.is_empty() {
                continue;
            }

            let out_path = target.join(&relative_path);

            if entry.is_dir() {
                fs::create_dir_all(&out_path)
                    .map_err(|e| format!("Failed to create directory: {}", e))?;
            } else {
                if let Some(parent) = out_path.parent() {
                    fs::create_dir_all(parent)
                        .map_err(|e| format!("Failed to create parent dir: {}", e))?;
                }
                let mut outfile = fs::File::create(&out_path)
                    .map_err(|e| format!("Failed to create file: {}", e))?;
                std::io::copy(&mut entry, &mut outfile)
                    .map_err(|e| format!("Failed to write file: {}", e))?;
            }
        }

        // Auto-detect restored World GUID under SaveGames/0/<GUID> and sync DedicatedServerName if needed
        let save_games_0 = target.join("SaveGames").join("0");
        if save_games_0.exists() {
            if let Ok(entries) = fs::read_dir(&save_games_0) {
                let world_guids: Vec<String> = entries
                    .filter_map(|e| e.ok())
                    .filter(|e| e.path().is_dir())
                    .map(|e| e.file_name().to_string_lossy().to_string())
                    .filter(|name| name.len() >= 20)
                    .collect();

                if let Some(world_guid) = world_guids.first() {
                    log::info!("[BACKUP] Found restored World GUID: {}", world_guid);
                    let ini_path = target
                        .join("Config")
                        .join("WindowsServer")
                        .join("PalWorldSettings.ini");
                    if ini_path.exists() {
                        if let Ok(content) = fs::read_to_string(&ini_path) {
                            if content.contains("DedicatedServerName=") {
                                if let Ok(re) = regex::Regex::new(r#"DedicatedServerName="[^"]*""#)
                                {
                                    let updated = re
                                        .replace(
                                            &content,
                                            format!(r#"DedicatedServerName="{}"#, world_guid),
                                        )
                                        .to_string();
                                    let _ = fs::write(&ini_path, updated);
                                }
                            }
                        }
                    }
                }
            }
        }

        log::info!("[BACKUP] Restored backup from {:?}", backup_path);
        Ok(())
    }

    /// The archive format this platform's tools handle natively by default: zip on
    /// Windows (built-in Explorer support), tar.gz everywhere else (the standard
    /// Unix convention -- every Linux/macOS file manager and the `tar` command
    /// itself handle it with no extra software needed). Internal backups are always
    /// stored as .zip regardless of platform (see `create_backup`) since that's just
    /// this app's own bookkeeping format; this only affects what a user actually
    /// gets handed when exporting a backup to send to someone else.
    pub fn default_export_extension() -> &'static str {
        if cfg!(target_os = "windows") {
            "zip"
        } else {
            "tar.gz"
        }
    }

    /// Exports an internal backup to a user-chosen destination in the platform's
    /// default archive format (see `default_export_extension`). On Windows this is a
    /// plain file copy (already a zip, byte-identical); elsewhere the zip's contents
    /// are re-packaged into a tar.gz.
    pub fn export_backup(src_backup_zip: &str, dest_path: &str) -> Result<(), String> {
        if cfg!(target_os = "windows") {
            fs::copy(src_backup_zip, dest_path)
                .map_err(|e| format!("Failed to copy backup file: {}", e))?;
            return Ok(());
        }

        let src_file =
            fs::File::open(src_backup_zip).map_err(|e| format!("Failed to open backup: {}", e))?;
        let mut archive =
            zip::ZipArchive::new(src_file).map_err(|e| format!("Invalid backup archive: {}", e))?;

        let dest_file = fs::File::create(dest_path)
            .map_err(|e| format!("Failed to create destination file: {}", e))?;
        let encoder = flate2::write::GzEncoder::new(dest_file, flate2::Compression::default());
        let mut tar_builder = tar::Builder::new(encoder);

        for i in 0..archive.len() {
            let mut entry = archive
                .by_index(i)
                .map_err(|e| format!("Failed to read archive entry: {}", e))?;
            if entry.is_dir() {
                continue; // tar creates directories implicitly from file paths
            }
            let name = entry.name().to_string();
            let mode = entry.unix_mode().unwrap_or(0o644);
            let size = entry.size();

            let mut header = tar::Header::new_gnu();
            header.set_size(size);
            header.set_mode(mode);

            tar_builder
                .append_data(&mut header, &name, &mut entry)
                .map_err(|e| format!("Failed to write {} to export archive: {}", name, e))?;
        }

        let encoder = tar_builder
            .into_inner()
            .map_err(|e| format!("Failed to finalize export archive: {}", e))?;
        encoder
            .finish()
            .map_err(|e| format!("Failed to finalize compression: {}", e))?;

        Ok(())
    }

    /// Apply retention policy — delete old backups
    pub fn apply_retention(backup_dir: &str, max_count: usize) -> Result<u32, String> {
        let mut backups: Vec<_> = fs::read_dir(backup_dir)
            .map_err(|e| e.to_string())?
            .filter_map(|e| e.ok())
            .filter(|e| {
                e.path()
                    .extension()
                    .map(|ext| ext == "zip")
                    .unwrap_or(false)
            })
            .collect();

        if backups.len() <= max_count {
            return Ok(0);
        }

        // Sort by modified time (newest first)
        backups.sort_by(|a, b| {
            b.metadata()
                .and_then(|m| m.modified())
                .unwrap_or(std::time::SystemTime::UNIX_EPOCH)
                .cmp(
                    &a.metadata()
                        .and_then(|m| m.modified())
                        .unwrap_or(std::time::SystemTime::UNIX_EPOCH),
                )
        });

        let mut deleted = 0u32;
        for backup in backups.into_iter().skip(max_count) {
            if fs::remove_file(backup.path()).is_ok() {
                deleted += 1;
            }
        }

        Ok(deleted)
    }

    fn add_directory_to_zip(
        zip: &mut zip::ZipWriter<fs::File>,
        source_dir: &Path,
        prefix: &str,
        options: SimpleFileOptions,
    ) -> Result<(), String> {
        for entry in WalkDir::new(source_dir).into_iter().filter_map(|e| e.ok()) {
            let path = entry.path();
            let relative = path.strip_prefix(source_dir).unwrap_or(path);
            let archive_path = format!(
                "{}/{}",
                prefix,
                relative.to_string_lossy().replace('\\', "/")
            );

            if path.is_dir() {
                zip.add_directory(&archive_path, options)
                    .map_err(|e| format!("Failed to add directory to zip: {}", e))?;
            } else {
                zip.start_file(&archive_path, options)
                    .map_err(|e| format!("Failed to start file in zip: {}", e))?;
                let mut file = fs::File::open(path)
                    .map_err(|e| format!("Failed to open source file: {}", e))?;
                std::io::copy(&mut file, zip)
                    .map_err(|e| format!("Failed to copy to zip: {}", e))?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use std::time::{Duration, SystemTime};

    /// Builds a fake install directory: Pal/Saved/SaveGames/world.sav and
    /// Pal/Saved/Config/WindowsServer/PalWorldSettings.ini, with the given contents.
    fn fake_install(root: &Path, save_contents: &str, config_contents: &str) {
        let save_dir = root.join("Pal").join("Saved").join("SaveGames");
        fs::create_dir_all(&save_dir).unwrap();
        fs::write(save_dir.join("world.sav"), save_contents).unwrap();

        let config_dir = root
            .join("Pal")
            .join("Saved")
            .join("Config")
            .join("WindowsServer");
        fs::create_dir_all(&config_dir).unwrap();
        fs::write(config_dir.join("PalWorldSettings.ini"), config_contents).unwrap();
    }

    fn list_zip_entries(zip_path: &Path) -> Vec<String> {
        let file = fs::File::open(zip_path).unwrap();
        let mut archive = zip::ZipArchive::new(file).unwrap();
        (0..archive.len())
            .map(|i| archive.by_index(i).unwrap().name().to_string())
            .collect()
    }

    #[test]
    fn test_create_backup_includes_save_and_config_files() {
        let install = tempfile::tempdir().unwrap();
        let backup_dir = tempfile::tempdir().unwrap();
        fake_install(install.path(), "world save data", "AdminPassword=hunter2");

        let (backup_path, size) = BackupService::create_backup(
            install.path().to_str().unwrap(),
            backup_dir.path().to_str().unwrap(),
            Some("test"),
            true,
            true,
            None,
        )
        .unwrap();

        assert!(backup_path.exists());
        assert!(size > 0);

        let entries = list_zip_entries(&backup_path);
        assert!(
            entries.iter().any(|e| e == "SaveGames/world.sav"),
            "entries: {:?}",
            entries
        );
        assert!(
            entries
                .iter()
                .any(|e| e == "Config/WindowsServer/PalWorldSettings.ini"),
            "entries: {:?}",
            entries
        );
    }

    #[test]
    fn test_create_backup_respects_include_flags() {
        let install = tempfile::tempdir().unwrap();
        let backup_dir = tempfile::tempdir().unwrap();
        fake_install(install.path(), "world save data", "AdminPassword=hunter2");

        let (backup_path, _) = BackupService::create_backup(
            install.path().to_str().unwrap(),
            backup_dir.path().to_str().unwrap(),
            Some("saves-only"),
            false, // include_configs
            true,  // include_saves
            None,
        )
        .unwrap();

        let entries = list_zip_entries(&backup_path);
        assert!(entries.iter().any(|e| e.starts_with("SaveGames/")));
        assert!(
            !entries.iter().any(|e| e.starts_with("Config/")),
            "entries: {:?}",
            entries
        );
    }

    #[test]
    fn test_create_backup_embeds_metadata_when_provided() {
        let install = tempfile::tempdir().unwrap();
        let backup_dir = tempfile::tempdir().unwrap();
        fake_install(install.path(), "world save data", "AdminPassword=hunter2");

        let metadata = r#"{"name":"My Server","game_port":8211}"#;
        let (backup_path, _) = BackupService::create_backup(
            install.path().to_str().unwrap(),
            backup_dir.path().to_str().unwrap(),
            Some("with-meta"),
            true,
            true,
            Some(metadata),
        )
        .unwrap();

        let file = fs::File::open(&backup_path).unwrap();
        let mut archive = zip::ZipArchive::new(file).unwrap();
        let mut entry = archive
            .by_name("server_metadata.json")
            .expect("server_metadata.json must be present when metadata_json is given");
        let mut content = String::new();
        entry.read_to_string(&mut content).unwrap();
        assert_eq!(content, metadata);
    }

    #[test]
    fn test_create_backup_omits_metadata_when_not_provided() {
        let install = tempfile::tempdir().unwrap();
        let backup_dir = tempfile::tempdir().unwrap();
        fake_install(install.path(), "world save data", "AdminPassword=hunter2");

        let (backup_path, _) = BackupService::create_backup(
            install.path().to_str().unwrap(),
            backup_dir.path().to_str().unwrap(),
            Some("no-meta"),
            true,
            true,
            None,
        )
        .unwrap();

        let entries = list_zip_entries(&backup_path);
        assert!(
            !entries.iter().any(|e| e == "server_metadata.json"),
            "entries: {:?}",
            entries
        );
    }

    #[test]
    fn test_restore_reports_progress_through_each_phase_in_order() {
        let install = tempfile::tempdir().unwrap();
        let backup_dir = tempfile::tempdir().unwrap();
        fake_install(install.path(), "save data", "config data");

        let (backup_path, _) = BackupService::create_backup(
            install.path().to_str().unwrap(),
            backup_dir.path().to_str().unwrap(),
            Some("progress-check"),
            true,
            true,
            None,
        )
        .unwrap();

        let fresh_install = tempfile::tempdir().unwrap();
        let stages = std::cell::RefCell::new(Vec::new());
        BackupService::restore_backup(
            backup_path.to_str().unwrap(),
            fresh_install.path().to_str().unwrap(),
            |stage| stages.borrow_mut().push(stage.to_string()),
        )
        .unwrap();

        assert_eq!(
            stages.into_inner(),
            vec!["validating", "clearing", "extracting"]
        );
    }

    #[test]
    fn test_restore_writes_files_to_the_correct_location() {
        let install = tempfile::tempdir().unwrap();
        let backup_dir = tempfile::tempdir().unwrap();
        fake_install(
            install.path(),
            "original save data",
            "AdminPassword=original",
        );

        let (backup_path, _) = BackupService::create_backup(
            install.path().to_str().unwrap(),
            backup_dir.path().to_str().unwrap(),
            Some("roundtrip"),
            true,
            true,
            None,
        )
        .unwrap();

        // Restore into a fresh, empty install directory -- proves restore recreates
        // the correct path structure from scratch, not just that it happens to
        // overwrite files already sitting in the right place.
        let fresh_install = tempfile::tempdir().unwrap();
        BackupService::restore_backup(
            backup_path.to_str().unwrap(),
            fresh_install.path().to_str().unwrap(),
            |_| {},
        )
        .unwrap();

        let restored_save = fresh_install
            .path()
            .join("Pal")
            .join("Saved")
            .join("SaveGames")
            .join("world.sav");
        let restored_config = fresh_install
            .path()
            .join("Pal")
            .join("Saved")
            .join("Config")
            .join("WindowsServer")
            .join("PalWorldSettings.ini");
        assert_eq!(
            fs::read_to_string(&restored_save).unwrap(),
            "original save data"
        );
        assert_eq!(
            fs::read_to_string(&restored_config).unwrap(),
            "AdminPassword=original"
        );
    }

    #[test]
    fn test_restore_replaces_rather_than_merges_with_current_state() {
        // The exact correctness bug this guards against: a file that exists in the
        // CURRENT SaveGames directory but was never part of the backup (e.g. a player
        // who joined after the backup was taken) must NOT survive a restore mixed in
        // with the older snapshot -- that would leave the server in a state that
        // never actually existed at any point in time.
        let install = tempfile::tempdir().unwrap();
        let backup_dir = tempfile::tempdir().unwrap();
        fake_install(install.path(), "state at backup time", "AdminPassword=x");

        let (backup_path, _) = BackupService::create_backup(
            install.path().to_str().unwrap(),
            backup_dir.path().to_str().unwrap(),
            Some("stale-merge-check"),
            true,
            true,
            None,
        )
        .unwrap();

        // Simulate the world moving on after the backup: a new player file appears,
        // and the existing world save is modified further.
        let save_dir = install.path().join("Pal").join("Saved").join("SaveGames");
        fs::write(
            save_dir.join("new_player_after_backup.sav"),
            "should not survive restore",
        )
        .unwrap();
        fs::write(save_dir.join("world.sav"), "state AFTER backup, corrupted").unwrap();

        BackupService::restore_backup(
            backup_path.to_str().unwrap(),
            install.path().to_str().unwrap(),
            |_| {},
        )
        .unwrap();

        assert!(
            !save_dir.join("new_player_after_backup.sav").exists(),
            "a file absent from the backup must not survive a restore"
        );
        assert_eq!(
            fs::read_to_string(save_dir.join("world.sav")).unwrap(),
            "state at backup time",
            "restore must roll back to exactly the backed-up content, not merge with current content"
        );
    }

    #[test]
    fn test_restore_does_not_extract_metadata_file_into_saved_dir() {
        let install = tempfile::tempdir().unwrap();
        let backup_dir = tempfile::tempdir().unwrap();
        fake_install(install.path(), "save data", "config data");

        let (backup_path, _) = BackupService::create_backup(
            install.path().to_str().unwrap(),
            backup_dir.path().to_str().unwrap(),
            Some("meta-not-restored"),
            true,
            true,
            Some(r#"{"name":"Test"}"#),
        )
        .unwrap();

        let fresh_install = tempfile::tempdir().unwrap();
        BackupService::restore_backup(
            backup_path.to_str().unwrap(),
            fresh_install.path().to_str().unwrap(),
            |_| {},
        )
        .unwrap();

        let leaked_metadata_path = fresh_install
            .path()
            .join("Pal")
            .join("Saved")
            .join("server_metadata.json");
        assert!(!leaked_metadata_path.exists(), "server_metadata.json is bookkeeping-only and must not land in the live Saved directory");
    }

    #[test]
    fn test_restore_rejects_path_traversal_entries() {
        // A backup file is not fully trusted input -- Import Backup accepts any .zip
        // a user points it at with no validation, and an imported backup can later be
        // restored. A malicious archive containing "../" entries must be rejected
        // outright rather than writing outside the target directory.
        let malicious_zip = tempfile::NamedTempFile::new().unwrap();
        {
            let file = fs::File::create(malicious_zip.path()).unwrap();
            let mut zip = zip::ZipWriter::new(file);
            let options = SimpleFileOptions::default();
            zip.start_file("../../evil.txt", options).unwrap();
            use std::io::Write;
            zip.write_all(b"pwned").unwrap();
            zip.finish().unwrap();
        }

        let install = tempfile::tempdir().unwrap();
        let result = BackupService::restore_backup(
            malicious_zip.path().to_str().unwrap(),
            install.path().to_str().unwrap(),
            |_| {},
        );

        assert!(result.is_err(), "a path-traversal entry must be rejected");
        // Confirm nothing escaped: the file must not exist anywhere near the temp dir.
        let escaped_path = install
            .path()
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("evil.txt");
        assert!(!escaped_path.exists());
    }

    #[test]
    fn test_apply_retention_keeps_newest_and_deletes_the_rest() {
        let backup_dir = tempfile::tempdir().unwrap();
        let now = SystemTime::now();

        // Create 5 fake backup files with distinct, controlled modified times.
        let mut paths = Vec::new();
        for i in 0..5 {
            let path = backup_dir.path().join(format!("backup_{}.zip", i));
            fs::write(&path, "x").unwrap();
            let mtime = now - Duration::from_secs((5 - i) * 60); // i=0 oldest, i=4 newest
            let file = fs::OpenOptions::new().write(true).open(&path).unwrap();
            file.set_modified(mtime).unwrap();
            paths.push(path);
        }

        let deleted =
            BackupService::apply_retention(backup_dir.path().to_str().unwrap(), 2).unwrap();

        assert_eq!(deleted, 3);
        // Newest two (indices 3, 4) must survive; oldest three must be gone.
        assert!(!paths[0].exists());
        assert!(!paths[1].exists());
        assert!(!paths[2].exists());
        assert!(paths[3].exists());
        assert!(paths[4].exists());
    }

    #[test]
    fn test_apply_retention_is_a_noop_when_under_the_limit() {
        let backup_dir = tempfile::tempdir().unwrap();
        for i in 0..3 {
            fs::write(backup_dir.path().join(format!("backup_{}.zip", i)), "x").unwrap();
        }

        let deleted =
            BackupService::apply_retention(backup_dir.path().to_str().unwrap(), 10).unwrap();
        assert_eq!(deleted, 0);
        assert_eq!(fs::read_dir(backup_dir.path()).unwrap().count(), 3);
    }

    #[test]
    fn test_default_export_extension_matches_platform_convention() {
        let ext = BackupService::default_export_extension();
        if cfg!(target_os = "windows") {
            assert_eq!(ext, "zip");
        } else {
            assert_eq!(ext, "tar.gz");
        }
    }

    #[cfg(not(target_os = "windows"))]
    #[test]
    fn test_export_backup_produces_a_valid_tar_gz_with_matching_contents() {
        let install = tempfile::tempdir().unwrap();
        let backup_dir = tempfile::tempdir().unwrap();
        fake_install(
            install.path(),
            "save contents for export",
            "config contents for export",
        );

        let (backup_path, _) = BackupService::create_backup(
            install.path().to_str().unwrap(),
            backup_dir.path().to_str().unwrap(),
            Some("export-test"),
            true,
            true,
            Some(r#"{"name":"Export Test"}"#),
        )
        .unwrap();

        let export_dir = tempfile::tempdir().unwrap();
        let export_path = export_dir.path().join("exported.tar.gz");
        BackupService::export_backup(backup_path.to_str().unwrap(), export_path.to_str().unwrap())
            .unwrap();

        assert!(export_path.exists());

        // Must be a genuinely valid, decodable tar.gz -- not just bytes with the
        // right extension -- with the same files and content as the source backup.
        let file = fs::File::open(&export_path).unwrap();
        let gz = flate2::read::GzDecoder::new(file);
        let mut tar_archive = tar::Archive::new(gz);

        let mut found_save = false;
        let mut found_config = false;
        let mut found_metadata = false;
        for entry in tar_archive.entries().unwrap() {
            let mut entry = entry.unwrap();
            let path = entry.path().unwrap().to_string_lossy().to_string();
            let mut content = String::new();
            entry.read_to_string(&mut content).unwrap();

            if path == "SaveGames/world.sav" {
                assert_eq!(content, "save contents for export");
                found_save = true;
            } else if path == "Config/WindowsServer/PalWorldSettings.ini" {
                assert_eq!(content, "config contents for export");
                found_config = true;
            } else if path == "server_metadata.json" {
                assert_eq!(content, r#"{"name":"Export Test"}"#);
                found_metadata = true;
            }
        }

        assert!(found_save, "exported archive must contain the save file");
        assert!(
            found_config,
            "exported archive must contain the config file"
        );
        assert!(
            found_metadata,
            "exported archive must contain the embedded metadata"
        );
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn test_export_backup_is_a_byte_identical_copy_on_windows() {
        let install = tempfile::tempdir().unwrap();
        let backup_dir = tempfile::tempdir().unwrap();
        fake_install(install.path(), "save contents", "config contents");

        let (backup_path, _) = BackupService::create_backup(
            install.path().to_str().unwrap(),
            backup_dir.path().to_str().unwrap(),
            Some("export-test"),
            true,
            true,
            None,
        )
        .unwrap();

        let export_dir = tempfile::tempdir().unwrap();
        let export_path = export_dir.path().join("exported.zip");
        BackupService::export_backup(backup_path.to_str().unwrap(), export_path.to_str().unwrap())
            .unwrap();

        assert_eq!(
            fs::read(&backup_path).unwrap(),
            fs::read(&export_path).unwrap()
        );
    }
}
