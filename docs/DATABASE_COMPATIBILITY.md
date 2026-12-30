# Database Compatibility & Recovery

## Identifier & File Paths

- **Application identifier:** `com.palworld.servermanager`
- **Database filename:** `palworld_manager.db`

| OS | Legacy Tauri v2 `app_data_dir()` | Native `psm-platform` `AppPaths::resolve()` | Match |
| --- | --- | --- | --- |
| Windows | `%APPDATA%\com.palworld.servermanager\palworld_manager.db` | `BaseDirs::data_dir().join("com.palworld.servermanager").join("palworld_manager.db")` | Exact |
| Linux | `$XDG_DATA_HOME/com.palworld.servermanager/palworld_manager.db` (default `~/.local/share/...`) | `BaseDirs::data_dir().join("com.palworld.servermanager").join("palworld_manager.db")` | Exact |
| macOS | `~/Library/Application Support/com.palworld.servermanager/palworld_manager.db` | `BaseDirs::data_dir().join("com.palworld.servermanager").join("palworld_manager.db")` | Exact |

> **Important implementation note:** `directories::ProjectDirs::from("com", "palworld", "servermanager")` would resolve to `%APPDATA%\palworld\servermanager\data` on Windows — **wrong**. `psm-platform` intentionally uses `directories::BaseDirs::data_dir()` + `"com.palworld.servermanager"`.

### Historical Log Path Divergence (Preserved as Documentation)
Legacy `src-tauri/src/main.rs` placed `startup.log` and `app.lock` under `%APPDATA%\palworld-server-manager` (hyphenated), while `lib.rs` placed `palworld_manager.db` under `%APPDATA%\com.palworld.servermanager`. The native rework writes new diagnostic logs to `<app_data_dir>/logs/psm.log` and exposes `AppPaths::legacy_log_dir()` for troubleshooting references.

## SQLite Settings & Schema
- `PRAGMA journal_mode = WAL`
- `PRAGMA synchronous = NORMAL`
- `PRAGMA busy_timeout = 5000`
- `PRAGMA foreign_keys = ON`
- Tables preserved verbatim from `schema.sql`: `servers`, `backups`, `settings`, `scheduler_tasks`, `installed_mods`, `ban_list`, `server_events`, `backup_schedules`, `server_discord_configs`, plus migrated `installation_history` and `installation_recovery`.
- Migrations inspect `PRAGMA table_info(servers)` before issuing `ALTER TABLE`, eliminating swallowed SQL errors while remaining fully idempotent for repeat runs and legacy fixtures.

## Safety Change vs Legacy v1.11.0
Legacy `src-tauri/src/lib.rs` automatically renamed a failing database to `palworld_manager_corrupted_<timestamp>.db` and created a fresh empty DB. **The native rework removes that automatic replacement.** If opening or migrating `palworld_manager.db` fails:
1. No file is deleted, renamed, or overwritten.
2. The exact error and path are logged and displayed in the Phase 1 UI.
3. The user can click **Retry Initialization** after closing a conflicting process or restoring a backup.

## WAL-Safe Backup & Manual Rollback Procedure
- Programmatic snapshots use `Database::backup_to(dest)` backed by `rusqlite::backup::Backup` (SQLite Online Backup API), capturing committed WAL pages consistently. Never copy only `palworld_manager.db` while ignoring `-wal` / `-shm` files on a live connection.
- **Manual rollback to v1.11.0:**
  1. Close Palworld Server Manager (running `PalServer` processes stay alive).
  2. Copy `palworld_manager.db` (and any `-wal`/`-shm` sidecars) to a safe backup directory.
  3. Launch v1.11.0; schema remains backwards-compatible (Phase 1 adds no destructive schema changes).
