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

## Permanent Native Rust UI Rules (Phase 2)

- **UI RULE 01:** All frontend implementation must remain native Rust.
- **UI RULE 02:** Use the existing Iced 0.14 architecture; verify APIs against the installed version; never introduce another desktop UI framework.
- **UI RULE 03:** Use the existing WGPU integration; avoid duplicate WGPU or Winit versions.
- **UI RULE 04:** Never introduce Tauri, React, HTML/CSS rendering, JS/TS, Electron, Chromium, WebView, Node-based frontend tooling, or browser animation libraries.
- **UI RULE 05:** Every visual component must use centralized design tokens.
- **UI RULE 06:** Do not scatter hardcoded colors, spacing, typography, or animation durations throughout views.
- **UI RULE 07:** All reusable components belong in `psm-ui`; all centralized appearance tokens belong in `psm-theme`.
- **UI RULE 08:** `psm-ui` must remain independent of database access, server management services, and OS operations.
- **UI RULE 09:** All UI components communicate through typed Rust messages.
- **UI RULE 10:** Do not place long-running operations inside view functions.
- **UI RULE 11:** Avoid allocating large collections during redraws.
- **UI RULE 12:** Do not introduce a permanent animation loop.
- **UI RULE 13:** Only request animation frames while an animation is active.
- **UI RULE 14:** Every interactive component must define applicable states: Normal, Hovered, Pressed, Focused, Selected, Disabled, Loading, Error.
- **UI RULE 15:** Every interactive component must support appropriate keyboard interaction.
- **UI RULE 16:** All icons and fonts must be available locally.
- **UI RULE 17:** Do not use emoji as application interface icons.
- **UI RULE 18:** Do not use excessively rounded rectangles for every element.
- **UI RULE 19:** Do not use gradients everywhere.
- **UI RULE 20:** Do not use decorative effects that reduce text readability.
- **UI RULE 21:** Do not create repetitive nested cards without meaningful visual hierarchy.
- **UI RULE 22:** Never display fictional production data; development fixtures remain isolated to tests and `ui-gallery`.
- **UI RULE 23:** Respect reduced-motion preferences.
- **UI RULE 24:** Support high-DPI rendering and responsive layouts.
- **UI RULE 25:** Every new reusable component must have documented usage and meaningful verification.

## Permanent Startup Rules (Phase 3)

- **STARTUP RULE 01:** Never add artificial production startup delays.
- **STARTUP RULE 02:** Startup indicators must represent real application progress.
- **STARTUP RULE 03:** Never show a fabricated percentage.
- **STARTUP RULE 04:** Never open the production database from a development preview.
- **STARTUP RULE 05:** Never recreate the service hub during visual window transitions.
- **STARTUP RULE 06:** Never create duplicate scheduler or monitoring workers.
- **STARTUP RULE 07:** Never initialize optional network integrations on the critical startup path without a documented requirement.
- **STARTUP RULE 08:** Never discard user data during startup recovery.
- **STARTUP RULE 09:** Never replace a corrupted database automatically.
- **STARTUP RULE 10:** Every initialization attempt must have safe cleanup behavior.
- **STARTUP RULE 11:** Splash animations must cease after handoff.
- **STARTUP RULE 12:** The main window must remain responsive during deferred work.
- **STARTUP RULE 13:** Safe mode must preserve existing production settings.
- **STARTUP RULE 14:** Development preview behavior must remain isolated from normal production launch.
- **STARTUP RULE 15:** Every subsequent phase must preserve verified startup behavior.
