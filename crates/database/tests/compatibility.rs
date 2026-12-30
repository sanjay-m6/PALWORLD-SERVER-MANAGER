//! Ported v1.11.0 database tests (14) + required Phase 1 compatibility suite (12 scenarios).

use psm_core::models::{CreateServerRequest, ServerStatus};
use psm_database::Database;
use rusqlite::Connection;

fn test_db() -> (Database, tempfile::TempDir) {
    let tmp = tempfile::tempdir().expect("tempdir");
    let db = Database::new(tmp.path().join("palworld_manager.db")).expect("db init");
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

/// Builds a synthetic pre-migration legacy schema missing newer columns and installation tables.
fn create_legacy_fixture(path: &std::path::Path) {
    let conn = Connection::open(path).expect("open legacy fixture");
    conn.execute_batch(
        "CREATE TABLE servers (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            description TEXT DEFAULT '',
            install_path TEXT NOT NULL,
            save_path TEXT DEFAULT '',
            status TEXT DEFAULT 'stopped',
            game_port INTEGER DEFAULT 8211,
            rcon_port INTEGER DEFAULT 25575,
            rcon_enabled INTEGER DEFAULT 1,
            rest_api_port INTEGER DEFAULT 8212,
            rest_api_enabled INTEGER DEFAULT 1,
            max_players INTEGER DEFAULT 32,
            admin_password TEXT DEFAULT '',
            server_password TEXT DEFAULT '',
            is_public INTEGER DEFAULT 0,
            preset TEXT DEFAULT 'Balanced',
            startup_args TEXT DEFAULT '',
            crossplay_platforms TEXT DEFAULT '[]',
            auto_start INTEGER DEFAULT 0,
            auto_restart_schedule TEXT DEFAULT '',
            created_at TEXT DEFAULT (datetime('now')),
            last_started TEXT,
            config_json TEXT DEFAULT '{}'
        );
        CREATE TABLE settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL,
            updated_at TEXT DEFAULT (datetime('now'))
        );
        INSERT INTO servers (name, install_path, game_port, rcon_port, admin_password, config_json)
        VALUES ('Legacy Pal Server', 'C:/Servers/Pal1', 8222, 25588, 'legacy-pass', '{\"expRate\":2.0}');
        INSERT INTO settings (key, value) VALUES ('steamcmd_path', 'C:/steamcmd');
        INSERT INTO settings (key, value) VALUES ('language', 'de');",
    )
    .expect("seed legacy fixture");
}

// ── 14 Ported v1.11.0 unit tests ─────────────────────────────────────────────

#[test]
fn test_new_creates_working_database_with_schema() {
    let (db, _tmp) = test_db();
    assert!(db.get_all_servers().unwrap().is_empty());
    let info = db.info().unwrap();
    assert_eq!(info.journal_mode.to_lowercase(), "wal");
    assert!(info.foreign_keys_enabled);
}

#[test]
fn test_create_and_get_all_servers_roundtrip() {
    let (db, _tmp) = test_db();
    let id = db
        .create_server(&sample_request("My Test Server"), "{}")
        .unwrap();
    assert!(id > 0);
    let servers = db.get_all_servers().unwrap();
    assert_eq!(servers.len(), 1);
    assert_eq!(servers[0].name, "My Test Server");
    assert_eq!(servers[0].ports.game_port, 8211);
    assert_eq!(servers[0].ports.rcon_port, 25575);
    assert_eq!(servers[0].admin_password, "changeme");
    assert_eq!(servers[0].status, ServerStatus::Stopped);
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
    let id = db
        .create_server(&sample_request("Status Test"), "{}")
        .unwrap();
    db.update_server_status(id, "running").unwrap();
    assert_eq!(
        db.get_all_servers().unwrap()[0].status,
        ServerStatus::Running
    );
    db.update_server_status(id, "crashed").unwrap();
    assert_eq!(
        db.get_all_servers().unwrap()[0].status,
        ServerStatus::Crashed
    );
}

#[test]
fn test_delete_server_removes_it() {
    let (db, _tmp) = test_db();
    let id = db
        .create_server(&sample_request("To Delete"), "{}")
        .unwrap();
    db.delete_server(id).unwrap();
    assert!(db.get_all_servers().unwrap().is_empty());
}

