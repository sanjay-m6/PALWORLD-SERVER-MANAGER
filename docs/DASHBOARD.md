# Dashboard Architecture (Phase 5)

## Overview

The production Dashboard replaces the temporary `dashboard_view` inside `apps/desktop/src/views/shell/workspace.rs::active_route_view` and elevates `Route::Dashboard` in `apps/desktop/src/navigation.rs` to `RouteAvailability::Available`.

All shell chrome (title bar, collapsible glass sidebar, contextual toolbar, breadcrumbs, command palette, notification drawer, toast stack, bottom status bar, window controls, and system tray) remains owned exclusively by Phase 4.

## Module Layout

### State, Monitoring & Logic (`apps/desktop/src/dashboard/`)

| File | Responsibility |
|---|---|
| `mod.rs` | Canonical constants (`HOST_POLL_INTERVAL = 2s`, `RECONCILE_INTERVAL = 5s`, `DISK_POLL_INTERVAL = 45s`, `MAX_HISTORY_SAMPLES = 450`, `MAX_ACTIVITY_ENTRIES = 10`, health thresholds, layout metrics). |
| `state.rs` | `DashboardState`, `OverviewStats`, `ActiveOperationSummary`, `RefreshGuard` (single-in-flight request ID guards per source). |
| `message.rs` | Typed `DashboardMessage` enum processed inside `PalworldApp::update`. |
| `update.rs` | `schedule_immediate_refresh`, `handle_dashboard_message`, coalesced background polling, lifecycle action wiring via `ServiceHub::lifecycle`, clipboard copy safety, folder opener, debounced preference save. |
| `metrics.rs` | `MetricFreshness`, `ChartTimeRange`, `HostMetricsSnapshot`, `ServerMetrics`, `TimedSample`, bounded `MetricsHistory` (with explicit sleep/resume `None` gaps), unit formatters, wildcard bind address guard (`0.0.0.0` / `::`). |
| `health.rs` | `HealthState`, `HealthWarning`, `evaluate_server_health`, `HealthTracker` (30s sustained thresholds, 80% CPU/RAM and 8/10 GiB disk hysteresis, alert deduplication, stale suppression). |
| `activity.rs` | Bounded `ActivityTimeline` (`10` entries max) ingesting eligible operational `AppEvent`s with secret redaction. |
| `filters.rs` | `DashboardLayout`, `ServerFilter`, `ServerSort`, `filter_and_sort_ids` (case-insensitive Unicode matching across non-sensitive fields only; unknown metrics sorted last). |
| `actions.rs` | `PendingServerAction`, `ConfirmServerDialog`, `PendingActionTracker` (prevents duplicate/conflicting/remote/installing lifecycle calls). |
| `preferences.rs` | `DashboardPreferences` stored in `palworld_manager.db` `settings` table with validated parsing, fallback defaults, and removed-server favorite pruning. |
| `preview/` | Feature-gated (`dashboard-preview`) isolated preview runner and 30 screenshot fixture specs. Never touches SQLite, `ServiceHub`, or live servers. |

### View Layer (`apps/desktop/src/views/dashboard/`)

| File | Responsibility |
|---|---|
| `mod.rs` | Composes inline banners, active health warnings, overview statistics, performance charts, active operations, server inventory (empty/loading/error/grid/list), and recent activity inside `views::shell::workspace`. |
| `statistics.rs` | Four aligned `~112px` overview metric cards (`Total Servers`, `Running Servers`, `Online Players`, `Active Operations`). |
| `performance.rs` | Host CPU & memory utilization cards wrapping `psm_ui::components::data::area_line_chart`, freshness badge, `1m` / `5m` / `15m` window pills, uptime/free-RAM/disk chips. |
| `filters.rs` | Dashboard-local search field, result counter, filter pills, sort toggles, and Grid/List segmented icon control with tooltips. |
| `server_card.rs` | Interactive `14px`-radius card with `104px` deterministic local artwork banner (`pal1.jpeg`..`pal5.jpeg`), scrim & high-contrast status badge backing, favorite toggle, 2×2 verified stats grid, safe connection row, and context-sensitive quick actions. |
| `server_grid.rs` | Responsive 1–4 column card grid sized from live workspace width and text scale; caps rendered cards at 48 with a hint to use paginated List view for larger fleets. |
| `server_list.rs` | Paginated compact table (`25` rows/page) supporting header sort toggles, honest `N/R` remote metrics, status badges, and safe quick actions. |
| `operations.rs` | Active background jobs panel (determinate progress bar only when real progress/bytes exist; indeterminate otherwise). |
| `activity.rs` | Bounded session activity timeline (up to 10 operational events with timestamps and valid route links). |
| `empty_state.rs` | Honest empty workspace (`"Your server workspace is ready"`), `"No matching servers"`, skeleton loading, and retry error panels. |
| `overlays.rs` | Solid (`a = 1.0`) elevated overlays preventing WGPU `Bgra8UnormSrgb` ghosting: Stop/Restart confirmation dialogs, safe server context menu (no wipe/delete/force-kill), and Dashboard Preferences popover. |

## State Ownership

- **Single server inventory source:** `AppState::servers` (no duplicate server list copy inside `DashboardState`).
- **Single backend service hub:** `AppState::hub` (`Arc<ServiceHub>`), never recreated on navigation or theme changes.
- **Single `sysinfo::System` instance:** `ServiceHub::sys` (`Arc<Mutex<sysinfo::System>>`) shared across host and process snapshots.
- **Pending operations:** Keyed by stable `server_id: i64` inside `PendingActionTracker`, preserved across route changes and tray hide/restore.
- **Toolbar integration:** `DASHBOARD_ACTIONS` in `apps/desktop/src/navigation.rs` registers `DashboardRefresh`, `DashboardPreferences`, and honestly disabled `CreateServerPending` (deferred to Phase 6).

## Preview Command

```bash
cargo run -p psm-desktop --features dashboard-preview -- --dashboard-preview
cargo run -p psm-desktop --features dashboard-preview -- --dashboard-preview --scenario stale-monitoring
cargo run -p psm-desktop --features dashboard-preview -- --dashboard-preview --capture-screenshots docs/screenshots/phase-05
```

> Preview mode runs completely isolated in memory with zero database, `ServiceHub`, process, or network access.
