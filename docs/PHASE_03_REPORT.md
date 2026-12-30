# Phase 3 Report — Premium Startup Splash & Application Initialization

**Project:** Palworld Server Manager (`2.0.0-alpha.1`)  
**Branch:** `feat/native-rust-phase-1` (base commit `2385641`, no commits/pushes made)  
**Stack:** Rust `1.100.0` (verified on Linux; Phase 2 baseline `1.99.1` on Windows) · Iced `0.14.0` · WGPU `27.0.1` · Winit `0.30.13` · Tokio  
**Status:** **PARTIAL** — All Phase 3 code, automated tests, Linux release binary, live Linux smoke/benchmark runs, and all 15 native WGPU preview screenshots are complete and verified. **Windows 11 native runtime/visual verification** (including `CornerPreference::Round` and elevated release `.exe` size) was not executed because this environment is Linux Ubuntu 24.04.

## 1. Subphase Delivery Summary (3.1–3.15)
- **3.1 Startup architecture:** Created modular `apps/desktop/src/startup/` with typed `StartupMachine`, `StartupStage`, `WindowPhase`, attempt-ID stale-event rejection, retry guards, and thin `bootstrap.rs` facade.
- **3.2 Native splash window:** Single native borderless window (`600 × 340` default, `520 × 300` compact, centered, fixed-size, `Level::Normal`, drag-to-move) transitioning seamlessly to the `1400 × 900` (`min_size: 1024 × 640`) decorated main window with zero duplicate windows or GPU devices.
- **3.3 Premium visual design:** WPS-inspired + Apple Liquid Glass dark navy surface (`#090E17`), cached RGBA app icon (`68px` / `56px`), `Inter` SemiBold `26px` title, `Dedicated Server Management` subtitle, cyan/indigo accent rule, right-focused `pal2.jpeg` artwork with baked directional scrim, bottom status + Cargo version (`v2.0.0-alpha.1`), `3px` cyan loading line, and accessible top-right `×` close button with contrast backing over the moon.
- **3.4 Logo & branding animation:** `SplashAnimations` reuses `psm_ui::animation::{AnimationRegistry, Easing, Timeline}` with overlapping durations (`160/240/200/180/120/180/160/200 ms`), clean early interruption, `Reduced` motion snap, and full `release_all()` cleanup after handoff.
- **3.5 Real initialization pipeline:** `startup::coordinator::run_attempt_stream` drives real `AppPaths` → `Database::open_only` → `Database::run_migrations` → preferences → `ServiceHub::from_database` → server inventory → `Ready`, with zero artificial production delays.
- **3.6 Dynamic loading indicator:** Honest monotonic stage-completion `ProgressTracker` (no fake percentages, never 100% before `Ready`, coalesced progress via `try_send`, lossless terminal delivery via `.send().await`).
- **3.7 Database initialization & recovery:** Non-destructive opening/migration; `startup_error.rs` classifies 12 `StartupErrorKind` variants, protects locked/corrupt/unsupported DBs from safe-mode bypass or replacement, expands to `600 × 532` with all 8 redacted diagnostic lines visible, and supports `Retry`, `Copy diagnostics`, `Open data folder`, and `Exit`.
- **3.8 Background service initialization:** Split into Class A (required before ready), Class B (deferred orphan scan), and Class C (optional/disabled in safe mode). `ServiceHub::start_deferred_services()` is guarded by `AtomicBool` and `shutdown_rx`.
- **3.9 First-launch detection:** `LaunchContext` + minimal `settings::FIRST_LAUNCH_COMPLETED` key distinguishes `FirstLaunch` from `ExistingInstallationWithoutServers` and never marks DB errors as first launch.
- **3.10 Safe mode & failure recovery:** `--safe-mode` preserves user preferences, enforces `DarkOpaqueFallback` (`Level4OpaqueFallback`), disables artwork/blur/scheduler/Discord/auto-start, and shows a compact `Safe Mode` badge.
- **3.11 Main-window transition:** Single-window resize/recenter/restore decorations/min_size/resizable/focus handoff; releases `splash_artwork` and animations immediately; lazily loads `pal1.jpeg` blurred backdrop post-handoff.
- **3.12 Single-instance & cancellation:** Preserves `InstanceGuard` (0 ms check; verified live duplicate exits `0`); `Escape`, close button, and OS close cancel safely, clean up partial resources, reject late `Ready`, and leave `PalServer` processes untouched.
- **3.13 Performance optimization:** Eliminated double DB migration pass, eliminated double `sysinfo::refresh_all()`, deferred process scan/services, cached decoded logo handle, and loaded only `pal2.jpeg` during splash. Release median backend init: **31–34 ms**, first frame: **453–461 ms**, settled RSS: **157.1–190.1 MB**, idle CPU: **0.0000 s/s**.
- **3.14 Testing & visual verification:** 177 default workspace tests passing (34 desktop tests under each of `ui-gallery` and `startup-preview`); 15 native WGPU PNG screenshots captured and inspected under `docs/screenshots/phase-03/` (4 visual defects caught and fixed before re-capture).
- **3.15 Documentation & Phase 4 handoff:** Created `STARTUP_ARCHITECTURE.md`, `STARTUP_PIPELINE.md`, `SPLASH_SCREEN.md`, `STARTUP_RECOVERY.md`, `STARTUP_PERFORMANCE.md`, `PHASE_03_REPORT.md`, `PHASE_04_HANDOFF.md`; updated `AGENTS.md`, `DESIGN_SYSTEM.md`, `UI_GUIDELINES.md`, `ACCESSIBILITY.md`, and `PHASE_STATUS.md`.

