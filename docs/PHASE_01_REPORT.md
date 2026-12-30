# Phase 1 Delivery Report — Native Rust Rework

**Version:** `2.0.0-alpha.1` (legacy v1.11.0 preserved at tag `v1.11.0` / commit `800c7fe08f7c0879046884940c83729db96ba2cc`)
**Status:** `COMPLETE` (with documented host/platform limitations below)
**Branch:** `feat/native-rust-phase-1`
**Date:** 2026-12-30

---

## 1. Original Application Architecture
Tauri 2 + React 19 + TypeScript + Vite + Tailwind CSS + Zustand frontend rendered in WebView2/WebKit, communicating over Tauri IPC (`invoke` / `listen`) with a single Rust crate (`src-tauri/`) containing 114 registered commands, 16 service modules, and a SQLite (`rusqlite`) database.

## 2. New Native Application Architecture
Seven-crate Cargo workspace (`resolver = "2"`, stable Rust `1.99.1`), rendered natively via **Iced 0.14.0 + WGPU 27** with zero JavaScript runtime, zero Node.js build requirement, zero WebView, and zero localhost IPC server:
- `crates/core` (`psm-core`) — domain models, DTOs, `AppError` (`thiserror`), typed `AppEvent` + bounded `EventBus`, canonical settings keys, secret redaction, input validation.
- `crates/database` (`psm-database`) — SQLite persistence, WAL/FK/busy_timeout, idempotent `PRAGMA table_info`-checked migrations, online backup API snapshots, non-destructive error handling.
- `crates/platform` (`psm-platform`) — Tauri-compatible `AppPaths` (`BaseDirs::data_dir().join("com.palworld.servermanager")`), `InstanceGuard`, `rfd` dialogs, `open` folder/URL launcher, Windows startup registry, `tray-icon` + `muda` scaffold, updater metadata, Windows `MessageBoxW` alert fallback.
- `crates/services` (`psm-services`) — all 16 extracted backend services + command modules decomposed cleanly (`commands/system.rs` split into `mods_local`, `mods_online`, `extended_details`, `settings_service`), `ServiceHub` (`Arc::new_cyclic` + `Weak`), cancellable `tokio::select!` scheduler, `stop_all()` log watchers, centralized `SystemMonitor` snapshot API.
- `crates/theme` (`psm-theme`) — Liquid Glass + Fluent color/opacity/spacing/radius/typography/animation tokens + `DarkOpaqueFallback`.
- `crates/ui` (`psm-ui`) — minimal reusable Iced widgets (surfaces, status badges, buttons, empty/error states, kv rows).
- `apps/desktop` (`psm-desktop`, binary `palworld-server-manager`) — tracing file logger (`PSM_DATA_DIR_OVERRIDE`-aware), panic hook, `--safe-mode`, single-instance lock, Iced + WGPU foundation window (`1400×900`, min `1024×640`, native decorations), async bootstrap, bounded event subscription, multi-window descriptor registry, graceful shutdown preserving running `PalServer` processes.

