# Phase 5 Report — Advanced Dashboard & Real-Time Server Monitoring

**Version:** `2.0.0-alpha.1`  
**Branch:** `feat/native-rust-phase-1`  
**Overall Phase 5 Status:** `PARTIAL` (all authorized code, tests, release build, 30 WGPU screenshots, and isolated host-monitoring smoke checks complete; live managed-`PalServer` process/Stop/Restart tests, elevated release CPU/RSS check, and Linux runtime verification remain unexecuted in this environment).

## Implemented Scope (Subphases 5.1–5.18)

1. **Architecture & Shell Integration (`5.1`, `5.2`):** Created `apps/desktop/src/dashboard/` and `apps/desktop/src/views/dashboard/`. Replaced `dashboard_view` in `apps/desktop/src/views/shell/workspace.rs::active_route_view`, promoted `Route::Dashboard` to `RouteAvailability::Available`, moved DB journal/FK/startup-init/popout diagnostics into `About`, and wired `DashboardRefresh`, `DashboardPreferences`, and honestly disabled `CreateServerPending` (Phase 6) onto `DASHBOARD_ACTIONS`. Restored `CycleAppearance` / `OpenBackgroundMenu` on `SETTINGS_ACTIONS`.
2. **Overview Statistics (`5.3`):** Four aligned `112px` cards (`Total Servers`, `Running Servers`, `Online Players`, `Active Operations`). Unreported player counts stay `—` (never `0`), transitional states stay separate from confirmed `Online`, and partial reporting coverage is shown explicitly.
3. **Real-Time Monitoring & Accuracy (`5.4`):** Added `ServiceHub::host_and_process_snapshot`, `tracked_process_targets`, and `disk_space_snapshot` reusing `ServiceHub::sys` (`sysinfo v0.38.4`). Single lock, targeted PID refresh (`ProcessesToUpdate::Some`), executable path + `"palserver"` identity validation, MiB/IEC unit accuracy, wildcard bind address guard (`0.0.0.0` / `::`), single-in-flight `RefreshGuard`, and automatic pause when hidden, minimized, or off `Route::Dashboard`.
4. **Interactive Charts (`5.5`):** Added `psm_ui::components::data::area_line_chart` with hover crosshair inspection, translucent fill, `1m` / `5m` / `15m` windows, bounded `450`-sample history, `NaN`/`Inf` rejection, explicit `None` sleep/outage gaps, and zero fabricated backfill.
5. **Server Cards, Grid & Paginated List (`5.6`, `5.7`):** Added deterministic cached local banner artwork (`cached_server_card_artwork`, 5 banners max, cropped `0.22` top), high-contrast pill backing over banners, `Online`/`Offline`/`Starting`/`Updating`/`Crashed`/etc. badges, 2×2 verified stats, safe copyable game address (`rsplit_once(':')`), responsive 1–4 col grid (cap 48), and paginated list (`25` rows/page).
6. **Search, Filters, Sort & Quick Actions (`5.8`, `5.9`):** Case-insensitive Unicode-safe search over non-sensitive fields only (never passwords), status/locality/favorite filter chips, stable unknown-last sorting, `PendingActionTracker` guarding duplicate/conflicting/remote/installing operations, confirmed graceful Stop/Restart dialogs with player-disconnect warning, Start, single-server refresh, and Open folder. Zero destructive wipe/delete/force-kill actions on the Dashboard.
7. **Health, Activity, Operations & Preferences (`5.10`–`5.14`):** Observational `HealthTracker` (30s sustained `>90%` CPU/RAM with `<80%` recovery, `8/10 GiB` disk hysteresis, deduplication, stale suppression, `EventBus` emission). Bounded `10`-entry `ActivityTimeline` with secret redaction. Active install (determinate when verified) and backup/lifecycle (indeterminate) operation summaries. Validated SQLite `DashboardPreferences` (`DASHBOARD_*` settings keys) debounced and flushed on clean shutdown. Honest empty, `"No matching servers"`, skeleton loading, and retry error states.
8. **Isolated Preview & Visual Audit (`5.16`, `5.17`):** Added `--features dashboard-preview -- --dashboard-preview [--scenario <name>] [--capture-screenshots docs/screenshots/phase-05]`. Captured and visually inspected all **30** native Windows WGPU screenshots under `docs/screenshots/phase-05/`. Fixed status-pill contrast over Palworld artwork (especially visible on `23-remote-server.png`, `15-server-filters.png`, and `28-light-theme.png`), recaptured all 30 shots, and re-verified affected PNGs.
9. **Documentation & Handoff (`5.18`):** Added `DASHBOARD RULE 01`–`20` to `AGENTS.md`; created `DASHBOARD.md`, `DASHBOARD_COMPONENTS.md`, `SERVER_MONITORING.md`, `METRICS_ACCURACY.md`, `SERVER_HEALTH.md`, `DASHBOARD_PERFORMANCE.md`, `PHASE_05_REPORT.md`, and `PHASE_06_HANDOFF.md`; updated `NAVIGATION.md`, `FEATURE_PARITY.md`, `COMMAND_MAPPING.md`, `EVENT_MAPPING.md`, and `PHASE_STATUS.md`.

