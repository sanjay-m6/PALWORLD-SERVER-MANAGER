# Palworld Server Manager — Agent & Engineering Rules

> **MANDATORY:** Before making any modification to this repository, read this file (`AGENTS.md`) and `docs/PHASE_STATUS.md`. Check `docs/ARCHITECTURE.md` and `docs/COMMAND_MAPPING.md` when touching backend services, events, or UI routes.

## Legacy Reference

- Legacy v1.11.0 (Tauri 2 + React 19 + TypeScript) is preserved in Git at tag `v1.11.0` (commit `800c7fe08f7c0879046884940c83729db96ba2cc`).
- Native Rust rework uses Cargo workspace version `2.0.0-alpha.1` (Iced 0.14 + WGPU).

## Permanent Development Rules

- **RULE 01:** All production frontend code must use native Rust.
- **RULE 02:** Never reintroduce Tauri, React, WebView or browser-based UI.
- **RULE 03:** Read the current phase documentation before implementing work.
- **RULE 04:** Preserve existing functionality unless explicitly approved for removal.
- **RULE 05:** Preserve user databases, installed servers and configuration.
- **RULE 06:** Never block the UI thread with operational work.
- **RULE 07:** Use typed Rust methods and events.
- **RULE 08:** Keep UI, business logic, database and platform code separate.
- **RULE 09:** Use centralized design tokens.
- **RULE 10:** Create reusable UI components.
- **RULE 11:** Avoid oversized files and unrelated responsibilities. Prefer small focused modules. Review files approaching 400 to 500 lines and split them when responsibilities can be separated meaningfully.
- **RULE 12:** Do not create duplicate implementations of the same service.
- **RULE 13:** All runtime assets must be locally available.
- **RULE 14:** Do not hardcode demonstration data in production interfaces.
- **RULE 15:** All loading, empty, error, disabled and success states must be represented honestly.
- **RULE 16:** Every new feature must include meaningful verification.
- **RULE 17:** Do not disable existing checks to hide failures.
- **RULE 18:** Avoid unnecessary unsafe Rust. Isolate unavoidable platform-specific unsafe operations and document safety requirements.
- **RULE 19:** Do not log sensitive information.
- **RULE 20:** Avoid unbounded channels, buffers and background workers.
- **RULE 21:** Do not hold blocking locks across asynchronous waits.
- **RULE 22:** Respect cancellation and graceful shutdown.
- **RULE 23:** Preserve keyboard navigation and accessibility.
- **RULE 24:** Maintain responsive layouts and high-DPI support.
- **RULE 25:** Do not perform unrelated refactoring during a phase.
- **RULE 26:** Update architecture, feature parity and phase documentation after meaningful changes.
- **RULE 27:** Do not mark a phase complete based on assumptions.
- **RULE 28:** Do not perform remote Git writes or releases without explicit authorization.
- **RULE 29:** Record unresolved issues with exact file locations.
- **RULE 30:** Complete the authorized phase before starting the next phase.

## Standard Verification Commands

```bash
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release -p psm-desktop
```

## Safety Rules for Automated Tests

- Never touch a user's real `palworld_manager.db` or live Palworld server installation in tests.
- Never trigger real Windows startup registry writes, firewall edits, UAC elevation, SteamCMD downloads, or Discord messages during automated tests.
- Always use `tempfile::tempdir()` and synthetic fixtures.
