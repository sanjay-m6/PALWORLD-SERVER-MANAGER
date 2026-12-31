# Phase 7 Handoff Contract — SteamCMD & Server Installation Manager

Phase 6 completed the unified server creation, read-only import, and remote registration wizard (`Route::CreateServer`), handing off cleanly persisted SQLite records with zero SteamCMD downloads or filesystem writes performed during registration.

## Persisted Handoff Fields Ready for Phase 7

| Source | Field / Key | Value / Semantics |
| --- | --- | --- |
| `servers` table / `Server` | `id` (`i64`) | Stable SQLite `AUTOINCREMENT` identifier; use for every install task, event, progress bar, and route. |
| `servers` table / `Server` | `install_path` | Normalized target directory (empty for `is_remote = true`; skip local SteamCMD installs for remote rows). |
| `servers` table / `Server` | `branch` | Verified default `"public"` or user-confirmed custom Steam `-beta` key. |
| `settings` table | `server_install_readiness_{id}` | `installation_required` (needs Phase 7 install), `existing_detected` (already present — do not overwrite!), `installation_incomplete` (resume/repair), `remote_registration` (no local install), or `unknown`. |
| `settings` table | `server_artwork_{id}` | Optional `0`–`4` index into bundled `assets/backgrounds/pal1..pal5.jpeg`. |
| `AppEvent` (`EventBus`) | `ServerRegistered`, `ServerImported`, `RemoteServerRegistered` | Non-sensitive lifecycle signals emitted strictly after DB commit. |

## Ready Integration Points
- **Completion screen hook:** `apps/desktop/src/views/server_wizard/completion.rs` renders a disabled `"Continue to Installation"` button for `WizardMode::CreateLocal`. Phase 7 should enable it to navigate to `Route::Installations` (or a server-scoped install view) pre-selected with `outcome.server.id`.
- **Dashboard & shell sync:** Reuse `AppState::servers`, `ServiceHub`, `dashboard::update::schedule_immediate_refresh(state, true, now)`, and existing `AppEvent::{InstallationStarted, InstallationProgress, InstallationLog, InstallationCompleted, InstallationFailed, InstallationCancelled}` (already wired to `DashboardState::active_installs` and `ActivityTimeline`).
- **Existing backend services:** `crates/services/src/installation_manager.rs` and `crates/services/src/steamcmd.rs` are already extracted in the workspace (do not duplicate them).

## Required Invariants to Preserve
1. Preserve `RULE 01`–`30`, `UI RULE 01`–`25`, `STARTUP RULE 01`–`15`, `SHELL RULE 01`–`20`, `DASHBOARD RULE 01`–`20`, and `WIZARD RULE 01`–`20`.
2. Never automatically wipe or overwrite an existing installation (`existing_detected`); always require explicit user confirmation before destructive repair or re-install actions.
3. Never create a second `ServiceHub`, SQLite connection pool, or `sysinfo::System`.
4. Never trigger real SteamCMD downloads, firewall edits, or UAC prompts in automated tests (use `tempfile::tempdir()` and synthetic fixtures).
5. Preserve `windows_snap_layouts_verified: false` and the documented Iced `0.14.0` AccessKit limitation until verified otherwise.
6. Zero Phase 7 UI code has been written in Phase 6.
