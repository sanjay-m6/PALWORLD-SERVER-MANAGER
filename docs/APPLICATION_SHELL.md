# Application Shell Architecture (Phase 4)

## Overview
Palworld Server Manager renders all post-startup screens inside a single native Rust application shell built on Iced `0.14.0` + WGPU `27.0.1`. The shell replaces the temporary Phase 2 foundation view while preserving the Phase 3 single-window splash handoff, `StartupMachine`, `ServiceHub`, lazy blurred backdrop, and zero-idle animation contract.

## Module Ownership
```text
apps/desktop/src/shell/
  mod.rs              Exports and canonical shell metrics (44px title bar, 232/208/64px sidebar, 52px toolbar, 30px status bar)
  message.rs          Typed ShellMessage enum
  state.rs            ShellState, SidebarState, CommandPaletteState, BackgroundPolicy, ShellAnimations
  routing.rs          Bounded NavigationHistory (64), UnsavedChangesGuard, server validation, breadcrumbs
  search.rs           In-memory ranked global search (exact → prefix → word → substring → subsequence)
  notifications.rs    Bounded NotificationCenter (200 history + 32 pinned critical), deduplication, redaction
  shortcuts.rs        Centralized keyboard shortcut table & context-aware decoder
  window_commands.rs  WindowDecorationTracker (single owner) & geometry task dispatch
  persistence.rs      Debounced (600 ms) SQLite preference persistence & flush-on-exit
  update.rs           Pure state transitions returning Iced Tasks & ShellOutcome
  preview/            Feature-gated (--features shell-preview) isolated preview & 24-shot capture harness

apps/desktop/src/views/shell/
  mod.rs                  Main shell layout, background layers, crisp 1px dividers, resize edge handles
  title_bar.rs            44px custom frameless title bar + 46px window controls + conditional search trigger
  sidebar.rs              Collapsible glass sidebar + contextual server sub-nav + collapsed tooltips
  toolbar.rs              52px global toolbar + back/forward + breadcrumbs + contextual route actions
  breadcrumbs.rs          Clickable breadcrumbs with truncation tooltips & compact collapse
  workspace.rs            Phase 4 views (Dashboard overview, Servers list, ServerDetail Overview, Settings shell, Help, About)
  unavailable.rs          Single reusable calm surface for future-release modules
  status_bar.rs           30px bottom status bar strictly reflecting real runtime state
  command_palette.rs      600px max centered overlay (solid fill over WGPU linear-sRGB scrim)
  notification_center.rs  380px right-side drawer (solid fill over scrim, pinned critical errors)
  overlays.rs             Toast stack, toolbar overflow dropdown, background policy dropdown
```

## Layout Hierarchy
1. **Background layer:** Lazy pre-blurred `pal2.jpeg` (cropped below baked wordmark) + directional/policy scrim, or solid `c.background` under Safe Mode / High Contrast / Opaque / Reduced Transparency.
2. **Chrome layer:** Title Bar (`44px`, custom frameless only) → Middle row (Collapsible Sidebar `232/208/64px` + Toolbar `52px` + Scrollable Workspace) → Bottom Status Bar (`30px`).
3. **Toast layer:** Bottom-right transient stack floating above the status bar.
4. **Overlay layer:** Command Palette, Notification Center, Toolbar Overflow, or Background Menu.
5. **Resize layer:** `5px` outer edge / `10px` corner `mouse_area` handles calling `window::drag_resize`, disabled when maximized or using native decorations.

## Registering a New Feature Screen (Phase 5 Example)
1. Update the route's `availability` in `apps/desktop/src/navigation.rs`:
   ```rust
   Route::Dashboard => RouteDescriptor {
       route: self,
       label: "Dashboard",
       page_title: "Dashboard",
       icon: Icon::Dashboard,
       group: NavGroup::Workspace,
       availability: RouteAvailability::Available,
       shortcut: Some("Ctrl+1"),
       breadcrumb_root: "Workspace",
       requires_server: false,
       toolbar_actions: DASHBOARD_ACTIONS,
   }
   ```
2. Add the screen module under `apps/desktop/src/views/dashboard.rs` (do **not** add a title bar, sidebar, or status bar).
3. Dispatch `Route::Dashboard => views::dashboard::view(state)` inside `apps/desktop/src/views/shell/workspace.rs::active_route_view`.
4. Read real data from `AppState` / `ServiceHub` and emit typed messages; never call SQL or block inside `view`.
5. Keep `min_size` (`1024×640`) usable and reuse `psm-theme` / `psm-ui` components exclusively.

## Development Preview Isolation
```bash
cargo run -p psm-desktop --features shell-preview -- --shell-preview
cargo run -p psm-desktop --features shell-preview -- --shell-preview --scenario command-palette
cargo run -p psm-desktop --features shell-preview -- --shell-preview --capture-screenshots docs/screenshots/phase-04
```
Preview mode never opens `palworld_manager.db`, never builds `ServiceHub`, never touches OS tray/startup settings, and keeps all synthetic fixtures inside `apps/desktop/src/shell/preview/`.
