# Phase 4 Report — Production Application Shell & Native Desktop Experience

**Project:** Palworld Server Manager (`2.0.0-alpha.1`)  
**Branch:** `feat/native-rust-phase-1` (base commit `44f1f0e`, no commits/pushes made)  
**Host Verified:** Windows (native WGPU `27.0.1` + `Bgra8UnormSrgb`, `asInvoker` debug runtime + `requireAdministrator` release build)  
**Status:** **PARTIAL** — Complete Phase 4 native Rust shell implementation, automated test suite, Clippy (`-D warnings`), Windows release build (`30.76 MiB`), isolated Windows safe/normal smoke runs (confirming real native tray initialization & `0.0000 s/s` settled idle CPU), and all 24 WGPU preview screenshots captured and visually inspected (5 defects caught and fixed). Marked `PARTIAL` strictly for honest reporting of items that were not interactively verified in this automated session: manual Windows interactive checks (right-click native tray popup screenshot, live Snap Layout hover flyout not hooked in Iced `0.14.0`, multi-DPI/multi-monitor manual dragging, elevated release launch) and Linux runtime verification.

## 1. Subphase Delivery Summary (4.1–4.17)
- **4.1 Shell architecture:** Modular `apps/desktop/src/shell/` (`mod`, `message`, `state`, `routing`, `search`, `notifications`, `shortcuts`, `window_commands`, `persistence`, `update`, `preview/`) and `apps/desktop/src/views/shell/` (`mod`, `title_bar`, `breadcrumbs`, `sidebar`, `toolbar`, `status_bar`, `unavailable`, `workspace`, `command_palette`, `notification_center`, `overlays`). Replaced `views::foundation::view` cleanly while preserving Phase 3 `StartupMachine`, `SplashAnimations`, `CancelHandle`, `WindowPhase`, `LaunchContext`, lazy backdrop, and single-run `start_deferred_services()`.
- **4.2 Custom frameless window:** Single-owner `WindowDecorationTracker` eliminates double-toggle defects across startup retries and fallback hosts. Default `1400×900`, minimum `1024×640`, `5px`/`10px` edge/corner `window::drag_resize` handles (removed when maximized or native-decorated), and `PlatformCapabilities` fallback to native decorations on Wayland/unsupported environments.
- **4.3 Custom title bar:** `44px` height, `22px` app logo, `Inter` SemiBold `14px` title, subtle `ALPHA` and `Safe Mode` badges, draggable empty region (double-click maximize/restore, right-click system menu), conditional centered search trigger (moves to toolbar below `1180px`, `text_scale >= 1.2`, or native fallback), active job chip, notification bell with unread/critical badge, and `46px` Minimize / Maximize-Restore / Close controls with `#E81123` close hover and unfocused dimming.
- **4.4 Collapsible glass sidebar:** `232px` expanded / `208px` standard / `64px` collapsed with animated width and separate label fade (`220/240 ms`, reduced-motion snap), header collapse toggle, grouped sections (`WORKSPACE`, `MANAGEMENT`, `COMMUNITY`, `SYSTEM`, bottom `Settings`/`Help`/`About`), contextual server sub-nav (`Overview`, `Configuration`, `RCON`, `Players`, `Backups`, `Mod Manager`, `Logs`, `Scheduler`, `Firewall`, `Discord Bot`), tooltips when collapsed, and preserved user preference across automatic compact collapse.
- **4.5 Global toolbar & breadcrumbs:** `52px` toolbar with Back/Forward, clickable breadcrumbs (with `>` chevrons, truncation tooltips, compact `...` collapse), non-duplicated search trigger, route-scoped contextual actions, and compact overflow menu.
- **4.6 Global search & command palette:** `Ctrl+K` (`Cmd+K` macOS) centered `600px` max overlay with auto-focused input (`widget::Id`), ranked in-memory search (exact → prefix → word → substring → subsequence) across routes, servers, and safe shell actions (no secrets, no SQL, no network, no unsafe destructive actions), keyboard navigation (`Up`/`Down`/`Home`/`End`/`Enter`/`Esc`), and empty state.
- **4.7 Typed routing & initial workspace:** Centralized `Route` / `ServerSection` descriptors in `navigation.rs`, bounded `64`-entry `NavigationHistory`, server-ID validation/fallback, `UnsavedChangesGuard`. `Dashboard` preserves real DB/runtime/server verification telemetry; `Servers` + `ServerDetail::Overview` are read-only; `Settings` offers active shell preferences (`Appearance`, `Background Policy`, `Close Policy`); `Help` renders live `SHORTCUT_REFERENCE`; `About` reports honest capabilities; unavailable routes share `views::shell::unavailable`.
- **4.8 Bottom status bar:** `30px` integrated bar showing real readiness, DB status, safe mode, active operation / tray-unavailable hint, real server count (running count only once `Ready` with servers), Cargo version, and unread indicator with compact priority collapse.
- **4.9 Notification center & toasts:** Bounded session history (`200`) + separate pinned critical errors (`32`), deduplication (`×N`), secret redaction, severity filters, `Mark read`/`Mark all read`/`Dismiss`/`Clear history`, route opening, noisy progress suppression, no duplicate desktop+toast alert, and bottom-right `ToastQueue` reuse.
- **4.10 Background & glass materials:** Reused `Level 2`/`3`/`4` hierarchy with `pal2.jpeg` cropped below baked wordmark (`crop_top_frac = 0.21`) for splash-to-shell cohesion, lazy post-handoff decoding, and `BackgroundPolicy` (`Artwork`, `SubtleArtwork`, `Solid`, `SafeFallback`).
- **4.11 System tray integration:** Upgraded `psm-platform::tray::SystemTray` with full Phase 4 menu, `Once` + replaceable `mpsc::Sender<TrayEvent>` (capacity `32`, zero polling), clean `Drop`, `TrayStatus`, and `SHELL RULE 11` recovery fallback. Verified live on Windows: `Native system tray initialized`.
- **4.12 Window state persistence:** Validated `SavedWindowGeometry`, `primary_work_area` (`SPI_GETWORKAREA`), and `virtual_screen_bounds` (`SM_*VIRTUALSCREEN`) in `psm-platform::{window_state,desktop_integration}`. Loaded in Stage 4, debounced (`600 ms`) via `spawn_blocking`, flushed cleanly on explicit exit, and skipped safely in `--safe-mode`.
- **4.13 Keyboard shortcuts:** Centralized `shortcuts.rs` preserving text-editing keys (`Ctrl+C/V/X/A/Z/Y`) inside focused inputs and ignoring key-repeat for toggles/navigation.
- **4.14–4.16 Responsive layout, micro-interactions & performance:** `ShellAnimations` over `AnimationRegistry` (zero-idle `Subscription::none()`, pauses when hidden), responsive `Breakpoint` adaptation (`1024×640` through `1600×900+`), crisp `1px` dividers, and `0.0000 s/s` settled idle CPU on Windows.
- **4.17 Preview, verification & docs:** Isolated `--features shell-preview` harness, 24 WGPU screenshots, updated docs, `SHELL RULE 01`–`20` in `AGENTS.md`, and `docs/PHASE_05_HANDOFF.md`.

