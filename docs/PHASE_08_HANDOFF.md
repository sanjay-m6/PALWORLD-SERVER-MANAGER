# Phase 8 Handoff Contract — Server Overview & Lifecycle Management

Phase 7 completed the SteamCMD & Server Installation Manager inside `Route::Installations` with safe queueing, read-only preflight, bounded console/charts, cancellation, recovery, verification, and Dashboard/EventBus sync. Zero Phase 8 UI screens were written.

## Contract Ready for Phase 8

| Source | Identifier / Key | Guarantee |
| --- | --- | --- |
| `servers` table / `Server` | `id` (`i64`) | Stable SQLite primary key for lifecycle, monitoring, logs, and routes. |
| `servers` table / `Server` | `install_path`, `branch`, `is_remote` | Normalized path, preserved Steam branch, remote guard (`is_remote = true` blocks local process actions). |
| `settings` table | `server_install_readiness_{id}` | `installation_verified` (new verified install), `existing_detected` (imported — preserve provenance), `installation_incomplete`, `installation_required`, `remote_registration`, or `unknown`. |
| `InstallationManager` | `active_jobs`, `queued`, `has_active_jobs()` | Check installation ownership before starting/stopping/restarting a server so lifecycle and SteamCMD never collide. |
| `process_manager` & `lifecycle` | Existing services in `ServiceHub` | Reuse `ServerLifecycleService::stop` / `ProcessManager::is_server_running` — do not duplicate OS process scanners. |
| `steamcmd_engine` / `server_import` | `resolve_server_executable`, `detect_and_parse_installation` | Use existing helpers for executable detection and config presence checks. |
| `EventBus` | `InstallationStarted`, `InstallationProgress`, `InstallationCompleted`, `InstallationFailed`, `InstallationCancelled` | Already wired to `DashboardState::active_installs`, `ActivityTimeline`, `NotificationCenter`, and `InstallationsState`. |

## Required Invariants to Preserve
1. Preserve `RULE 01`–`30`, `UI RULE 01`–`25`, `STARTUP RULE 01`–`15`, `SHELL RULE 01`–`20`, `DASHBOARD RULE 01`–`20`, `WIZARD RULE 01`–`20`, and `INSTALLATION RULE 01`–`25`.
2. Block server Start while an active install/update/repair owns that `server_id` or overlapping directory.
3. Never auto-terminate running `PalServer` processes on manager close or during updates without explicit user workflow.
4. Keep `windows_snap_layouts_verified: false`, Iced `0.14.0` AccessKit limitation, and plaintext SQLite password disclosure accurately documented.
5. Never touch production DBs or live servers in automated tests.
