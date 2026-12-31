# Startup Architecture (Phase 3)

## Overview
Palworld Server Manager uses a **single native Iced 0.14.0 + WGPU 27.0.1 window** that opens in compact borderless splash configuration (`600 × 340` logical px; `520 × 300` compact fallback), executes real staged initialization off the UI thread, and transitions seamlessly into the **Phase 4 production application shell** (`1400 × 900`, `min_size: 1024 × 640`, custom frameless title bar on Windows/X11 or native decoration fallback on Wayland/unsupported hosts, resizable).

Shell preferences (window geometry, sidebar state, last valid route, close policy, background policy) load inside Stage 4 (`LoadingPreferences`) using the already-opened database—zero duplicate DB initialization or `ServiceHub` reconstruction.

This eliminates duplicate taskbar icons, duplicate visible windows, secondary processes, and redundant WGPU adapters/devices.

## Module Layout
```text
apps/desktop/src/startup/
  mod.rs            Public re-exports and LaunchOptions (--safe-mode, --compact-splash)
  stage.rs          StartupStage enum, ordering guarantees, A/B/C service classification table
  state.rs          StartupState, WindowPhase, StartupMachine (attempt IDs, stale rejection, retry/cancel guards)
  progress.rs       Honest StartupProgress & monotonic ProgressTracker (no fake percentages)
  timing.rs         StartupTimings (monotonic per-stage durations & slow-stage hint threshold)
  recovery.rs       StartupErrorKind, StartupFailure, sanitized diagnostics formatter
  first_launch.rs   LaunchContext & pure classification rules
  copy.rs           Centralized localization-ready startup copy (en/es/de/it/ru/zh/ta with English fallback)
  animation.rs      SplashAnimations built strictly on psm_ui::animation (overlapping, interruptible, zero-idle)
  transition.rs     Window geometry, monitor clamping, splash/recovery/main window settings
  coordinator.rs    Real async initialization pipeline stream + safe cancellation cleanup
  preview.rs        Feature-gated (--features startup-preview) isolated preview & 15-shot capture harness

apps/desktop/src/views/
  splash.rs         Compact WPS-inspired Liquid Glass splash presentation view
  startup_error.rs  Accessible recovery view reusing psm-ui widgets
  foundation.rs     Existing Phase 2 foundation destination (preserved)
```

`apps/desktop/src/bootstrap.rs` is retained strictly as a thin compatibility re-export over `startup::coordinator` so there is zero duplicated bootstrap logic.

## Typed State Machine & Attempt Safety
`StartupMachine` tracks:
- `Preparing`, `InitializingRenderer`, `LoadingResources`, `ResolvingPaths`, `OpeningDatabase`, `ApplyingMigrations`, `LoadingPreferences`, `InitializingServices`, `LoadingServerInventory`, `PreparingMainWindow`, `Ready`, `RecoverableFailure`, `FatalFailure`, `Cancelling`, `ShuttingDown`.
- `WindowPhase`: `SplashActive` → `SplashExiting` → `MainEntering` → `MainReady`.
- **Attempt IDs:** Every launch/retry increments `active_attempt_id`. Late `Progress`, `Ready`, `Failed`, or `PreferencesLoaded` events belonging to older, cancelled, or completed attempts are discarded safely (if a stale `Ready` carries a `ServiceHub`, that hub is shut down immediately).
- **Single Active Attempt:** `begin_retry()` refuses new retries while an attempt is in flight or cancelling/shutting down.
- **No UI DB Ownership:** Views receive read-only `SplashViewModel` / `RecoveryViewModel` structs and emit typed `Message` variants.

## First-Launch Classification
`LaunchContext` distinguishes:
- `FirstLaunch` — Brand-new database created on this launch with no prior records or marker.
- `ExistingInstallation` — One or more server records exist.
- `ExistingInstallationWithoutServers` — Prior database file, user records, configured settings, or `first_launch_completed = "true"` marker exists with zero registered servers.
- `SafeMode` — Launched with `--safe-mode` (or safe-mode continuation).
- `Recovery` — Database/storage/service initialization failed (never misclassified as `FirstLaunch`).
- `DevelopmentPreview` — Isolated `--features startup-preview` / `--features ui-gallery` runs.

The minimal settings key `first_launch_completed` (`crates/core/src/settings.rs`) is written only on genuine `FirstLaunch` runs so existing user databases are not unnecessarily modified.

## Single-Instance Protection & Cancellation
- `InstanceGuard::try_acquire(APP_IDENTIFIER)` executes before Iced initialization. Duplicate launches exit cleanly with code `0` without constructing SQLite connections or backend workers.
- Cancellation (top-right close button, OS close request, or `Escape` during splash/recovery) flips `CancelHandle`, transitions `StartupMachine` to `Cancelling`, clears splash animations and artwork, shuts down any partially constructed `ServiceHub`, releases `InstanceGuard` on process exit, and leaves running `PalServer` processes untouched.