#[test]
fn test_update_server_config_persists_json() {
    let (db, _tmp) = test_db();
    let id = db
        .create_server(&sample_request("Config Test"), "{}")
        .unwrap();
    db.update_server_config(id, r#"{"expRate": 3.5}"#).unwrap();
    assert_eq!(
        db.get_all_servers().unwrap()[0].config_json,
        r#"{"expRate": 3.5}"#
    );
}

#[test]
fn test_get_setting_returns_none_for_missing_key() {
    let (db, _tmp) = test_db();
    assert_eq!(db.get_setting("does_not_exist_setting").unwrap(), None);
}

#[test]
fn test_set_then_get_setting_roundtrip() {
    let (db, _tmp) = test_db();
    db.set_setting("steamcmd_path", "/opt/steamcmd/steamcmd.sh")
        .unwrap();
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
    assert_eq!(
        db.get_setting("discord_bot_enabled").unwrap(),
        Some("true".to_string())
    );
}

#[test]
fn test_default_settings_seeded_by_schema() {
    let (db, _tmp) = test_db();
    assert_eq!(
        db.get_setting("steamcmd_path").unwrap(),
        Some(String::new())
    );
}

#[test]
fn test_delete_backup_refuses_when_protected() {
    let (db, _tmp) = test_db();
    let server_id = db
        .create_server(&sample_request("Protected Backup"), "{}")
        .unwrap();
    let backup_id = db
        .create_backup(
            server_id,
            "manual",
            "/tmp/fake.zip",
            1024,
            Some("Important"),
        )
        .unwrap();
    db.set_backup_protected(backup_id, true).unwrap();
    assert!(db.delete_backup(backup_id).is_err());
    assert!(db
        .get_backups(server_id)
        .unwrap()
        .iter()
        .any(|b| b.id == backup_id));
}

#[test]
fn test_delete_backup_succeeds_after_unprotecting() {
    let (db, _tmp) = test_db();
    let server_id = db
        .create_server(&sample_request("Unprotect"), "{}")
        .unwrap();
    let backup_id = db
        .create_backup(server_id, "manual", "/tmp/fake.zip", 1024, Some("Temp"))
        .unwrap();
    db.set_backup_protected(backup_id, true).unwrap();
    db.set_backup_protected(backup_id, false).unwrap();
    assert!(db.delete_backup(backup_id).is_ok());
    assert!(db.get_backups(server_id).unwrap().is_empty());
}

#[test]
fn test_delete_backup_unprotected_by_default() {
    let (db, _tmp) = test_db();
    let server_id = db
        .create_server(&sample_request("Default Protection"), "{}")
        .unwrap();
    let backup_id = db
        .create_backup(server_id, "manual", "/tmp/fake.zip", 1024, None)
        .unwrap();
    assert!(db.delete_backup(backup_id).is_ok());
}

#[test]
fn test_set_backup_protected_errors_on_unknown_backup() {
    let (db, _tmp) = test_db();
    assert!(db.set_backup_protected(999_999, true).is_err());
}

// ── 12 Required Compatibility & Migration Tests ──────────────────────────────

#[test]
fn compat_01_fresh_db_and_tables() {
    let (db, _tmp) = test_db();
    let conn = db.get_connection().unwrap();
    for table in [
        "servers",
        "backups",
        "settings",
        "scheduler_tasks",
        "installed_mods",
        "ban_list",
        "server_events",
        "backup_schedules",
        "server_discord_configs",
        "installation_history",
        "installation_recovery",
    ] {
        let count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name=?1",
                [table],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(count, 1, "missing table {}", table);
    }
}

#[test]
fn compat_02_03_04_05_opens_and_migrates_legacy_fixture() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("palworld_manager.db");
    create_legacy_fixture(&path);

    let db = Database::new(path).expect("legacy fixture must migrate cleanly");
    let servers = db.get_all_servers().unwrap();
    assert_eq!(servers.len(), 1);
    assert_eq!(servers[0].name, "Legacy Pal Server");
    assert_eq!(servers[0].ports.game_port, 8222);
    assert_eq!(servers[0].ports.rcon_port, 25588);
    assert_eq!(servers[0].ports.query_port, 27015);
    assert_eq!(servers[0].branch, "public");
    assert_eq!(servers[0].host, "127.0.0.1");
    assert_eq!(
        db.get_setting("steamcmd_path").unwrap(),
        Some("C:/steamcmd".to_string())
    );
    assert_eq!(db.get_setting("language").unwrap(), Some("de".to_string()));
    assert!(db.get_install_history(servers[0].id).unwrap().is_empty());
}

