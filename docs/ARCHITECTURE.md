# Architecture — Palworld Server Manager (Native Rust)

## Overview

Palworld Server Manager 2.0 replaces the Tauri 2 + React 19 + WebView stack (preserved at tag `v1.11.0` / commit `800c7fe`) with a fully native Rust Cargo workspace rendered through **Iced 0.14 + WGPU**.

No JavaScript runtime, Node.js toolchain, Vite bundler, WebView2/WebKit, localhost IPC server, or WebSocket bridge exists in the active application. External game/service protocols (Palworld RCON, Palworld REST API, SteamCMD, Discord Serenity/webhooks, Nexus/CurseForge/Modrinth HTTP APIs) remain intact.

## Workspace Crates & Dependency Direction

```text
apps/desktop (psm-desktop)
  ├── crates/ui (psm-ui) ────────────► crates/theme (psm-theme)
  │                                └──► crates/core (psm-core)
  ├── crates/services (psm-services) ─► crates/database (psm-database) ─► crates/core
  │                                └──► crates/platform (psm-platform) ─► crates/core
  ├── crates/database
  ├── crates/platform
  ├── crates/theme
  └── crates/core
```

### Strict Boundary Rules

| Crate | Package | Responsibilities | Forbidden Imports |
| --- | --- | --- | --- |
| `crates/core` | `psm-core` | Domain models, DTOs, typed `AppError`, typed `AppEvent` + bounded `EventBus`, settings key constants, secret redaction, input validation | `iced`, `rusqlite`, `rfd`, `tray-icon`, `wgpu`, Tauri |
| `crates/platform` | `psm-platform` | `AppPaths` (Tauri-compatible `com.palworld.servermanager`), `InstanceGuard`, `FileDialogs` (`rfd`), `open_folder`/`open_external_url`, Windows startup registry, `SystemTray` scaffold, `DesktopNotifier`, updater config metadata, Windows `MessageBoxW` alert | `iced`, `rusqlite`, Tauri |
| `crates/database` | `psm-database` | SQLite access (`rusqlite` bundled + backup API), WAL config, `schema.sql`, idempotent migrations, repositories, consistent WAL-safe snapshots | `iced`, `psm-services`, `psm-platform`, Tauri |
| `crates/services` | `psm-services` | All 16 migrated backend services + extracted command-module services, `ServiceHub` composition, centralized `SystemMonitor`, cancellable `SchedulerService`, bounded `LogWatcherService`, graceful shutdown | `iced`, Tauri |
| `crates/theme` | `psm-theme` | Design tokens (colors, typography, spacing, radii, borders, opacity, animation durations), `AppearanceMode` (`DarkLiquidGlass` / `DarkOpaqueFallback`), Iced theme mapping | `rusqlite`, `psm-services`, `psm-platform` |
| `crates/ui` | `psm-ui` | Reusable Iced widgets (surfaces, badges, buttons, empty/error states, section headers) with zero business logic | `rusqlite`, `psm-services`, `psm-platform` |
| `apps/desktop` | `psm-desktop` | Binary `palworld-server-manager`, tracing/logging, panic hook, `--safe-mode`, single-instance lock, Iced + WGPU app bootstrap, `Message`/`State`/`Navigation`/`Subscriptions`/`Windows`, views | Direct SQL queries, direct OS process spawning |

## Runtime & Concurrency Model

- Iced runs with the `tokio` feature so async tasks execute on a shared Tokio runtime rather than spawning ad-hoc runtimes per call.
- `ServiceHub` is constructed with `Arc::new_cyclic`, holding `Weak<ServiceHub>` inside background services (`ProcessManager`, `SchedulerService`, `UpdateManager`, `DiscordBotService`, `ServerLifecycleService`) to prevent reference cycles and allow clean shutdown.
- Blocking operations (SQLite, `sysinfo` full process refresh, ZIP/TAR backup compression/extraction, large file I/O) run off the UI thread via `tokio::task::spawn_blocking`.
- High-frequency telemetry/progress updates flow through a bounded `EventBus` (`tokio::sync::broadcast`, fixed capacity) and UI subscriptions apply bounded ring buffers and coalescing so idle CPU stays low and logs never grow unbounded.
- No `std::sync::MutexGuard` is held across `.await` points.

## Lifecycle Separation & Safe Shutdown

- Closing the manager **never** terminates running Palworld dedicated server processes.
- On close request:
  1. `ShutdownRequested` is broadcast via `ServiceHub::shutdown()`.
  2. Scheduler loop stops promptly via `tokio::sync::watch` cancellation (no stuck 60-second sleep).
  3. Active log watchers stop via cancellation flags/tokens.
  4. Discord bot shuts down gracefully if running.
  5. Active installation/backup cancellation signals are documented and respected without abruptly corrupting game server state.
  6. Database handle drops cleanly once services release references.
  7. Managed `PalServer` processes continue running unaffected.

## Release Profile Note

`[profile.release]` preserves `opt-level = 3`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true` from v1.11.0. Because `panic = "abort"` disables stack unwinding in release builds, `psm-desktop` relies on `Result` error propagation plus a panic hook (logging + Windows `MessageBoxW` fallback) rather than `std::panic::catch_unwind`.

## Multi-Window Strategy

Tauri's `WebviewWindowBuilder` (`open_popout_window`) is replaced by a native window registry in `apps/desktop/src/windows.rs`. Phase 1 registers the descriptor model; full pop-out console/log windows will be rendered natively in Phase 10.
