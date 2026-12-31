# Installation Pipeline & Child Supervision (Phase 7)

## Lifecycle State Machine (`installation_engine/types.rs`)
`Created` → `Queued` → `Preflight` → `Preparing` → `StartingSteamCmd` → `Connecting` → `RetrievingManifest` → `Allocating` → `Downloading` → `Verifying` → `Finalizing` → `Completed` (or terminal `Failed` / `Cancelled` / `Interrupted`).
- Terminal states cannot regress (e.g., `Completed -> Downloading` and `Cancelled -> Completed` are rejected).
- `Cancelling` transitions only to `Cancelled`, `Completed`, or `Failed`.
- Every execution receives a monotonic `attempt_id` distinct from `server_id` and OS PID.

## Owned Process Supervision (`installation_engine/runner.rs`)
- Spawns via `tokio::process::Command` with `CREATE_NO_WINDOW` (`0x0800_0000`) on Windows and `Stdio::null()` stdin.
- Drains `stdout` and `stderr` **concurrently** over a bounded `mpsc::channel(128)` splitting `\r` and `\n` with lossy UTF-8 decoding and `MAX_LINE_BYTES = 4096`.
- Enforces stall timeout (`600s` silence) and clean cancellation (`child.start_kill()` + bounded `5s` wait + `2s` stream flush).
- **Removed legacy hazards:** No longer scans/kills unrelated OS `steamcmd.exe` processes and no longer deletes `steamapps/downloading` between attempts.
