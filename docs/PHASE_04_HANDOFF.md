# Phase 4 Handoff — Production Application Shell

## What Phase 3 Provides
- **Startup state machine & coordinator (`apps/desktop/src/startup/`):** Single-window splash → main transition, attempt-ID stale event rejection, safe cancellation (`Escape`, close button, OS close request), retry guards, first-launch detection (`LaunchContext` + `settings::FIRST_LAUNCH_COMPLETED`), and real staged pipeline (`ResolvingPaths` → `OpeningDatabase` → `ApplyingMigrations` → `LoadingPreferences` → `InitializingServices` → `LoadingServerInventory` → `PreparingMainWindow` → `Ready`).
- **Staged backend initialization (`psm-database` & `psm-services`):** `Database::open_only` / `run_migrations` / `open_secondary` / `has_existing_user_data`, `ServiceHub::from_database`, single-run `ServiceHub::start_deferred_services` guarded by `background_started: AtomicBool`, and lighter `sysinfo` startup.
- **Splash & recovery views (`apps/desktop/src/views/`):** Compact `600×340` (`520×300` compact) WPS/Liquid-Glass splash screen with `pal2.jpeg` right-focused scrim (`psm_ui::assets::cached_splash_artwork`), cached decoded RGBA logo handle (`main_logo_handle`), overlapping interruptible `SplashAnimations` (`psm_ui::animation`), and accessible recovery view (`startup_error.rs`) with secret-redacted diagnostics.
- **Isolated preview:** `--features startup-preview -- --startup-preview` (20 scenarios + `--capture-screenshots docs/screenshots/phase-03` producing all 15 PNGs).
- **Permanent startup rules:** `STARTUP RULE 01`–`STARTUP RULE 15` recorded in `AGENTS.md`.

## Phase 4 Integration Contract
1. **Preserve single-window handoff:** When replacing `views::foundation::view` with the Phase 4 shell (custom frameless title bar, collapsible glass sidebar, global toolbar, bottom status bar, notification center, tray integration), keep `PalworldApp`'s `StartupMachine`, `SplashAnimations`, `CancelHandle`, and `WindowPhase` transitions intact.
2. **Window decorations:** Phase 3 currently restores native decorations (`window::toggle_decorations(wid)`) upon entering `MainReady`. Phase 4 is explicitly authorized to transition to its custom frameless title bar while keeping `min_size = 1024×640`, default `1400×900`, monitor clamping, and working drag/minimize/maximize/close controls.
3. **Do not break startup separation:** Keep `start_deferred_services()` post-handoff, keep `cached_blurred_backdrop()` lazy after handoff, keep `LaunchContext` available for future Phase 6 onboarding hooks, and preserve `release_all()` zero-idle animation behavior.
4. **System tray:** Full production tray integration is scheduled for Phase 4; closing the manager must continue leaving running `PalServer` processes untouched.

## Inherited Open Constraints
- No Windows 11 Mica/Acrylic Level 1 OS blur or AccessKit screen-reader tree in Iced `0.14.0`.
- `apps/desktop/build.rs` keeps `requireAdministrator` in release builds on Windows.
- Pre-existing Linux-only unused-variable warnings remain in `crates/services/src/{mods_workshop,process_manager,settings_service}.rs` (Windows `#[cfg(target_os = "windows")]` branches); deferred to cross-platform cleanup so Phase 3 stays scoped.
- Windows runtime visual verification & elevated release benchmark still require a Windows 11 host (Phase 3 visual and release runtime verification executed on Linux Ubuntu 24.04 + Xvfb/Vulkan `llvmpipe`).