## 2. Files Created & Modified
- **Created:**
  - `apps/desktop/src/startup/{mod,stage,state,progress,timing,recovery,first_launch,copy,animation,transition,coordinator,preview}.rs`
  - `apps/desktop/src/views/{splash,startup_error}.rs`
  - `docs/{STARTUP_ARCHITECTURE,STARTUP_PIPELINE,SPLASH_SCREEN,STARTUP_RECOVERY,STARTUP_PERFORMANCE,PHASE_03_REPORT,PHASE_04_HANDOFF}.md`
  - `docs/screenshots/phase-03/01-startup-initial.png` .. `15-main-window-handoff.png` (15 PNGs)
- **Modified:**
  - `crates/core/src/{settings,redact}.rs`
  - `crates/database/src/lib.rs`, `crates/database/tests/compatibility.rs`
  - `crates/platform/src/single_instance.rs`
  - `crates/services/src/hub.rs`, `crates/services/tests/hub_lifecycle.rs`
  - `crates/theme/src/motion.rs`
  - `crates/ui/src/assets/{images,mod}.rs`
  - `apps/desktop/Cargo.toml`, `apps/desktop/src/{main,app,bootstrap,message,state,subscriptions,views/mod}.rs`
  - `AGENTS.md`, `docs/{DESIGN_SYSTEM,UI_GUIDELINES,ACCESSIBILITY,PHASE_STATUS}.md`
- **Dependencies added:** Zero runtime dependencies. Added existing workspace `tempfile` to `apps/desktop` `[dev-dependencies]` only.

## 3. Artwork & Visual Audit Fixes
- Selected `assets/backgrounds/pal2.jpeg` (cohesive dark navy + cyan/teal glow + pale blue moon on the right).
- **Fixes applied after first screenshot inspection:**
  1. Cached decoded RGBA app logo in `main_logo_handle()` (`OnceLock`) after observing missing logo texture uploads on `02-startup-branding.png` and `15-main-window-handoff.png` (and raised preview capture settle delay to `600 ms`).
  2. Raised `pal2.jpeg` crop from `crop_y = 0.04` to `0.19` (`crop_x = 0.25`) to completely remove the faint baked `"PALWORLD"` wordmark sliver from the top-left corner.
  3. Added subtle translucent dark backing (`0.42` alpha) behind the top-right `×` close button over bright moon artwork.
  4. Raised recovery technical-details scroll height (`92 → 148 px`) and expanded window height (`472 → 532 px`) so all 8 diagnostic lines render without clipping; aligned `Exit` button height with `Retry` / `Copy diagnostics`.
  5. Updated `15-main-window-handoff.png` isolated preview state to `InitPhase::Initializing` while DB is `Disconnected` for honest status display.