## 3. Files Created
132 untracked files across `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `AGENTS.md`, `.github/workflows/ci.yml`, `apps/desktop/**`, `crates/**`, `assets/**`, `locales/**`, `docs/**`, and `tests/integration/real_install_lifecycle.rs`.

## 4. Files Modified (3)
- `.github/workflows/release.yml` (paused automatic Tauri push-to-`main` publishing; converted to `workflow_dispatch` notice while keeping historical signing/updater metadata in `crates/platform/src/updater.rs` and tag `v1.11.0`)
- `.gitignore` (Cargo/Rust ignores + local DB/log/lock protections)
- `README.md` (native Rust `2.0.0-alpha.1` dev/build/verification instructions)

## 5. Files Moved / Extracted
- `src-tauri/icons/{32x32,64x64,128x128,128x128@2x,icon}.png`, `icon.ico`, `icon.icns` → `assets/icons/`
- `src/Asset/pal.png` → `assets/images/pal.png` (identical SHA-256 to `public/app-icon.png`, deduplicated)
- `public/banner.png` → `assets/images/banner.png`
- `src/Asset/pal1.jpeg`..`pal5.jpeg` → `assets/backgrounds/`
- `LICENSE` → copied to `assets/licenses/LICENSE-APACHE-2.0`
- `src/lib/i18n.ts` → exported to `locales/legacy/{en,es,de,zh,it,ta,ru}/strings.json` (497–498 keys each)
- `src/lib/palDatabase.ts` → exported to `assets/data/pal_database.json` (18 entries)
- `src-tauri/tests/real_install_lifecycle.rs` → `tests/integration/real_install_lifecycle.rs`
- `src-tauri/src/db/schema.sql` → `crates/database/src/schema.sql`
- `src-tauri/src/**` → extracted into `crates/{core,database,platform,services}/src/`

## 6. Files Deleted (156)
After verifying tag `v1.11.0` matches commit `800c7fe08f7c0879046884940c83729db96ba2cc` and extracting assets/data: `src-tauri/`, `src/`, `public/`, `e2e/`, `package.json`, `package-lock.json`, `index.html`, `vite.config.ts`, `tailwind.config.js`, `postcss.config.js`, `tsconfig.json`, `tsconfig.node.json`. Retained outside active build: `scripts/extract_i18n.py`, `scripts/translate_i18n.py` (reference until Phase 17 Fluent migration).

## 7. Rust Crates Created (7)
`psm-core`, `psm-database`, `psm-platform`, `psm-services`, `psm-theme`, `psm-ui`, `psm-desktop`.

## 8. Dependencies Added
`iced 0.14.0`, `rfd 0.18.0`, `open 5.4.5`, `directories 6.0.0`, `single-instance 0.3.3`, `tray-icon 0.29.0`, `muda 0.22.3`, `image 0.25.10` (`png`), `tracing 0.1.45`, `tracing-subscriber 0.3.24`, `winresource 0.1.34` (Windows build-dep). See `docs/DEPENDENCIES.md`.

## 9. Dependencies Removed
- Rust: `tauri`, `tauri-build`, `tauri-plugin-opener`, `tauri-plugin-dialog`, `tauri-plugin-updater`, `tauri-plugin-process`, `tauri-plugin-single-instance`, `simplelog`.
- Entire Node/JS/TS/CSS toolchain (`package.json` & `package-lock.json`).
- `cargo tree --workspace -e normal,build` reports **0** matches for `tauri`, `wry`, `webview2`, `tao` and **0** duplicate `wgpu`/`winit` versions.

## 10. Existing Command Count
**114** registered Tauri commands across 13 command files (verified via recursive scan and `generate_handler!`).

## 11. Migrated Command Count
**114 / 114 accounted for** in `docs/COMMAND_MAPPING.md`:
- **112** extracted into typed Rust service/platform methods in `psm-services` / `psm-platform`.
- **1** replaced by native implementation (`open_popout_window` → `apps/desktop/src/windows.rs::WindowRegistry`).
- **1** retired with documented justification (`log_frontend_debug` → native `tracing`).

## 12. Remaining Command Count
**0** unmapped Tauri commands (note: interactive UI wiring for Phases 5–17 screens is scheduled per roadmap; commands remain extracted in `psm-services`).

## 13. Event Migration Summary
All **12** unique legacy emitted events (`desktop-notification`, `discord-bot-status-changed`, `in-app-notification`, `install-log`, `install-progress`, `install-tick`, `rcon-status`, `restore-progress`, `server-crash-loop`, `server-lifecycle`, `server-log`, `server-update-available`) are mapped in `docs/EVENT_MAPPING.md` and converted through `ServiceContext::emit_legacy` into typed `psm_core::AppEvent` variants over a bounded broadcast `EventBus` (default capacity 512).

## 14. Database Compatibility Results
- Exact Tauri v2 path preserved (`BaseDirs::data_dir().join("com.palworld.servermanager").join("palworld_manager.db")`).
- Silent DB rename/replace on error removed; corrupt/locked DBs are preserved untouched and surface errors with a Retry button.
- `crates/database/tests/compatibility.rs`: **23 / 23 passed** (14 ported v1.11.0 tests + 9 tests covering all 12 compatibility scenarios: fresh DB, legacy fixture, read servers, read settings, schema migration, idempotent repeats, 5s locked DB error, corrupt DB preservation, missing parent dirs, Unicode paths, paths with spaces, partial migration & WAL-safe online `backup_to` snapshot).
- On this host, no real `%APPDATA%\com.palworld.servermanager\palworld_manager.db` existed; all tests used synthetic temp directories.

## 15. Application Startup Results (Windows Live Smoke Test)
Executed `target\debug\palworld-server-manager.exe --safe-mode` with `PSM_DATA_DIR_OVERRIDE` pointing to a temp directory:
- Window visible at **1,416 ms** (`1400×900`, min `1024×640`, centered, native decorations `true`, embedded icon loaded).
- WGPU initialized on **Intel(R) UHD Graphics 730** via **Vulkan** (`Bgra8UnormSrgb`, `MSAAx4`).
- Backend initialization complete in **832 ms** (`servers=0`, `safe_mode=true`, temp `palworld_manager.db` created).
- Second instance exited cleanly within 5 s with exit code `0` (`Another instance is already running; exiting duplicate launch`).
- Graceful `WM_CLOSE` exited cleanly within 8 s with exit code `0` (`Shutting down manager background services (PalServers remain untouched)`).

## 16. Test Results
Full `cargo test --workspace -j 2`: **103 passed, 0 failed, 0 ignored** (Windows host):
- `psm-core`: 7 passed
- `psm-database` (`tests/compatibility.rs`): 23 passed
- `psm-platform`: 2 passed
- `psm-services` (lib): 63 passed (17 Unix-only `#[cfg(unix)]` tests of the 80 ported tests compile/run on Linux CI)
- `psm-services` (`tests/hub_lifecycle.rs`): 2 passed
- `psm-theme`: 1 passed
- `psm-ui`: 0 tests
- `psm-desktop`: 5 passed (re-verified after `PSM_DATA_DIR_OVERRIDE` logging patch)

## 17. Formatting Results
`cargo fmt --all -- --check`: **PASS (exit 0)**.

## 18. Clippy Results
`cargo clippy --workspace --all-targets -j 2 -- -D warnings`: **PASS (exit 0, 0 warnings)** across all 7 crates (re-verified on `psm-desktop` after the logging override edit).

## 19. Release Build Results
`cargo build --release -p psm-desktop -j 2`: **PASS (exit 0, 4 m 06 s incremental rebuild after `PSM_DATA_DIR_OVERRIDE` logging fix)** — `target\release\palworld-server-manager.exe` (**25.37 MB**). Note: release manifest preserves `requireAdministrator` (per approved plan), so non-elevated automated launch was run on the `asInvoker` debug binary.

## 20. Performance Measurements (Reference Host — Honest Figures)
- **Host:** Windows 11 Pro `10.0.26300`, 11th Gen Intel Core i5-11400 @ 2.60 GHz, Intel UHD Graphics 730, 15.8 GB RAM.
- **Measured on debug build (`unoptimized + debuginfo`, `--safe-mode`):**
  - Window visible: `1,416 ms`
  - Backend init: `832 ms`
  - Working set (3 s post-launch): `212.3 MB`
  - CPU time/sec during 2 s window right after backend init: `0.1562 s/s` (note: includes post-init WGPU first-frame settle; release-build idle CPU/RAM not yet measured without UAC elevation).
- No fabricated release benchmarks are reported.

## 21. Remaining Legacy References
- `crates/services/src/hub.rs:31` doc comment referencing `tauri::AppHandle` (historical context only).
- `crates/platform/src/updater.rs` constants preserving historical updater endpoint/pubkey metadata for Phase 17/19.
- `scripts/extract_i18n.py` and `scripts/translate_i18n.py` retained for Phase 17 Fluent migration reference.
- `.github/workflows/release.yml` paused notice file.

## 22. Remaining Risks
- `reqwest 0.12.28` (via `serenity 0.12.5`) and `reqwest 0.13.6` (direct) coexist in `Cargo.lock`.
- `windows-sys` `0.52.0`, `0.61.2`, and `0.101.0` coexist transitively.
- `iced` `image` feature pulls `rav1e`, `exr`, `tiff` codecs, inflating compile time and binary size (optimization target for Phase 18).
- 6 legacy WebView2 `localStorage` keys (`debug_mode`, `app_language`, `palworld_auto_update`, `suppressDonationAlert`, `lastDonationAlertTime`, `rcon_autoconnect_${id}`) cannot be auto-imported; mapped to SQLite keys in `psm_core::settings`.
- Three legacy modules (`backup_ops.rs`, `config_service.rs`, `server_service.rs`) still import `rusqlite` directly for 3 inherited SQL queries; move into `psm-database` during Phases 5/8/12.

## 23. Known Issues / Platform Gaps
- Linux build/runtime and 17 `#[cfg(unix)]` service tests + 3 `#[ignore]` `real_install_lifecycle.rs` tests could not be executed on this Windows host (`.github/workflows/ci.yml` covers `ubuntu-latest`).
- Local `Inter`, `JetBrains Mono` fonts and `Lucide` SVG icons are not yet bundled (Phase 2).
- Tray hide/restore event loop integration is scaffolded in `psm-platform::tray` and scheduled for Phase 4.
- Release binary (`requireAdministrator`) was not launched under UAC in this automated session.
- `crates/services/src/installation_manager.rs` still creates 3 regexes inside a retry loop (`#[allow(clippy::regex_creation_in_loops)]`); hoist in Phase 7.

## 24. Exact Commands to Run the Application
```bash
cargo run -p psm-desktop
cargo run -p psm-desktop -- --safe-mode
cargo build --release -p psm-desktop
```

## 25. Phase 2 Handoff Contract
Phase 2 (**Design System**) should:
1. Read `AGENTS.md`, `docs/PHASE_STATUS.md`, and `docs/UI_GUIDELINES.md`.
2. Add local `Inter` + `JetBrains Mono` font files under `assets/fonts/` (with SIL OFL licenses in `assets/licenses/`) and local `Lucide` SVGs under `assets/icons/lucide/`.
3. Expand `crates/theme` and `crates/ui` with full Liquid Glass frosted surfaces (keeping `DarkOpaqueFallback`), custom inputs/dropdowns/modals/toasts/tabs/cards, hover/press/focus states, keyboard navigation, and idle-free animations.
4. Keep business logic, SQL, and OS calls out of `crates/ui` and `apps/desktop/src/views/`.
5. Do not start Phase 3+ feature screens until Phase 2 verification completes.