## 2. Visual Audit Fixes Applied After First Capture Pass
1. **Linear-sRGB ghosting behind floating overlays (`08`, `09`, `10`, `11`):** In WGPU `Bgra8UnormSrgb`, `0.94`–`0.96` alpha lets ~21–25% perceived sRGB brightness of bright white text bleed through (`(243,246,251)` over `(33,48,68)` measured `(61,69,84)`). Switched `command_palette`, `notification_center`, `overlays` dropdowns, and `toast_container` to solid `a = 1.0` elevated fills while keeping frosted glass on sidebar/toolbar/cards over the blurred backdrop.
2. **Missing breadcrumb chevrons (`01`, `06`, `14`, `20`):** Fixed `is_last = idx + 1 == total` so `Workspace > Dashboard` and `Management > Installations` display `>` separators even when the group root is non-clickable.
3. **Title-bar search wrapping at `1.3×` text scale (`20`):** Moved search trigger cleanly to the toolbar when `text_scale >= 1.2` and added `Wrapping::None`.
4. **Long contextual server name & scrollbar spacing (`21`):** Truncated contextual sidebar header to `22` chars with full-name tooltip, added `right: 8.0` scroll padding, and highlighted only the active sub-section (`Configuration`) rather than double-highlighting `Servers`.
5. **Preview capture readiness (`01`, `08`, `10`):** Delayed capture #0 until `BackdropReady` (showing `Level 2 · Cached Pre-Blurred Backdrop`) and snapped overlay animations to settled state in static preview captures.

