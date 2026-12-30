# Startup Pipeline & Service Lifecycle (Phase 3)

## Critical vs Deferred vs Optional Work

| Work Item | Class | Notes |
| --- | --- | --- |
| CLI args, logging (`psm.log`), panic hook, `InstanceGuard` | **A — Required before ready** | Protects single-instance ownership and catches fatal panics before window creation. |
| Bundled fonts (`Inter`, `JetBrains Mono`) & decoded RGBA app icon | **A — Required before ready** | Registered/cached once before frame 1. |
| `AppPaths` resolution & directory validation (`PSM_DATA_DIR_OVERRIDE` aware) | **A — Required before ready** | Fails loudly without modifying invalid paths. |
| `Database::open_only` (WAL, `busy_timeout = 5000`, `synchronous = NORMAL`, `foreign_keys = ON`) | **A — Required before ready** | Never deletes, renames, or replaces failing DB files. |
| `Database::run_migrations` | **A — Required before ready** | Runs once on primary connection (secondary installer connection skips duplicate migration pass). |
| Preferences (`language`, `theme`, `reduced_motion`) & `has_existing_user_data()` | **A — Required before ready** | Missing optional keys fall back cleanly. |
| `ServiceHub::from_database` & read-only server inventory | **A — Required before ready** | Uses lightweight `System::new_with_specifics(RefreshKind::nothing())` + memory/CPU list only (no double `refresh_all()`). |
| Orphan `PalServer` process scan & log watcher restore | **B — Deferred after ready** | Moved off critical splash path into `ServiceHub::start_deferred_services()`. |
| `SchedulerService` (60s cron loop) | **C — Optional / off in safe mode** | Guarded by `background_started: AtomicBool` and `shutdown_rx`; disabled in `--safe-mode`. |
| Server auto-start pass | **C — Optional / off in safe mode** | Runs after main window handoff; disabled in `--safe-mode`. |
| `DiscordBotService` connection | **C — Optional / off in safe mode** | Network integration never delays splash readiness; disabled in `--safe-mode`. |
| Splash artwork (`pal2.jpeg`) off-thread crop & directional scrim | **C — Optional / off in safe mode** | Never blocks frame 1; degrades to solid dark surface when absent/safe mode/HC/reduced transparency. |
| Main-window blurred backdrop (`pal1.jpeg`) | **C — Optional / off in safe mode** | Lazily computed only after splash handoff so startup never decodes two background JPEGs simultaneously. |

## Progress Delivery Rules
- `startup::coordinator::run_attempt_stream` executes over a bounded channel (`capacity = 32`).
- Intermediate `StartupEvent::Progress` updates use non-blocking `try_send` so rapid updates coalesce without backpressuring startup.
- Terminal events (`Ready`, `Failed`, `Cancelled`) use `.send(...).await` so completion or failure outcomes can never be dropped.
- Progress fractions track real stage completion (`index / TOTAL_WORK_STAGES`), never exceed `0.99` before `Ready`, clamp monotonically inside an attempt, and reset explicitly on retry.
- **Zero artificial delays** exist in production startup (`coordinator.rs`).

## Delayed Startup Handling
While an attempt is actively running, a low-frequency 1 Hz subscription checks `StartupTimings::is_stage_slow(now)` (threshold: `4 s`). If exceeded, the splash displays `"This is taking longer than usual."` while keeping the real current stage visible and cancellation accessible. Valid migrations are never aborted mid-statement. Once startup finishes, fails, or cancels, the 1 Hz check subscription is removed (`Subscription::none()`).
