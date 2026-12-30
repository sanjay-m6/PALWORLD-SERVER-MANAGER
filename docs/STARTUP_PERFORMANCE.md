# Startup Performance & Measurements (Phase 3)

> **Platform Separation Note:** Phase 2 baseline numbers were captured on **Windows 11 Pro (`Intel UHD Graphics 730`, debug build)**. Phase 3 measurements below were captured on **Linux Ubuntu 24.04 (`4 vCPU`, `15 GB RAM`, Xvfb `:99`, WGPU Vulkan `llvmpipe` software renderer, `rustc 1.100.0`)**. Debug and release measurements are kept strictly separate.

## Debug Build Live Smoke Runs (`PSM_DATA_DIR_OVERRIDE`, temp dir)

| Run | Mode | First Frame | Backend Init | Main Handoff | Single-Instance | Settled RSS | Idle CPU |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | `--safe-mode` (cold) | `1,139 ms` | `34 ms` | `1,140 ms` | `0 ms` | `195.2 MB` | `0.0029 s/s` (3.5s) |
| 2 | `--safe-mode` (warm) | `1,058 ms` | `34 ms` | `1,058 ms` | `0 ms` | `194.8 MB` | `0.0000 s/s` (3.5s) |
| 3 | Normal | `1,002 ms` | `30 ms` | `1,153 ms` | `0 ms` | `207.1 MB` (peak `223.7 MB`) | `0.1029 s/s`* |

*\*During debug normal run 3, a duplicate-instance launch ran inside the 3.5s CPU sampling window.*

## Release Build Benchmark (3 Runs Each, 4s Post-Handoff Idle Window)

Binary: `target/release/palworld-server-manager` (`41,599,400` bytes / `39.67 MiB` Linux x86_64 ELF, `opt-level = 3`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`).

### `--safe-mode` (3 runs)
| Metric | Run 1 | Run 2 | Run 3 | Median | Range |
| --- | ---: | ---: | ---: | ---: | ---: |
| Backend init | `34 ms` | `29 ms` | `31 ms` | **`31 ms`** | `29–34 ms` |
| First frame visible | `506 ms` | `399 ms` | `453 ms` | **`453 ms`** | `399–506 ms` |
| Main window handoff | `506 ms` | `399 ms` | `453 ms` | **`453 ms`** | `399–506 ms` |
| Settled RSS | `157.1 MB` | `157.6 MB` | `156.3 MB` | **`157.1 MB`** | `156.3–157.6 MB` |
| Idle CPU (4s settle) | `0.0000 s/s` | `0.0000 s/s` | `0.0000 s/s` | **`0.0000 s/s`** | `0.0000–0.0000 s/s` |

### Normal Mode (3 runs)
| Metric | Run 1 | Run 2 | Run 3 | Median | Range |
| --- | ---: | ---: | ---: | ---: | ---: |
| Backend init | `34 ms` | `34 ms` | `32 ms` | **`34 ms`** | `32–34 ms` |
| First frame visible | `474 ms` | `461 ms` | `451 ms` | **`461 ms`** | `451–474 ms` |
| Main window handoff | `627 ms` | `609 ms` | `593 ms` | **`609 ms`** | `593–627 ms` |
| Settled RSS | `190.5 MB` | `190.1 MB` | `190.1 MB` | **`190.1 MB`** | `190.1–190.5 MB` |
| Idle CPU (4s settle) | `0.0000 s/s` | `0.0000 s/s` | `0.0000 s/s` | **`0.0000 s/s`** | `0.0000–0.0000 s/s` |

Duplicate-instance launch during release normal run 1 exited immediately (`rc = 0`) and logged `"Another instance is already running; exiting duplicate launch"`.

## Key Optimizations Delivered in Phase 3
1. **Eliminated duplicate SQLite migration pass:** `ServiceHub::from_database` reuses the already-migrated primary `Database` and opens `InstallationManager`'s secondary connection via `Database::open_secondary` (no second `run_migrations`).
2. **Removed redundant double `sysinfo` full refresh:** Replaced `System::new_all(); sys.refresh_all();` with lightweight `System::new_with_specifics(RefreshKind::nothing())` + `refresh_memory()` + `refresh_cpu_list(...)`.
3. **Deferred noncritical background work:** Full orphan process enumeration, scheduler loop, server auto-start, and Discord bot start after main-window handoff inside `ServiceHub::start_deferred_services()`.
4. **Single-artwork splash loading:** Only `pal2.jpeg` is decoded off-thread during splash; `pal1.jpeg` blurred backdrop generation waits until main-window handoff, and `splash_artwork` is dropped immediately after handoff.
5. **Cached decoded RGBA app icon:** `main_logo_handle()` decodes `assets/icons/icon.png` once in `OnceLock<image::Handle>`, preventing per-frame PNG re-decoding.
6. **Zero idle animation loop:** `SplashAnimations::release_all()` clears every track after handoff (`tick_subscription()` returns `Subscription::none()`), confirmed by `0.0000 s/s` release idle CPU.

## Not Yet Measured
- **Windows 11 release/debug runtime timings & PE binary size:** Host is Linux Ubuntu 24.04; Windows `requireAdministrator` release manifest (`apps/desktop/build.rs`) was preserved untouched and should be verified on a Windows 11 host.
- **Cold-cache disk startup on large populated v1.11.0 databases / high-DPI fractional scaling (`125%`, `150%`, `200%`).**
