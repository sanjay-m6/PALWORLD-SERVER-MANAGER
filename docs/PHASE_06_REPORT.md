# Phase 6 Report — Server Creation & Existing Server Import Wizard

- **Status:** `PARTIAL` (implementation, unit/feature tests, Clippy, 30/30 native WGPU screenshots inspected after polish fixes, and Windows release build complete; interactive OS RFD folder dialog click test, live `PalServer`/SteamCMD install handoff, elevated release runtime test, and Linux runtime test remain unverified)
- **Version:** `2.0.0-alpha.1` (workspace crate versions unchanged)
- **Scope:** Subphases 6.1–6.18 — unified `CreateLocal`, `ImportExisting`, and `RegisterRemote` wizard inside the Phase 4 shell (`Route::CreateServer`), zero Phase 7+ UI implemented.

## 1. Key Deliverables

### Backend & Database
- `crates/core/src/events.rs`: non-sensitive `AppEvent::{ServerRegistered, ServerImported, RemoteServerRegistered}` (no passwords or tokens).
- `crates/core/src/models/{server.rs,mod.rs}`: `InstallationReadiness` and `ServerRegistrationSpec` (legacy `CreateServerRequest` preserved).
- `crates/database/src/{servers.rs,lib.rs}`: `RegistrationDbError` and `Database::register_server_tx` (`TransactionBehavior::Immediate`, parameterized SQL, `INSERT INTO servers` never `INSERT OR REPLACE`, duplicate local path and remote `(LOWER(TRIM(host)), game_port)` checks, local-only cross-column port collision guard, persists `server_install_readiness_{id}` and optional `server_artwork_{id}` in `settings`).
- `crates/services/src/ini_parser.rs`: fixed `parse_palworld_settings` to strip UTF-8 BOM (`\u{FEFF}`) and track `in_quotes` / `\"` escapes so quoted descriptions containing commas parse intact.
- `crates/services/src/directory_validation.rs`: read-only `assess_directory`, `sanitize_directory_name` (Windows reserved names, invalid chars, trailing dots/spaces, Unicode/Tamil, 64-char cap), `normalize_install_path`, component-aware `paths_overlap`/`paths_equal`/`path_comparison_key`, `sysinfo::Disks` free-space lookup without writing probe files or creating folders.
- `crates/services/src/server_import.rs`: read-only `detect_and_parse_installation` (accepts root, executable, config dir, or INI; <=5-level upward walk / 1-level non-symlink child scan capped at 64 entries; reads `appmanifest_2394010.acf` for `buildid`/`BetaKey`; treats missing `BetaKey` as unknown; never invents `"admin"`; tracks `FieldOrigin` and unknown keys).
- `crates/services/src/server_registration.rs`: mockable `PortProbe`/`LocalPortProbe`, `assess_ports`, bounded `suggest_available_ports` (`MAX_PORT_SCAN_STEPS = 500`, remote servers excluded from local collisions), bounded `4s` `test_remote_endpoint`, DB-only `register_server_db_only` emitting exactly one non-sensitive `AppEvent` strictly after commit.

### Desktop Wizard & Shell Wiring
- `apps/desktop/src/server_wizard/{mod,state,message,validation,update}.rs` + `preview/{mod,specs}.rs` (`#[cfg(feature = "wizard-preview")]`).
- `apps/desktop/src/views/server_wizard/{mod,stepper,method,identity,directory,import_views,branch_network,gameplay_security,remote,review,completion}.rs`.
- `apps/desktop/src/navigation.rs`: added `Route::CreateServer`; replaced `ToolbarActionId::CreateServerPending` with enabled `ToolbarActionId::CreateServer` on `Dashboard` and `Servers`.
- `apps/desktop/src/views/dashboard/empty_state.rs`: enabled `"Create Server"` button routed to `Route::CreateServer`.
- `apps/desktop/src/views/shell/{mod,toolbar,overlays,workspace}.rs` and `shell/update.rs`: wired `Route::CreateServer`, skipped outer shell scroll specifically for the wizard so the `68px` footer stays pinned and reachable at `1024×640`, and intercepted dirty navigation with the solid (`a = 1.0`) `"Discard server setup?"` confirmation overlay (also dismissible via `Escape`).
- `apps/desktop/src/dashboard/activity.rs` & `shell/notifications.rs`: consume `ServerRegistered`, `ServerImported`, and `RemoteServerRegistered`.

## 2. Legacy Issues Discovered & Fixed
1. `ini_parser::parse_palworld_settings` previously split on commas inside quoted strings; fixed in place (`test_config_to_map_does_not_escape_embedded_quotes_known_bug` remains green).
2. Legacy `server_service::create_server` wrote INI files via `ConfigGenerator::write_config` and lacked atomic path/port uniqueness transactions; wizard exclusively uses `register_server_db_only`.
3. Legacy `extended_details::parse_existing_server_config` defaulted missing admin passwords to `"admin"`; Phase 6 import leaves missing passwords as `None` / `false`.
4. Legacy `config_service::allocate_ports` lacked upper-bound guards; Phase 6 bounds scans to `MAX_PORT_SCAN_STEPS = 500`.
5. Host validation unit test caught `bare.parse::<IpAddr>()` accepting `0.0.0.0` before wildcard filtering; fixed with `ip.is_unspecified()`.