#[test]
fn compat_06_repeated_migrations_are_idempotent() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("palworld_manager.db");
    create_legacy_fixture(&path);
    for _ in 0..3 {
        let db = Database::new(path.clone()).expect("repeated open must succeed");
        assert_eq!(db.get_all_servers().unwrap().len(), 1);
    }
}

#[test]
fn compat_07_handles_locked_database_error_without_replacing_file() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("locked.db");
    {
        let db = Database::new(path.clone()).unwrap();
        db.create_server(&sample_request("Keep Me"), "{}").unwrap();
    }
    let blocker = Connection::open(&path).unwrap();
    blocker.execute_batch("BEGIN EXCLUSIVE;").unwrap();
    let err = Database::new(path.clone());
    blocker.execute_batch("ROLLBACK;").unwrap();
    assert!(
        err.is_err(),
        "exclusive lock must surface an error rather than replace DB"
    );
    let db = Database::new(path).unwrap();
    assert_eq!(db.get_all_servers().unwrap()[0].name, "Keep Me");
}

#[test]
fn compat_08_invalid_corrupt_database_is_preserved_not_replaced() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("corrupt.db");
    let original_bytes = b"not a valid sqlite database file at all!!!";
    std::fs::write(&path, original_bytes).unwrap();
    let err = Database::new(path.clone());
    assert!(err.is_err());
    assert_eq!(std::fs::read(&path).unwrap(), original_bytes);
}

#[test]
fn compat_09_creates_missing_parent_directory() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp
        .path()
        .join("nested")
        .join("deep")
        .join("palworld_manager.db");
    let db = Database::new(path.clone()).unwrap();
    assert!(path.exists());
    assert!(db.get_all_servers().unwrap().is_empty());
}

#[test]
fn compat_10_supports_unicode_paths() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp
        .path()
        .join("日本語_сервер_pal")
        .join("palworld_manager.db");
    let db = Database::new(path).unwrap();
    db.create_server(&sample_request("パルサーバー"), "{}")
        .unwrap();
    assert_eq!(db.get_all_servers().unwrap()[0].name, "パルサーバー");
}

#[test]
fn compat_11_supports_paths_with_spaces() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp
        .path()
        .join("My Palworld Data Folder")
        .join("palworld_manager.db");
    let db = Database::new(path).unwrap();
    db.create_server(&sample_request("Space Path Server"), "{}")
        .unwrap();
    assert_eq!(db.get_all_servers().unwrap().len(), 1);
}

#[test]
fn compat_12_interrupted_partial_migration_and_wal_safe_backup() {
    let tmp = tempfile::tempdir().unwrap();
    let partial_path = tmp.path().join("partial.db");
    let conn = Connection::open(&partial_path).unwrap();
    conn.execute_batch(
        "CREATE TABLE servers (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL, install_path TEXT NOT NULL, branch TEXT DEFAULT 'beta');
         INSERT INTO servers (name, install_path) VALUES ('Partial Row', 'C:/Pal');",
    )
    .unwrap();
    drop(conn);

    // Partial legacy table must never be deleted or silently overwritten.
    let partial_db =
        Database::new(partial_path.clone()).expect("migration adds missing optional columns");
    assert!(partial_path.exists());
    let (name, branch, query_port): (String, String, i64) = partial_db
        .get_connection()
        .unwrap()
        .query_row(
            "SELECT name, branch, query_port FROM servers LIMIT 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    assert_eq!(name, "Partial Row");
    assert_eq!(branch, "beta");
    assert_eq!(query_port, 27015);

    // Verify WAL-safe online backup snapshot captures committed WAL data consistently.
    let (db2, tmp2) = test_db();
    db2.create_server(&sample_request("Snapshot Me"), "{}")
        .unwrap();
    let snap = tmp2.path().join("snapshots").join("snap.db");
    db2.backup_to(&snap).unwrap();
    let restored = Database::new(snap).unwrap();
    assert_eq!(restored.get_all_servers().unwrap()[0].name, "Snapshot Me");
}

#[test]
fn staged_open_secondary_and_existing_user_data_detection() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("staged.db");
    let db = Database::open_only(path.clone()).expect("open_only");
    db.run_migrations().expect("run_migrations");
    assert!(!db.has_existing_user_data().expect("fresh check"));

    let secondary = Database::open_secondary(path).expect("open_secondary");
    assert!(!secondary.has_existing_user_data().expect("secondary check"));

    db.set_setting("first_launch_completed", "true").unwrap();
    assert!(db
        .has_existing_user_data()
        .expect("marker indicates existing installation"));
}
