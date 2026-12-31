# Phase 6 Handoff Contract — Server Creation & Import Wizard

## Entry Points Ready in Phase 5

| Location | Current State | Phase 6 Integration |
|---|---|---|
| `apps/desktop/src/navigation.rs` (`ToolbarActionId::CreateServerPending`) | Honestly disabled button with tooltip noting Phase 6 | Replace with enabled `CreateServer` action navigating to the Phase 6 wizard route/modal. |
| `apps/desktop/src/views/dashboard/empty_state.rs` | `"Create Server (Pending)"` disabled button | Wire to the same Phase 6 create/import action. |
| `AppState::servers` | Single source of truth loaded from `palworld_manager.db` | After successful DB insert/import, refresh `AppState::servers` via `server_service::get_servers(&hub)` or push the created `Server` and trigger `dashboard::update::schedule_immediate_refresh(state, true, now)`. |
| `AppState::events` (`EventBus`) | Subscribed once by the shell | Emit an appropriate `AppEvent` so `ActivityTimeline` and `NotificationCenter` update immediately without restarting the app or `ServiceHub`. |
| `DashboardPreferences::favorites` | Pruned against `valid_ids` | Newly assigned SQLite `server.id` values work automatically with favorites, deterministic artwork (`cached_server_card_artwork(id)`), `PendingActionTracker`, and `ServerDetail` routing. |

## Required Invariants to Preserve

1. Preserve `DASHBOARD RULE 01`–`20`, `SHELL RULE 01`–`20`, `STARTUP RULE 01`–`15`, and `UI RULE 01`–`25`.
2. Never create a second `ServiceHub`, database pool, or `sysinfo::System` instance inside the creation/import wizard.
3. Never block the UI thread during directory validation, INI import parsing, or SQLite writes.
4. Never wipe or overwrite existing server directories or `palworld_manager.db` records during import.
5. Keep `windows_snap_layouts_verified: false` and the Iced `0.14.0` AccessKit limitation accurately documented.
6. Verify wizard flows using `tempfile::tempdir()` and synthetic fixtures (no SteamCMD downloads, firewall edits, or UAC prompts in automated tests).
