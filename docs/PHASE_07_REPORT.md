# Phase 7 Report — SteamCMD & Advanced Server Installation Manager

- **Status:** `PARTIAL` (implementation, hardened backend/parser/bootstrap/queue/preflight/verification, unit + synthetic child-process + stress + all feature tests, Clippy, 35/35 native WGPU screenshots inspected after polish fixes, and Windows release build complete; real network SteamCMD download, real Palworld Dedicated Server install, live Windows memory profiling under multi-GB transfer, interactive OS RFD click test, elevated release runtime test, and Linux runtime test remain unverified)
- **Version:** `2.0.0-alpha.1` (workspace crate versions unchanged; zero new external crates added)
- **Scope:** Subphases 7.1–7.18 — zero Phase 8+ server overview/lifecycle workspace code written.

## 1. Repository Baseline & Audit Findings Fixed
Legacy hazards audited and resolved without breaking existing callers:
1. **`installation_manager.rs`:**
   - Removed dangerous global `kill steamcmd.exe` OS scan (now cancels **only** the owned child process).
   - Removed deleting `steamapps/downloading` between retries.
   - Removed hardcoded `"public"` / `"v1.0.0"` in `installation_history` (records actual branch, `buildid`, duration, bytes, and redacted summary).
   - Removed `.perms_check.tmp` probe file write in `run_diagnostics` and hardcoded `firewall_status: "configured"`.
   - Hoisted all regexes into `steamcmd_engine::parser` (`OnceLock<Regex>`).
   - Replaced unbounded `st.log.push_str(...)` with per-task `BoundedConsoleBuffer` (`3,000` lines AND `1.5 MiB` bytes).
   - Added centralized FIFO queue, single active SteamCMD writer, component-aware physical path overlap guard, independent evidence-based `verify_installation`, readiness protection (`existing_detected` provenance preserved), and typed `AppEvent` emissions directly on `EventBus`.
2. **`steamcmd.rs`:**
   - Replaced unsafe `archive.extract(&target_dir)` with staged, traversal-safe `steamcmd_engine::bootstrap::install_steamcmd_safe` (HTTPS-only, zip-slip/symlink/hardlink/size/entry-count guards, staging cleanup).
   - Added `discover(...)` and `install_with_progress(...)`; existing `ensure_available` and 8 legacy unit tests remain intact.
3. **`update_manager.rs`:**
   - Replaced per-check `Regex::new` with `steamcmd_engine::parser::parse_manifest_build_id`.
   - Added `is_remote` guard inside `run_update`.

## 2. Files Created & Modified
- **New backend (`crates/services/src/`):**
  - `steamcmd_engine/{mod,detection,arguments,parser,bootstrap}.rs`
  - `installation_engine/{mod,types,buffer,metrics,preflight,verification,runner}.rs`
- **Modified backend:** `crates/services/src/{lib,steamcmd,installation_manager,update_manager}.rs`.
- **New desktop (`apps/desktop/src/`):**
  - `installations/{mod,state,message,update}.rs` + `preview/{mod,specs}.rs` (`#[cfg(feature = "installation-preview")]`)
  - `views/installations/{mod,active_card,console,transfer_chart,steamcmd_setup,preflight_diagnostics,queue_history}.rs`
- **Modified desktop:** `apps/desktop/Cargo.toml` (`installation-preview = []`), `main.rs`, `message.rs`, `state.rs`, `navigation.rs` (`Route::Installations` → `Available`, `ToolbarActionId::{InstallRefresh, InstallSteamCmdSetup, InstallRunDiagnostics}`), `app.rs` (active-install exit guard & subscriptions), `subscriptions.rs`, `dashboard/activity.rs`, `shell/{notifications,update}.rs`, `views/mod.rs`, `views/server_wizard/completion.rs` (enabled `"Continue to Installation"` handoff), `views/shell/{mod,toolbar,workspace,overlays}.rs`.

## 3. Verification Matrix
- **Formatting:** `cargo fmt --all -- --check` — PASS.
- **Clippy:** `cargo clippy --workspace --all-targets -j 2 -- -D warnings` — PASS (`0` warnings); `cargo clippy -p psm-desktop --all-targets --all-features -j 2 -- -D warnings` — PASS (`0` warnings, re-verified post-polish).
- **Workspace Tests (`cargo test --workspace -j 2`):** **`226` passed, `0` failed**:
  - `psm-core`: 8
  - `psm-database`: 24 (`0` lib + `24` compat)
  - `psm-desktop`: 67 (re-verified post-polish)
  - `psm-platform`: 12
  - `psm-services`: 84 unit + 3 `hub_lifecycle` (+13 new Phase 7 tests including synthetic child-process concurrent stdout/stderr + kill cancellation, zip-slip/symlink/size adversarial tests, parser redaction/bounds, preflight guards, bounded 1000-line/12 KiB buffer stress test, transfer rate reset/sleep handling, verification rejection of empty dir/bad exit/contradictory fatal error)
  - `psm-theme`: 7
  - `psm-ui`: 21
