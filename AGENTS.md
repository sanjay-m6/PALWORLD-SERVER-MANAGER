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

## Permanent Application Shell Rules (Phase 4)

- **SHELL RULE 01:** All future feature screens must render inside the established application shell.
- **SHELL RULE 02:** Never recreate the title bar, sidebar, or status bar inside individual feature screens.
- **SHELL RULE 03:** Use centralized typed routing (`apps/desktop/src/navigation.rs`).
- **SHELL RULE 04:** Every new page must register its route, title, navigation metadata, and availability.
- **SHELL RULE 05:** Every new page must use the existing Phase 2 design system.
- **SHELL RULE 06:** Never introduce hardcoded unrelated visual styling.
- **SHELL RULE 07:** Every application action must use real typed application state.
- **SHELL RULE 08:** Never recreate `ServiceHub` during page navigation.
- **SHELL RULE 09:** Never restart background services merely because a page becomes visible.
- **SHELL RULE 10:** Never terminate managed `PalServer` processes because the main window was closed.
- **SHELL RULE 11:** Never hide the application without a verified recovery path.
- **SHELL RULE 12:** Preserve keyboard navigation and focus ownership.
- **SHELL RULE 13:** Keep shell overlays centralized (`views/shell/overlays.rs`, `command_palette.rs`, `notification_center.rs`).
- **SHELL RULE 14:** Do not create independent frame loops for future pages.
- **SHELL RULE 15:** Future pages must preserve minimum supported window dimensions (`1024×640`).
- **SHELL RULE 16:** Future changes must preserve Phase 3 startup behavior.
- **SHELL RULE 17:** Preserve normal application operation when glass effects or system tray capabilities are unavailable.
- **SHELL RULE 18:** Production application state must never contain preview data.
- **SHELL RULE 19:** Window geometry must always be recoverable and accessible.
- **SHELL RULE 20:** Do not mark a platform-specific integration complete without appropriate evidence.

## Permanent Dashboard & Monitoring Rules (Phase 5)

- **DASHBOARD RULE 01:** Use the established production application shell.
- **DASHBOARD RULE 02:** All production metrics must originate from real supported measurement sources.
- **DASHBOARD RULE 03:** Unknown values must not be represented as zero.
- **DASHBOARD RULE 04:** Never create duplicate `sysinfo` scanners.
- **DASHBOARD RULE 05:** Never perform synchronous monitoring on the UI thread.
- **DASHBOARD RULE 06:** Never create one polling timer per server card.
- **DASHBOARD RULE 07:** Dashboard-specific monitoring must pause when hidden or on another route.
- **DASHBOARD RULE 08:** Historical samples must remain bounded.
- **DASHBOARD RULE 09:** Every sample must have a meaningful timestamp.
- **DASHBOARD RULE 10:** Do not invent chart history.
- **DASHBOARD RULE 11:** Use stable server identifiers for every operation.
- **DASHBOARD RULE 12:** Prevent conflicting lifecycle operations.
- **DASHBOARD RULE 13:** Never implement direct game process manipulation inside UI components.
- **DASHBOARD RULE 14:** Do not automatically trim process memory or terminate game servers based on chart readings.
- **DASHBOARD RULE 15:** Publish operational alerts through the established `EventBus`.
- **DASHBOARD RULE 16:** Avoid duplicate notifications.
- **DASHBOARD RULE 17:** Do not expose credentials or sensitive server configuration.
- **DASHBOARD RULE 18:** Preserve pending service operations across navigation.
- **DASHBOARD RULE 19:** Production rendering must never consume development fixtures.
- **DASHBOARD RULE 20:** All future dashboard widgets must follow the existing design system and performance requirements.

## Permanent Server Creation & Import Rules (Phase 6)

