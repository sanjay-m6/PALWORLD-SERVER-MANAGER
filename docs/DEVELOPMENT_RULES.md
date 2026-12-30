# Development Rules & Engineering Standards

This document expands on the 30 permanent rules in `AGENTS.md`.

## Module Size & Responsibility
- Target focused modules around 150–400 lines. Review any file approaching 400–500 lines and split by cohesive responsibility when practical.
- Avoid monoliths such as the legacy `src-tauri/src/commands/system.rs` (2,701 lines) or `ServerDetail.tsx` (156 KB).
- In Phase 1, `system.rs` is decomposed into `mods_local.rs`, `mods_online.rs`, `mods_workshop.rs`, `mods_compat.rs`, `extended_details.rs`, and `settings_service.rs`.

## Error Handling & Redaction
- Use `thiserror` (`psm_core::error::AppError`) for structured domain errors.
- Avoid `unwrap()`, `expect()`, `panic!()`, `todo!()`, and `unimplemented!()` in production code paths (acceptable in unit tests only where failure should fail the test immediately).
- Never log Discord bot tokens, webhook URLs containing secrets, RCON passwords, API keys, admin/server passwords, or authorization headers. Route suspect strings through `psm_core::redact`.
- Never swallow database initialization errors by renaming, deleting, or recreating a user's database.

## Concurrency & Locks
- Keep synchronous lock critical sections short and purely in-memory.
- Never hold a `std::sync::MutexGuard` across `.await`.
- Offload blocking disk, archive, process-scan, or SQLite calls with `tokio::task::spawn_blocking`.
- Use bounded channels and bounded buffers (e.g., log ring buffers capped at 500–2,000 lines per server).
- Never start duplicate polling workers per widget/server; subscribe to centralized `SystemMonitor` snapshots.

## Platform Safety
- Isolate `unsafe` platform calls (e.g., Win32 `MessageBoxW`, Unix `libc::kill`) inside small documented wrappers with `// SAFETY:` comments.
- Never invoke real Windows registry mutations, firewall `netsh` edits, SteamCMD downloads, or Discord API sends inside automated tests.

## Honesty & Verification
- Every UI state (`loading`, `empty`, `error`, `disabled`, `success`) must reflect real backend state.
- Do not fabricate metrics, server entries, installation progress, benchmark numbers, or unexecuted test results.
- Mark unimplemented future phases transparently (`Pending Phase N`).
- Run `cargo fmt`, `cargo check`, `cargo clippy -- -D warnings`, `cargo test`, and `cargo build --release -p psm-desktop` before declaring a phase complete.