## Verification Matrix

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy --workspace --all-targets -j 2 -- -D warnings` | PASS (`0` warnings) |
| `cargo clippy -p psm-desktop --all-targets --all-features -j 2 -- -D warnings` | PASS (`0` warnings) |
| `cargo test --workspace -j 2` | PASS (`201` passed, `0` failed: `psm-core` 8, `psm-database` 24, `psm-desktop` 63, `psm-platform` 12, `psm-services` 63 + 3 `hub_lifecycle`, `psm-theme` 7, `psm-ui` 21). *Note: an earlier run hit 1 transient OS ephemeral-port race in pre-existing `network::tests::test_find_available_port_returns_the_start_port_when_free`; passed cleanly on rerun.* |
| Feature test runs | PASS (`ui-gallery` 64/64, `startup-preview` 64/64, `shell-preview` 64/64, `dashboard-preview` 65/65, `--all-features` 68/68) |
| `cargo tree --workspace -e normal,build` | PASS (single `wgpu v27.0.1`, single `winit v0.30.13`, single `sysinfo v0.38.4`; zero `tauri`/`wry`/`webview2`/`tao`) |
| `cargo build --release -p psm-desktop -j 2` | PASS (`43,031,552` bytes / `41.04 MiB`, `9m 02s`) |
| 30 native WGPU screenshots (`docs/screenshots/phase-05/`) | PASS (`30/30` saved & inspected; badge contrast fix applied & verified) |
| Isolated Windows debug smoke (`--safe-mode`) | PASS (`DB_CREATED=True`, `RSS=301.8 MB`, `CLOSE_MSG=True`, `EXITED=True`) |
| Isolated Windows debug smoke (normal mode) | PASS (`DB_CREATED=True`, `Native system tray initialized`, scheduler start/stop, flat `RSS 325.02 -> 325.03 MB`, steady debug CPU `0.1062–0.1797 s/s`, `EXITED=True`) |

## Remaining Honest Limitations

- Live managed-`PalServer` process telemetry, Stop/Restart lifecycle execution, and remote REST/RCON player reporting were **not** exercised against real running game servers (only isolated unit tests and `dashboard-preview` fixtures).
- Release `.exe` runtime CPU/RSS was not auto-launched due to Windows `requireAdministrator` manifest (would trigger UAC).
- Hidden-to-tray timer pause is verified statically and by unit/state logic (`dashboard_active` drops all 3 polling subscriptions when `HiddenToTray`, `Minimized`, or off `Route::Dashboard`), not via live interactive tray-click automation.
- Existing platform limitations preserved: `windows_snap_layouts_verified: false`, no AccessKit screen-reader tree in Iced `0.14.0`, and no live Linux runtime verification.
- Pre-existing `src-tauri/` untracked directory from `main` left untouched. No commits or pushes performed.
