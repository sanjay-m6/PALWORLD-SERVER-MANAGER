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

## Phase 6 Transactional Registration & Metadata Keys
- **Zero schema-breaking migrations:** Phase 6 writes exclusively to the existing `servers` and `settings` tables.
- **`Database::register_server_tx`** (`crates/database/src/servers.rs`):
  - Opens `TransactionBehavior::Immediate` with strictly parameterized SQL.
  - Rejects duplicate normalized local `install_path` rows (`is_remote = 0`), duplicate remote `(LOWER(TRIM(host)), game_port)` rows (`is_remote = 1`), and cross-column local port collisions (`game_port`, `query_port`, `rcon_port`, `rest_api_port`) strictly among `is_remote = 0`.
  - Uses `INSERT INTO servers` (never `INSERT OR REPLACE`) and relies on SQLite `AUTOINCREMENT` for `server.id`.
  - Stores two non-sensitive per-server keys in `settings`:
    - `server_install_readiness_{id}` (`installation_required` | `existing_detected` | `installation_incomplete` | `remote_registration` | `unknown`)
    - `server_artwork_{id}` (optional `0`–`4` index into bundled `assets/backgrounds/pal1..pal5.jpeg`)
  - Credential storage note: `admin_password` and `server_password` continue using the legacy `servers` columns in plaintext SQLite (not encrypted at rest in `v2.0.0-alpha.1`), explicitly disclosed in the Security step UI.

## Phase 7 Installation Metadata & Recovery Usage
- Reuses existing `installation_history`, `installation_recovery`, and `settings` tables (zero schema changes or migrations added).
- `InstallationManager` now stores actual `branch`, `build_id`, transfer metrics, duration, and redacted notes in `installation_history` (fixing legacy hardcoded `"public"` / `"v1.0.0"`).
- `installation_recovery` stores lightweight checkpoint fields only (`logs = ""`), avoiding unbounded console text inside SQLite.
- `server_install_readiness_{id}` transitions to `installation_verified` strictly after `verify_installation` passes, preserving `existing_detected` provenance on imported servers.