## 3. Verification Results
- `cargo fmt --all -- --check`: PASS.
- `cargo clippy --workspace --all-targets -j 2 -- -D warnings`: PASS (`0` warnings, prior full workspace run); `cargo clippy -p psm-services -p psm-desktop --all-targets --all-features -j 2 -- -D warnings`: PASS (`0` warnings, post-polish run).
- `cargo test --workspace -j 2`: **213 passed, 0 failed** (`psm-core` 8, `psm-database` 24, `psm-platform` 12, `psm-theme` 7, `psm-ui` 21 prior run; `psm-services` 71 unit + 3 `hub_lifecycle` and `psm-desktop` 67 re-verified post-polish).
- Feature test runs: `ui-gallery` 68/68, `startup-preview` 68/68, `shell-preview` 68/68, `dashboard-preview` 69/69, `--all-features` 73/73 (prior run); `wizard-preview` **68/68** re-verified post-polish.
- `cargo tree --workspace -e normal,build`: zero new crates added; single `wgpu v27.0.1`, single `winit v0.30.13`, single `sysinfo v0.38.4`, zero `tauri`/`wry`/`webview2`/`tao`.
- Release build: `cargo build --release -p psm-desktop -j 2` finished in `9m 35s`; `target\release\palworld-server-manager.exe` = **`43,374,592` bytes (`41.37 MiB`)** (`+0.33 MiB` vs Phase 5 `41.04 MiB`). `apps/desktop/build.rs` preserves `requireAdministrator` on release and `asInvoker` on debug.

## 4. Visual Verification (30/30 Native WGPU PNGs)
- Location: `docs/screenshots/phase-06/` (`30` PNGs, `10,064,900` bytes / `9.60 MiB`).
- Inspected all `30` captures (`01-setup-method.png` through `30-unicode-and-long-paths.png`) via `read_file` and resolved every visual defect found:
  1. `02-new-server-identity.png`: blank/stale swapchain capture on initial run → added two-stage `200ms` + `550ms` settle delay (`QueueScreenshot`) in `apps/desktop/src/server_wizard/preview/mod.rs`; recaptured cleanly.
  2. `08-import-missing-configuration.png`: fixture hardcoded `LegacyGuild` root → fixed in `preview/specs.rs` to `D:\PreviewServers\NoConfigSrv`; recaptured cleanly.
  3. `10-branch-selection.png`: literal markdown backticks around `public` and `-beta` → removed in `views/server_wizard/branch_network.rs`; recaptured cleanly.
  4. `23-registration-error.png` & `26-compact-1024x640.png`: outer shell `scrollable` pushed the `68px` footer below the viewport fold → skipped outer scroll for `Route::CreateServer` in `views/shell/mod.rs` and made inner stepper/form scroll independently in `views/server_wizard/mod.rs`; recaptured cleanly with `Cancel / Back / Register Server` pinned and reachable at `1024×640`.
  5. Softened raw `"Phase 7"` / `"Phase 9"` / `"Phase 15"` wording in user-facing UI strings (`branch_network.rs`, `directory.rs`, `completion.rs`, `gameplay_security.rs`, `method.rs`, `validation.rs`, `directory_validation.rs`, `specs.rs`) to clean product copy.
- Unicode rendering verified in `30-unicode-and-long-paths.png`: Japanese katakana (`データ`) and Tamil (`தமிழ்`) render crisply with no tofu boxes.
- Floating confirmation overlay (`24-unsaved-changes.png`) uses solid `a = 1.0` `surface_elevated` fill with zero WGPU linear-sRGB ghosting.

## 5. Honest Limitations & Remaining Verification Gaps
- Marked `PARTIAL` (not `COMPLETE`) because the following were not executed live:
  - Interactive click through the native OS RFD folder picker dialog (`rfd`).
  - End-to-end live SteamCMD installation handoff (Phase 7 scope) or live `PalServer` launch/import.
  - Elevated Windows release runtime test (release `.exe` not auto-launched due to `requireAdministrator` manifest).
  - Linux runtime verification.
- Preserved platform/security disclosures:
  - `windows_snap_layouts_verified: false`.
  - Iced `0.14.0` does not expose an AccessKit screen-reader tree.
  - SQLite `servers.admin_password` / `servers.server_password` are not encrypted at rest in `v2.0.0-alpha.1` (disclosed in Security step UI and `docs/WIZARD_SECURITY.md`).

## 6. Documentation Added / Updated
- Added: `SERVER_CREATION.md`, `SERVER_IMPORT.md`, `SERVER_REGISTRATION.md`, `DIRECTORY_VALIDATION.md`, `PORT_ALLOCATION.md`, `CONFIGURATION_PRESETS.md`, `REMOTE_REGISTRATION.md`, `WIZARD_ARCHITECTURE.md`, `WIZARD_SECURITY.md`, `PHASE_06_REPORT.md`, `PHASE_07_HANDOFF.md`.
- Updated: `AGENTS.md` (`WIZARD RULE 01`–`20`), `DATABASE_COMPATIBILITY.md`, `FEATURE_PARITY.md`, `NAVIGATION.md`, `EVENT_MAPPING.md`, `PHASE_STATUS.md`.
