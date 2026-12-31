# Event Mapping — Legacy Tauri Events to Typed Rust `AppEvent`

All internal events flow through `psm_core::events::EventBus` (bounded `tokio::sync::broadcast`, default capacity `512` events). Background services publish events independently of the active UI screen; switching routes never terminates active jobs or monitoring.

| Legacy Event Name | Legacy Payload | Producer(s) | Legacy Consumer(s) | Native `AppEvent` Variant | Delivery / Backpressure | Cancellation | Status |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `server-lifecycle` | `{ server_id, event, reason?, exit_code?, uptime_seconds?, timestamp }` | `process_manager.rs`, `server_lifecycle.rs` | `src/lib/tauri.ts` | `ServerStarted`, `ServerStopped`, `ServerCrashed`, `ServerStatusChanged` | Critical (broadcast + DB status source of truth) | Survives route changes | Migrated |
| `server-crash-loop` | `server_id: i64` | `process_manager.rs` | Unwired in `tauri.ts` | `ServerCrashLoop { server_id }` | Critical | Survives route changes | Migrated |
| `server-log` | `{ server_id, timestamp, level, message }` | `log_watcher.rs`, `commands/backup.rs` | `src/lib/tauri.ts` | `LogReceived { server_id, line }` | Bounded ring buffer (500 lines/server in UI); lag tolerated | Watcher stops via cancellation flag | Migrated |
| `install-tick` | `InstallState` | `installation_manager.rs`, `update_manager.rs` | `src/lib/tauri.ts` | `InstallationProgress(InstallState)` | Coalesced (latest state wins) | Cancel token via `cancel_server_installation` | Migrated |
| `install-progress` | `InstallProgressPayload` | `steamcmd.rs` | Legacy stream | `ServerUpdateProgress(InstallProgressPayload)` | Coalesced | Follows SteamCMD child process cancellation | Migrated |
| `install-log` | `{ serverId, line }` | `installation_manager.rs`, `update_manager.rs`, `steamcmd.rs` | `src/lib/tauri.ts` | `InstallationLog { server_id, line }` | Bounded ring buffer; progress-line deduplication | Cancel stops emitter | Migrated |
| `restore-progress` | `{ server_id, stage }` | `commands/backup.rs` | `BackupsTab.tsx` | `BackupRestoreProgress { server_id, stage }` | Critical stage transitions | Runs to safe point | Migrated |
| `rcon-status` | `{ server_id, connected }` | `commands/rcon.rs` | `src/lib/tauri.ts` | `RconStatusChanged { server_id, connected }` | Critical | Disconnect sets `false` | Migrated |
| `server-update-available` | `{ serverId, serverName, currentVersion, latestVersion, releaseTime }` | `update_manager.rs` | `ServerUpdatePopup.tsx` | `ServerUpdateAvailable(UpdateDetectedPayload)` | Critical | Cancelled when scheduler stops | Migrated |
| `desktop-notification` | `{ title, body }` | `update_manager.rs` | `src/lib/tauri.ts` (`new Notification`) | `Notification { level, title, message, desktop: true }` | Critical | N/A | Migrated (native toast Phase 4/17) |
| `in-app-notification` | `{ type, message }` | `discord_bot.rs`, `update_manager.rs` | `src/lib/tauri.ts` | `Notification { level, title, message, desktop: false }` | Bounded UI queue | N/A | Migrated |
| `discord-bot-status-changed` | `"offline" \| "connecting" \| "online"` | `discord_bot.rs` | `DiscordTab.tsx` | `DiscordStatusChanged { status }` | Critical | Bot stop emits `Offline` | Migrated |

## Additional Native Event Variants (Phase 1+ Foundation)
- `InstallationStarted`, `InstallationCompleted`, `InstallationFailed`, `InstallationCancelled`
- `BackupStarted`, `BackupCompleted`, `BackupFailed`
- `PlayerConnected`, `PlayerDisconnected`, `RconMessageReceived`
- `SystemMetricsUpdated(SystemInfo)` (produced by centralized `SystemMonitor`)
- `SchedulerTaskStarted`, `SchedulerTaskCompleted`
- `SettingsChanged { key }`
- `ApplicationError { context, message }`
- `ShutdownRequested`

## Phase 5 Dashboard Event Consumers (`AppState::push_event_summary` & `HealthTracker`)
- `ServerStarted`, `ServerStopped`, `ServerCrashed`, `ServerStatusChanged` update `AppState::servers` status immediately and append bounded entries to `DashboardState::activity` (`MAX_ACTIVITY_ENTRIES = 10`).
- `ServerCrashLoop`, `InstallationCompleted`, `InstallationFailed`, `BackupCompleted`, `BackupFailed`, and `SchedulerTaskCompleted` populate `DashboardState::activity` (secrets redacted via `redact_sensitive_text`).
- `InstallationProgress`, `InstallationCompleted`, `InstallationFailed`, and `InstallationCancelled` maintain `DashboardState::active_installs` (determinate progress bar only when verified bytes/percent exist).
- `BackupStarted`, `BackupRestoreProgress`, `BackupCompleted`, and `BackupFailed` maintain `DashboardState::active_backups` (indeterminate progress bar).
- `HealthTracker` emits deduplicated `AppEvent::Notification { desktop: false, .. }` alerts on sustained host CPU/RAM pressure (`>90%` for `>=30s`, recovery `<80%`) and low disk free (`<8 GiB`, recovery `>=10 GiB`).
- No per-sample CPU ticks or raw log lines enter `ActivityTimeline`.

## Phase 6 Server Creation & Import Events (`server_registration::register_server_db_only`)
Emitted strictly **after** `Database::register_server_tx` commits (`IMMEDIATE` transaction). None of these variants carry passwords, webhook URLs, API keys, or tokens.

| Native `AppEvent` Variant | Payload | Producer | Consumers |
| --- | --- | --- | --- |
| `ServerRegistered` | `{ server_id, name, branch }` | `server_registration::register_server_db_only` (`CreateLocal`) | `AppState::push_event_summary` → `ActivityTimeline`, `NotificationCenter` |
| `ServerImported` | `{ server_id, name, branch }` | `server_registration::register_server_db_only` (`ImportExisting`) | `AppState::push_event_summary` → `ActivityTimeline`, `NotificationCenter` |
| `RemoteServerRegistered` | `{ server_id, name, verified }` | `server_registration::register_server_db_only` (`RegisterRemote`) | `AppState::push_event_summary` → `ActivityTimeline`, `NotificationCenter` |

## Phase 7 Installation Manager Producers & Consumers
`InstallationManager` now emits typed `AppEvent`s directly (without relying on `emit_legacy`):
- `InstallationStarted { server_id, branch }` → `ActivityTimeline`
- `InstallationProgress(InstallState)` (throttled `220ms`) → `DashboardState::active_installs`, `InstallationsState::transfer_series`
- `InstallationLog { server_id, line }` (CR-progress skipped) → `InstallationsState::consoles` (bounded per server)
- `InstallationCompleted { server_id }` → `DashboardState::active_installs`, `ActivityTimeline`, `NotificationCenter` (dedup key `inst-ok-{id}`), `InstallationsState::notice`
- `InstallationFailed { server_id, error }` → `DashboardState::active_installs`, `ActivityTimeline`, `NotificationCenter` (pinned critical, dedup key `inst-err-{id}`), `InstallationsState::notice`
- `InstallationCancelled { server_id }` → `DashboardState::active_installs`, `ActivityTimeline`, `NotificationCenter` (dedup key `inst-cancel-{id}`), `InstallationsState::notice`
