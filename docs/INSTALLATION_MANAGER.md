# Installation Manager Architecture (Phase 7)

## Ownership Boundaries
- **`InstallationManager`** (`crates/services/src/installation_manager.rs`): single owner of active jobs, FIFO queue, single active SteamCMD writer, directory overlap locks, attempt IDs, cancellation routing, recovery checkpointing, and installation history persistence.
- **`SteamCmdService` & `steamcmd_engine`** (`crates/services/src/steamcmd.rs`, `steamcmd_engine/`): discovery, native `OsString` argument construction, once-compiled output parser & redactor, and staged traversal-safe archive bootstrap.
- **`installation_engine`** (`crates/services/src/installation_engine/`): typed `TaskLifecycle` state machine, `BoundedConsoleBuffer`, `TransferTracker`, read-only `run_preflight`, evidence-based `verify_installation`, `diagnose_failure`, and concurrent-pipe `run_owned_process`.
- **Database** (`crates/database/src/installations.rs`): existing `installation_history` and `installation_recovery` tables plus `settings` readiness metadata (`server_install_readiness_{id}`).
- **Desktop** (`apps/desktop/src/installations/`, `views/installations/`): presentation, per-server console display, chart series, confirmations, and `EventBus` synchronization. Zero SteamCMD spawns or SQL queries occur in view code.

## Navigation & Lifecycle Independence
Jobs execute on the shared Tokio runtime owned by `ServiceHub`. Navigating away from `Route::Installations`, minimizing, or hiding to the system tray never cancels or restarts running downloads. On explicit close while jobs are active, `views::installations::overlay` presents `"Keep running in tray"`, `"Cancel and exit"`, or `"Cancel"`.

## Phase 6 Handoff Integration
`apps/desktop/src/views/server_wizard/completion.rs` enables `"Continue to Installation"` for `WizardMode::CreateLocal` registrations, opening `Route::Installations` with `outcome.server.id` preselected and running read-only preflight checks without starting any download automatically.
