# Phase 5 Handoff — Dashboard & Server Monitoring

## What Phase 4 Provides
- **Production application shell (`apps/desktop/src/shell/` & `apps/desktop/src/views/shell/`):** Frameless `44px` custom title bar with native window controls and resize handles, collapsible glass sidebar (`232px` / `208px` / `64px` animated), `52px` global toolbar with clickable breadcrumbs and contextual actions, `Ctrl+K` ranked command palette, `380px` notification center drawer, bottom-right toast stack, and real-data `30px` bottom status bar.
- **Typed routing & history (`apps/desktop/src/navigation.rs`, `shell/routing.rs`):** Centralized `Route` / `ServerSection` descriptors, bounded `64`-entry history, server-ID validation/fallback, `UnsavedChangesGuard`, and unified `unavailable.rs` surface.
- **Desktop integration (`crates/platform/src/{desktop_integration,window_state,tray}.rs`):** Single-owner `WindowDecorationTracker`, validated work-area/virtual-desktop geometry persistence inside `palworld_manager.db` (debounced `600 ms` + flush on exit), event-driven `SystemTray` with safe close-policy fallback, and `PlatformCapabilities`.
- **Isolated previews preserved:** `--features ui-gallery`, `--features startup-preview`, and `--features shell-preview` (24 WGPU screenshots captured on Windows).
- **Permanent shell rules:** `SHELL RULE 01`–`SHELL RULE 20` recorded in `AGENTS.md`.

## Phase 5 Integration Contract
1. Render the full Dashboard inside `views::shell::workspace::active_route_view` by replacing `dashboard_view` for `Route::Dashboard` (do **not** add a new title bar, sidebar, or status bar).
2. Update `Route::Dashboard` availability in `apps/desktop/src/navigation.rs` from `Partial` to `Available` and preserve `Route::Servers` / `Route::ServerDetail`.
3. Reuse `ServiceHub::system_metrics_snapshot()` via bounded async tasks—do **not** introduce duplicate `sysinfo` scanners or background polling loops when the window is hidden.
4. Feed real alerts through `AppEvent` / `EventBus` so the Notification Center and toast stack pick them up automatically.
5. Preserve Phase 3 startup handoff, Phase 4 decoration/tray policies, `1024×640` minimum viewport, and zero idle animation demand.
6. Keep `windows_snap_layouts_verified: false` and the Iced `0.14.0` AccessKit gap documented honestly until upstream support exists.
