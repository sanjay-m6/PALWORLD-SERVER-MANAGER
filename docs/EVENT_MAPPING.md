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
