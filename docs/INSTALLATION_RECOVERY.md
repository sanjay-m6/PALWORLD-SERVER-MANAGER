# Cancellation & Interrupted Installation Recovery (Phase 7)

## Clean Cancellation
1. User confirms `"Cancel active installation?"` (solid `a = 1.0` modal).
2. Job transitions to `Cancelling` (`can_cancel = false`) preventing duplicate clicks.
3. Signals only the owned child's `oneshot` cancel channel (`child.start_kill()`).
4. Waits for confirmed process exit (`5s` deadline) and pipe flush (`2s`).
5. Preserves partial downloads, saved worlds, and configuration files untouched.
6. Records `cancelled` in `installation_history` and emits `AppEvent::InstallationCancelled`.

## Retry Semantics
- Always creates a new monotonic `attempt_id` and fresh `TransferTracker` + `oneshot` cancel channel.
- Re-runs full preflight validation against current DB state, disk space, SteamCMD discovery, and running game process checks.

## Interrupted Recovery
- Periodic checkpoints persist lightweight metadata in `installation_recovery` (`logs = ""`, never storing full console streams in SQLite).
- On restart/refresh, incomplete rows with `is_installing = 1` surface inside the warning recovery strip (`recovery_strip`) without blindly trusting stale OS PIDs or deleting partial files.
- Users can retry safely or explicitly confirm dismissing the stale SQLite checkpoint.
