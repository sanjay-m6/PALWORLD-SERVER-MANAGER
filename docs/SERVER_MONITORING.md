# Server Monitoring Architecture (Phase 5)

## Single Shared Monitoring Owner

All host and managed-process monitoring flows through the existing `ServiceHub`:

- `ServiceHub::sys: Arc<Mutex<sysinfo::System>>` (`sysinfo v0.38.4`, single dependency in `Cargo.lock`).
- Zero duplicate `sysinfo::System` instances created in UI widgets or server cards.
- Zero per-server background polling timers.

## New `ServiceHub` Snapshot Methods (`crates/services/src/hub.rs`)

| Method | Execution | Scope |
|---|---|---|
| `host_and_process_snapshot(targets)` | `tokio::task::spawn_blocking`, single `sys` lock | Refreshes host CPU, host RAM, host uptime, and strictly the targeted PIDs via `ProcessesToUpdate::Some(&pids)` (never scans all OS processes per card). |
| `tracked_process_targets(&self, servers)` | Non-blocking lookup | Builds `(server_id, pid, install_path)` strictly for tracked local servers from `ProcessManager`. |
| `disk_space_snapshot(server_paths)` | `tokio::task::spawn_blocking` | Queries `sysinfo::Disks::new_with_refreshed_list()` once per 45s poll across unique local install volumes. |

## Process Identity Validation

A PID is associated with a server **only** when all checks pass:

1. The PID is tracked by `ProcessManager` for that exact `server_id`.
2. The process exists during the targeted refresh.
3. Its executable path belongs to the server's `install_path` (via `server_lifecycle::process_belongs_to_install_path`, matching canonicalized directory boundaries and rejecting sibling prefixes).
4. Its executable/process name contains `"palserver"` (case-insensitive), protecting against PID reuse.

Unverified PIDs report `None` metrics rather than attributing another process's CPU/RAM to a game server.

## Sampling Cadence & Visibility Policy

| Source | Interval | Active Condition |
|---|---|---|
| Host CPU/RAM & tracked processes | `2s` (`HOST_POLL_INTERVAL`) | `shell_active && current_route == Route::Dashboard && !hidden_to_tray && !minimized && hub.is_some()` |
| Server inventory reconciliation | `5s` (`RECONCILE_INTERVAL`) | Same as above (also triggered once after lifecycle actions finish) |
| Install volume free disk space | `45s` (`DISK_POLL_INTERVAL`) | Same as above (skipped when all servers are remote) |

When the user navigates to another route (`Servers`, `Help`, `About`, etc.), minimizes the window, or hides to tray, `dashboard_active` becomes `false` and **all three Dashboard timers are dropped immediately** from `subscriptions()`. Returning to `Route::Dashboard` or restoring from tray schedules a single coalesced immediate refresh via `schedule_immediate_refresh`.

## Concurrency & Stale-Result Protection

`RefreshGuard` (`apps/desktop/src/dashboard/state.rs`) assigns monotonically increasing `request_id: u64` per monitoring source and enforces **at most one in-flight request per source**. Duplicate ticks while a scan is running are skipped rather than queued, and responses carrying mismatched IDs are discarded.

## Remote Server Limitations

Remote Palworld servers (`is_remote == true`) cannot be measured by host `sysinfo` scans. The Dashboard displays:

- Status from persisted database / reconciliation state.
- `"Not reported"` for Players, CPU, and Memory when no verified remote source reports them.
- `"Managed remotely"` instead of local Start/Stop/Restart controls.

No local host CPU/RAM metrics are ever misattributed to remote servers.