## 4. Verification Results

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy -p psm-core -p psm-database -p psm-platform -p psm-theme -p psm-ui --all-targets -j 2 -- -D warnings` | PASS (0 warnings) |
| `cargo clippy -p psm-desktop --all-targets --all-features --no-deps -j 2 -- -D warnings` | PASS (0 warnings) |
| `cargo clippy -p psm-desktop --all-targets --features ui-gallery --no-deps -j 2 -- -D warnings` | PASS (0 warnings) |
| `cargo clippy -p psm-desktop --all-targets --features startup-preview --no-deps -j 2 -- -D warnings` | PASS (0 warnings) |
| `cargo test --workspace -j 2` | **177 passed, 0 failed** (`psm-core` 8, `psm-database` 24, `psm-platform` 3, `psm-services` 78 + 3 `hub_lifecycle`, `psm-theme` 7, `psm-ui` 21, `psm-desktop` 33) |
| `cargo test -p psm-desktop --features ui-gallery -j 2` | **34 passed, 0 failed** |
| `cargo test -p psm-desktop --features startup-preview -j 2` | **34 passed, 0 failed** |
| `cargo build --release -p psm-desktop -j 2` | PASS (`41,599,400` bytes / `39.67 MiB` Linux ELF) |
| `cargo tree --workspace -e normal,build` | Single `wgpu v27.0.1`, single `winit v0.30.13`, 0 `tauri`/`wry`/`webview2`/`tao` |
| Native screenshots (`docs/screenshots/phase-03/`) | **15/15 PNGs** captured & visually inspected on Linux Xvfb/Vulkan (`llvmpipe`) |
| Live release benchmarks (3× safe-mode, 3× normal) | Backend `31–34 ms`, first frame `453–461 ms`, RSS `157.1–190.1 MB`, idle CPU `0.0000 s/s`, duplicate launch exited `0` |

## 5. Known Issues, Unverified Platforms & Technical Debt
- **Windows 11 runtime unverified:** Native Windows visual verification (including `CornerPreference::Round`, taskbar icon behavior, `MessageBoxW` fatal alert, and elevated release `.exe` size with `requireAdministrator`) must be executed on a Windows 11 host before changing Phase 3 from `PARTIAL` to `COMPLETE`.
- **Startup screen recording not captured:** No `ffmpeg` / video capture tool is installed in this sandbox; static native PNG sequence (`01`–`15`) was captured and inspected instead.
- **Pre-existing Linux-only compiler warnings in `psm-services`:** `crates/services/src/mods_workshop.rs:627`, `process_manager.rs:275`, `process_manager.rs:397`, `settings_service.rs:231` (variables used inside Windows-only cfg blocks). Left untouched to respect RULE 25.
- **Large-file review note (RULE 11):** `apps/desktop/src/startup/preview.rs` (`~1,038` lines including 15 capture specs), `coordinator.rs` (`~770` lines including async integration tests), and `views/splash.rs` (`~581` lines) are candidates for splitting into submodules (`preview/specs.rs`, etc.) in a follow-up cleanup.
- **Inherited gaps:** No Level 1 OS Mica/Acrylic blur or AccessKit screen-reader tree in Iced `0.14.0`; `backup_ops.rs` / `config_service.rs` / `server_service.rs` direct `rusqlite` imports; dual `reqwest` `0.12.28` / `0.13.6` via `serenity`.
- **Unused-dependency warnings reported by Cargo 1.100:** `psm-core` (`chrono`, `tracing`), `psm-services` (`hex`, `ini`, `lazy_static`, `notify`), `psm-ui` (`psm-core`) — pre-existing manifest items left unchanged.
