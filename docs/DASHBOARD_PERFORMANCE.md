# Dashboard Performance & Verification Results (Phase 5)

## Architectural Performance Guarantees

1. **Single shared `sysinfo::System` instance:** `ServiceHub::sys` (`sysinfo v0.38.4`). Zero duplicate scanners in UI widgets or cards.
2. **Targeted PID refresh only:** `ServiceHub::host_and_process_snapshot` calls `ProcessesToUpdate::Some(&pids)` once per 2s tick rather than scanning all OS processes per card.
3. **Coalesced single-in-flight monitoring:** `RefreshGuard` enforces at most one active async request per source (`host`, `reconcile`, `disk`) and discards stale `request_id` responses.
4. **Zero hidden-window polling:** `dashboard_active` requires `shell_active && current_route == Route::Dashboard && !HiddenToTray && !Minimized && hub.is_some()`. Switching routes or hiding to tray drops all three Dashboard timers immediately.
5. **Bounded history & activity:** `MetricsHistory` caps each series at `450` timestamped entries (`15 min` @ `2s`); `ActivityTimeline` caps at `10` entries; `ServerList` paginates at `25` rows/page; `ServerGrid` caps rendered cards at `48`.
6. **Zero permanent animation loops:** `area_line_chart` only redraws on new samples, hover inspection, resize, theme changes, or time-range switches.
7. **Artwork caching:** `cached_server_card_artwork(server_id)` decodes and caches at most `5` `400×120` RGBA banners lazily after startup handoff.
8. **Zero automatic RAM trimming or process manipulation:** Strictly observational monitoring.

## Measured Results (Windows `x86_64`)

### Release Binary
- Path: `target/release/palworld-server-manager.exe`
- Size: `43,031,552` bytes (`41.04 MiB`, up `+10.28 MiB` from Phase 4's `30.76 MiB` because all 5 local Palworld JPEG banners — `12,400,337` bytes total — are now embedded for zero-external-asset card artwork).
- Build time (incremental `-j 2` LTO + stripped): `9m 02s`, `0` errors.
- Manifest: release `requireAdministrator` preserved (not auto-launched in tests).

### Isolated Debug Smoke Test (`PSM_DATA_DIR_OVERRIDE` temp dir, `asInvoker`)
- **Safe mode (`--safe-mode`):** `DB_CREATED=True`, `RSS=301.8 MB`, `CLOSE_MSG=True`, `EXITED=True`, `single_instance_ms=Some(0)`, scheduler/Discord/auto-start skipped cleanly.
- **Normal mode (first launch, active Dashboard 2s/5s/45s polling):**
  - `DB_CREATED=True`, `launch_context="first_launch"`, `init_elapsed_ms=447`, `main_handoff_ms=3399`, `Native system tray initialized`, scheduler started and stopped cleanly on `CloseMainWindow()`.
  - `RSS_T6=400.11 MB` → `RSS_T15=353.28 MB` → `RSS_T25=325.02 MB` → `RSS_T35=325.03 MB` (`+0.01 MB` flat over 10s steady window).
  - CPU rate (unoptimized debug binary): `1.0078 s/s` during `T=6..16s` (one-time background JPEG decode/backdrop blur/first disk refresh), dropping to **`0.1062–0.1797 s/s`** during steady-state `T=15..35s` with live 2s `sysinfo` polling and chart redraws.
  - Note: Release-mode steady-state CPU was **not** measured automatically because the release `.exe` carries `requireAdministrator` (would trigger UAC prompt).

### Filtering & Sorting Scalability Test
- Automated test `dashboard::preview::tests::inventory_scales_0_to_250_servers_with_bounded_history_and_fast_filtering` ran `[0, 1, 5, 10, 25, 50, 100, 250]` servers and completed search + sort in `< 50 ms` (actual suite finish `0.52s` total across 68 tests).

### Dependency Audit (`cargo tree --workspace -e normal,build`)
- Single `wgpu v27.0.1`
- Single `winit v0.30.13`
- Single `sysinfo v0.38.4`
- Zero `tauri`, `wry`, `webview2`, or `tao`
