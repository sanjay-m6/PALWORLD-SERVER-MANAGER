# Installation Queue & Concurrency (Phase 7)

Module: `crates/services/src/installation_manager.rs`.

## Concurrency Policy
- Single active SteamCMD writer across the shared installation manager (`active_count() > 0` serializes waiting FIFO tasks).
- Duplicate rejection checks **both** active and queued jobs by `server_id` **and** component-aware physical path overlap (`paths_overlap`).
- Remote server registrations (`is_remote = true`) are rejected immediately.

## Queue Management
- Supports enqueueing, removing waiting tasks, moving waiting tasks up/down, and honest waiting-reason labels (`Waiting for active SteamCMD writer`, `Waiting for directory lock to clear`).
- Preflight validation is **re-executed** against committed SQLite server state immediately when a queued job pops to execute.
- Unsupported byte-level Pause/Resume controls are intentionally omitted; stopping and retrying is labeled honestly as **Cancel** and **Retry**.
