# Window Management & Geometry Persistence (Phase 4)

## Window Dimensions
- **Default main window:** `1400 × 900` logical px
- **Minimum main window:** `1024 × 640` logical px
- **Splash window (Phase 3 preserved):** `600 × 340` (`520 × 300` compact)

## Single-Owner Decoration Tracking
`WindowDecorationTracker` (`apps/desktop/src/shell/window_commands.rs`) owns both the current native decoration flag and the intended `DecorationPolicy`:
- **Windows:** `DecorationPolicy::CustomFrameless` (custom `44px` title bar, `window::drag`, `window::drag_resize`, `window::toggle_maximize`, `window::minimize`, `window::show_system_menu`).
- **Linux X11:** `DecorationPolicy::CustomFrameless`.
- **Linux Wayland / other hosts:** `DecorationPolicy::NativeDecorations` fallback so resizing, moving, and window-manager controls remain reliable. Duplicate title bars are never shown.
- Splash retry resets decorations explicitly through `ensure_decorations(wid, false)` to eliminate double-toggle inversions.

## Edge Resize & Drag Rules
- Outer `5px` edge strips and `10px` corners invoke native `window::drag_resize(wid, direction)` with matching resize cursors.
- Handles are removed when `WindowPresentationState::Maximized` or when native decorations are active.
- Drag regions cover only empty title-bar space and the static app title area; buttons, search trigger, notification bell, and window controls never initiate window dragging.

## Window State Persistence
Stored inside the existing `settings` table in `palworld_manager.db` (no separate preferences DB):
- `shell_window_width`
- `shell_window_height`
- `shell_window_x`
- `shell_window_y`
- `shell_window_maximized`
- `shell_sidebar_collapsed`
- `shell_last_route`
- `shell_close_to_tray`
- `shell_background_policy`

### Safety & Validation (`psm-platform::window_state`)
- Resize/move writes are debounced (`600 ms`) via `spawn_blocking` and flushed cleanly on explicit exit.
- Splash (`600×340`), minimized (`-32000,-32000`), maximized, hidden, non-finite, or oversized (`>16384`) values are never stored as normal geometry.
- On restore, coordinates are validated against `primary_work_area` (`SPI_GETWORKAREA` on Windows) and `virtual_screen_bounds` (`SM_*VIRTUALSCREEN` on Windows). Disconnected-monitor or off-screen positions recover cleanly to a centered primary-work-area position.
- Safe mode ignores saved geometry temporarily without overwriting valid stored preferences.

## Known Windows-Specific Limitations
- **Snap Layout Hover (`HTMAXBUTTON`):** Iced `0.14.0` does not hook Win32 `WM_NCHITTEST` `HTMAXBUTTON`, so Windows 11 Snap Layout hover flyout on the custom maximize button is honestly reported as not hooked (`windows_snap_layouts_verified: false` in `About`). Standard `Win+Arrow` shortcuts, `Alt+Space` system menu, minimize, maximize, restore, and taskbar actions use native Winit/Win32 window commands.