- **WIZARD RULE 01:** Use the existing Phase 4 application shell (`Route::CreateServer`); never create a second window, title bar, sidebar, or status bar.
- **WIZARD RULE 02:** Keep `CreateLocal`, `ImportExisting`, and `RegisterRemote` unified in `apps/desktop/src/server_wizard/` with mode-derived step sequences.
- **WIZARD RULE 03:** Existing server import (`server_import::detect_and_parse_installation`) must remain strictly read-only with respect to files, INI configs, saved worlds, and Steam manifests.
- **WIZARD RULE 04:** Server registration (`server_registration::register_server_db_only`) must remain strictly DB-only inside an `IMMEDIATE` SQLite transaction with parameterized SQL and no `INSERT OR REPLACE`.
- **WIZARD RULE 05:** Never download SteamCMD, install Palworld, modify firewall rules, edit OS startup entries, or launch `PalServer` during registration.
- **WIZARD RULE 06:** Always keep `AppState::servers` as the single source of truth; synchronize via `server_service::get_servers` (or recoverable merge warning) and trigger `dashboard::update::schedule_immediate_refresh(state, true, now)`.
- **WIZARD RULE 07:** Emit exactly one non-sensitive `AppEvent` (`ServerRegistered`, `ServerImported`, or `RemoteServerRegistered`) strictly after the SQLite transaction commits.
- **WIZARD RULE 08:** Never expose `admin_password`, `server_password`, or tokens in `SanitizedDraftSnapshot`, logs, events, review summaries, diagnostics, or screenshots.
- **WIZARD RULE 09:** Never invent default passwords (such as `"admin"`) for missing or malformed imported configurations.
- **WIZARD RULE 10:** Separate display names (full Unicode including Tamil) from filesystem-safe directory names; never mutate valid user display names to build paths.
- **WIZARD RULE 11:** Use `Path`/`PathBuf`, normalized canonicalization, and component-aware path overlap checks rather than raw string prefix comparisons.
- **WIZARD RULE 12:** Never create directories or write probe files during directory validation; label filesystem permissions accurately when uncertain.
- **WIZARD RULE 13:** Bound all port allocation scans (`MAX_PORT_SCAN_STEPS = 500`), distinguish UDP vs TCP protocols, and exclude remote servers from local port conflicts.
- **WIZARD RULE 14:** Treat missing Steam `BetaKey` values as unknown rather than assuming a verified branch.
- **WIZARD RULE 15:** Keep wizard validation, directory inspection, import parsing, remote probing, and SQLite writes off the UI thread with attempt-ID stale-result rejection.
- **WIZARD RULE 16:** Never overwrite custom gameplay parameters or discard dirty wizard drafts without explicit user confirmation.
- **WIZARD RULE 17:** Keep floating confirmation overlays filled with solid `a = 1.0` `surface_elevated` backgrounds to prevent WGPU linear-sRGB alpha ghosting.
- **WIZARD RULE 18:** Keep the persistent `68px` wizard footer pinned and reachable at `1024×640` with independent inner scrolling.
- **WIZARD RULE 19:** Isolate preview fixtures behind `--features wizard-preview` and never open production databases from previews or tests.
- **WIZARD RULE 20:** Keep platform limitations (`windows_snap_layouts_verified: false`, Iced `0.14.0` AccessKit, credential encryption at rest) documented honestly.

## Permanent Installation Rules (Phase 7)

- **INSTALLATION RULE 01:** The existing `InstallationManager` owns installation tasks.
- **INSTALLATION RULE 02:** Never create competing SteamCMD execution engines.
- **INSTALLATION RULE 03:** Use stable server identifiers and unique task attempt IDs.
- **INSTALLATION RULE 04:** Never install local files for remote server registrations.
- **INSTALLATION RULE 05:** Never automatically overwrite an existing imported server.
- **INSTALLATION RULE 06:** Never automatically wipe an installation directory.
- **INSTALLATION RULE 07:** Never delete existing worlds or configuration during recovery.
- **INSTALLATION RULE 08:** Pass SteamCMD arguments using native process argument APIs.
- **INSTALLATION RULE 09:** Never concatenate untrusted paths into shell command strings.
- **INSTALLATION RULE 10:** Drain stdout and stderr concurrently.
- **INSTALLATION RULE 11:** Never block the UI thread during installation.
- **INSTALLATION RULE 12:** Keep installation log buffers bounded.
- **INSTALLATION RULE 13:** Do not fabricate transfer progress or ETA.
- **INSTALLATION RULE 14:** Do not report completion based only on 100 percent progress.
- **INSTALLATION RULE 15:** Verify expected installation files before declaring success.
- **INSTALLATION RULE 16:** Prevent conflicting operations on the same installation.
- **INSTALLATION RULE 17:** Preserve operation ownership across navigation.
- **INSTALLATION RULE 18:** Cancellation must target only the owned installation process.
- **INSTALLATION RULE 19:** Do not automatically terminate running game servers.
- **INSTALLATION RULE 20:** Updates and repairs must preserve existing user data.
- **INSTALLATION RULE 21:** SteamCMD validation must be treated as potentially modifying existing files.
- **INSTALLATION RULE 22:** Interrupted operations must be reconciled safely.
- **INSTALLATION RULE 23:** Use the existing `EventBus` for Dashboard synchronization.
- **INSTALLATION RULE 24:** Never expose credentials through installation logs.
- **INSTALLATION RULE 25:** Automated tests must never trigger real downloads or modify production installations.
