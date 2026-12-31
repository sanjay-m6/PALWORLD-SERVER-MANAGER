# Transactional Server Registration & Sync (Phase 6)

## Backend Contract
`psm_services::server_registration::register_server_db_only` executes strictly DB-only registration:
1. Serializes preset/config fields into `config_json` via `ConfigGenerator::from_preset`.
2. Computes `path_comparison_key(&spec.install_path)` for local servers.
3. Calls `Database::register_server_tx` inside `tokio::task::spawn_blocking`.
4. Uses `TransactionBehavior::Immediate` and parameterized SQL (never `INSERT OR REPLACE` on `servers`).
5. Rejects duplicate local paths, duplicate remote `(LOWER(TRIM(host)), game_port)` endpoints, and local cross-column port collisions atomically before inserting.
6. Persists `server_install_readiness_{id}` and optional `server_artwork_{id}` inside the same transaction.
7. Emits exactly one non-sensitive `AppEvent` (`ServerRegistered`, `ServerImported`, or `RemoteServerRegistered`) strictly **after** commit succeeds.

## Legacy Side-Effect Comparison
Legacy `server_service::create_server` wrote INI files via `ConfigGenerator::write_config` during creation and lacked atomic path/port uniqueness transactions. Legacy `create_server` remains preserved for backward compatibility while the Phase 6 wizard exclusively calls `register_server_db_only`.

## UI Inventory Synchronization
On commit success:
- Reloads `AppState::servers` via `server_service::get_servers(&hub)` (with a recoverable `InventorySynced` warning banner and `Retry Sync` button if reload fails — never leaves a ghost duplicate or hides the committed server).
- Calls `dashboard::update::schedule_immediate_refresh(state, true, now)`.
- Updates `ActivityTimeline`, `NotificationCenter`, bottom status bar server count, global search, and `ServerDetail` routing automatically via `AppState::servers` and `EventBus`.
- Prevents duplicate submissions via `WizardState::submitting`.