## 3. Files Created & Modified
- **Created:**
  - `crates/platform/src/{desktop_integration,window_state}.rs`
  - `apps/desktop/src/shell/{mod,message,routing,notifications,search,shortcuts,window_commands,persistence,state,update}.rs`
  - `apps/desktop/src/shell/preview/{mod,specs}.rs`
  - `apps/desktop/src/views/shell/{mod,title_bar,breadcrumbs,sidebar,toolbar,status_bar,unavailable,workspace,command_palette,notification_center,overlays}.rs`
  - `docs/{APPLICATION_SHELL,WINDOW_MANAGEMENT,NAVIGATION,KEYBOARD_SHORTCUTS,SYSTEM_TRAY,NOTIFICATION_CENTER,SHELL_PERFORMANCE,PHASE_04_REPORT,PHASE_05_HANDOFF}.md`
  - `docs/screenshots/phase-04/01-production-shell.png` .. `24-startup-to-shell.png` (24 PNGs)
- **Modified:**
  - `crates/core/src/settings.rs`
  - `crates/platform/{Cargo.toml,src/lib.rs,src/tray.rs}`
  - `crates/theme/src/{motion.rs,component_styles/notification.rs}`
  - `crates/ui/src/assets/images.rs`
  - `apps/desktop/{Cargo.toml,src/main.rs,src/app.rs,src/message.rs,src/navigation.rs,src/state.rs,src/subscriptions.rs,src/views/mod.rs,src/startup/coordinator.rs,src/startup/preview.rs,src/startup/transition.rs,src/gallery/mod.rs}`
  - `AGENTS.md`, `docs/{STARTUP_ARCHITECTURE,UI_GUIDELINES,ACCESSIBILITY,FEATURE_PARITY,PHASE_STATUS}.md`
- **Removed (replaced):** `apps/desktop/src/views/foundation.rs`
- **Dependencies added:** Zero new external crates. Added existing workspace `tokio` to `psm-platform`.

## 4. Verification Results

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy --workspace --all-targets -j 2 -- -D warnings` | PASS (0 warnings) |
| `cargo clippy -p psm-desktop --all-targets --all-features -j 2 -- -D warnings` | PASS (0 warnings) |
| `cargo test --workspace -j 2` | **191 passed, 0 failed** (`psm-core` 8, `psm-database` 24, `psm-platform` 12, `psm-services` 63 + 3 `hub_lifecycle`, `psm-theme` 7, `psm-ui` 21, `psm-desktop` 53) |
| `cargo test -p psm-desktop --features ui-gallery -j 2` | **54 passed, 0 failed** |
| `cargo test -p psm-desktop --features startup-preview -j 2` | **54 passed, 0 failed** |
| `cargo test -p psm-desktop --features shell-preview -j 2` | **54 passed, 0 failed** |
| `cargo test -p psm-desktop --all-features -j 2` | **56 passed, 0 failed** |
| `cargo build --release -p psm-desktop -j 2` | PASS (`32,249,856` bytes / **`30.76 MiB`** Windows `.exe`, LTO + stripped) |
| `cargo tree --workspace -e normal,build` | Single `wgpu v27.0.1`, single `winit v0.30.13`, 0 `tauri`/`wry`/`webview2`/`tao` |
| Live Windows smoke (`--safe-mode` & normal, `PSM_DATA_DIR_OVERRIDE`) | PASS — real SQLite DB created, `Native system tray initialized`, scheduler started & stopped cleanly, **`0.0000 s/s` settled idle CPU** |
| Screenshots (`docs/screenshots/phase-04/`) | **24/24 PNGs** captured on native Windows WGPU & visually inspected (re-captured after 5 fixes) |

## 5. Honest Limitations & Unverified Items
- **Windows Snap Layout hover (`HTMAXBUTTON`):** Not hooked in Iced `0.14.0` (`windows_snap_layouts_verified: false`).
- **Native tray popup menu capture (`22-tray-menu.png`):** Shows the `Settings` tray card because `muda`'s native OS popup menu cannot be opened programmatically via WGPU `window::screenshot`; tray initialization was verified live in Windows logs, and manual right-click interaction remains to be checked on desktop.
- **Wide screenshot size (`15-wide-1920x1080.png`):** Rendered at `1600×900` inside the preview spec to fit the host monitor work area without OS clipping.
- **Inherited gaps:** No Level 1 OS Mica/Acrylic blur or AccessKit screen-reader tree in Iced `0.14.0`.
- **Elevated release runtime:** `target\release\palworld-server-manager.exe` built cleanly (`requireAdministrator`), not auto-launched to avoid triggering UAC prompts.
- **Linux Phase 4 runtime:** Not tested in this Windows session (Wayland/unsupported fallback is implemented and unit-tested).