- **Feature Test Matrix:**
  - `ui-gallery`: `68/68`
  - `startup-preview`: `68/68`
  - `shell-preview`: `68/68`
  - `dashboard-preview`: `69/69`
  - `wizard-preview`: `68/68`
  - `installation-preview`: `68/68` (re-verified post-polish)
  - `--all-features`: `74/74`
- **Dependencies (`cargo tree --workspace -e normal,build`):** single `wgpu v27.0.1`, single `winit v0.30.13`, single `sysinfo v0.38.4`, zero `tauri`/`wry`/`webview2-com`/`tao`, zero new crates added.
- **Release build:** `cargo build --release -p psm-desktop -j 2` completed in `9m 08s`; `target/release/palworld-server-manager.exe` = **`43,648,512` bytes (`41.63 MiB`)** (`+0.26 MiB` vs Phase 6 `41.37 MiB`). `apps/desktop/build.rs` preserves `requireAdministrator` on release and `asInvoker` on debug.

## 4. Visual Verification (35/35 Native WGPU PNGs)
- Location: `docs/screenshots/phase-07/` (`35` PNGs, `11,254,773` bytes / `10.73 MiB`).
- Inspected all 35 captures (`01-installations-overview.png` through `35-safe-mode.png`) and resolved 5 visual defects found:
  1. `18-installation-success.png`: `styled_bar` collapsed at `100%` due to `Length::FillPortion(0)` → fixed in `views/installations/active_card.rs`; recaptured with full crisp green `100.0%` bar.
  2. `05-installation-preflight.png`: `Disk Space` row clipped inside fixed `210px` box → wrapped body in `scrollable` in `views/installations/preflight_diagnostics.rs`; recaptured cleanly.
  3. `10`–`12`, `25`, `32`–`35`: Y-axis chart suffix said `MB/s` while header said `MiB/s` → aligned to `MiB/s` in `views/installations/transfer_chart.rs`; fixed `UpdateInProgress` fixture path to `D:\PreviewServers\LegacyGuild` in `installations/preview/specs.rs`.
  4. `08-installation-preparing.png`: `Preparing` lit stage `2 Connect` → adjusted `stage_rank` in `active_card.rs` so `Preparing` stays on stage `1`.
  5. `03-steamcmd-detected.png`: hid redundant primary `Install SteamCMD` button when SteamCMD is already usable in `views/installations/steamcmd_setup.rs`.
- Re-verified `03`, `05`, `08`, `10`, `18`, `25`, `33` visually after recapture — zero clipping, zero ghosting on solid `a = 1.0` modals (`20`, `26`).

## 5. Honest Verification Boundaries & Limitations (`PARTIAL`)
- **Verified:** implementation, static analysis, synthetic unit/child-process/archive-safety/buffer-stress tests, all feature combinations, 35/35 isolated native WGPU PNGs, Windows release compilation.
- **NOT verified live (intentionally kept safe in Phase 7):**
  - Real HTTPS download of `steamcmd.zip` from Valve CDN.
  - Real SteamCMD App ID `2394010` Palworld Dedicated Server download/update/repair.
  - Multi-GB real transfer speed/memory profiling.
  - Interactive OS RFD `Browse Existing` dialog click test.
  - Elevated Windows release runtime execution (not auto-launched due to `requireAdministrator` manifest).
  - Linux runtime execution and distro package-manager SteamCMD workflow.
- **Preserved disclosures:** `windows_snap_layouts_verified: false`, Iced `0.14.0` AccessKit gap, SQLite plaintext passwords (`v2.0.0-alpha.1`), and lack of detached Valve checksum for SteamCMD installer archives.
- **Official references verified:** Palworld Dedicated Server Steam App ID `2394010` (`+login anonymous`), `https://steamcdn-a.akamaihd.net/client/installer/steamcmd.zip` (Windows), `steamcmd_linux.tar.gz` (Linux).

## 6. Documentation Delivered
- Added: `INSTALLATION_MANAGER.md`, `STEAMCMD_INTEGRATION.md`, `INSTALLATION_PIPELINE.md`, `INSTALLATION_QUEUE.md`, `INSTALLATION_PROGRESS.md`, `INSTALLATION_RECOVERY.md`, `INSTALLATION_VERIFICATION.md`, `SERVER_UPDATES.md`, `INSTALLATION_DIAGNOSTICS.md`, `INSTALLATION_PERFORMANCE.md`, `PHASE_07_REPORT.md`, `PHASE_08_HANDOFF.md`.
- Updated: `AGENTS.md` (`INSTALLATION RULE 01`–`25`), `DATABASE_COMPATIBILITY.md`, `EVENT_MAPPING.md`, `NAVIGATION.md`, `FEATURE_PARITY.md`, `PHASE_STATUS.md`.
