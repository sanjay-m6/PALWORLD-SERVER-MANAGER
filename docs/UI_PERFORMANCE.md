# UI Performance & Resource Measurements (Phase 2)

## Reference Host
- **OS:** Windows 11 Pro `10.0.26300`
- **CPU / GPU / RAM:** 11th Gen Intel Core i5-11400 @ 2.60 GHz · Intel UHD Graphics 730 (WGPU Vulkan, `Bgra8UnormSrgb`) · 15.8 GB RAM
- **Toolchain:** `rustc 1.99.1` / `cargo 1.99.1` (`stable-x86_64-pc-windows-msvc`)

## Debug Build Live Smoke Test (`--safe-mode`, temp `PSM_DATA_DIR_OVERRIDE`)

| Metric | Phase 1 Baseline (Debug) | Phase 2 Measured (Debug) |
| --- | ---: | ---: |
| Window visible latency | `1,416 ms` | `508 ms` |
| Backend + SQLite init | `832 ms` | `356 ms` |
| Working set (idle, post-init) | `212.3 MB` | `201.6 MB` → `199.8 MB` |
| Idle CPU (4s settle window) | `0.1562 s/s` | `0.0000 s/s` |
| Graceful `WM_CLOSE` exit | `0` | `0` |

## Release Artifact Comparison (Windows)

| Metric | Phase 1 Release | Phase 2 Release |
| --- | ---: | ---: |
| Executable size (`target\release\palworld-server-manager.exe`) | `25.37 MB` | `30.70 MB` (`32,194,048` bytes) |
| Runtime launch tested | Not tested (requires `requireAdministrator`) | Not tested (requires `requireAdministrator`) |

The +5.33 MB increase reflects embedded local font families (`Inter` v4.1 + `JetBrains Mono` v2.304 ≈ 2.49 MB), 83 Lucide v1.96.0 SVGs, `assets/backgrounds/pal1.jpeg` backdrop artwork, and `resvg`/`usvg`/`lyon` (SVG + Canvas rendering).

## Resource & Architecture Safeguards
- **Fonts:** Registered once before frame 1 via `bundled_fonts()`; never reloaded per route change.
- **Icons:** Parsed once and cached in `OnceLock<HashMap<Icon, svg::Handle>>`.
- **Backdrop Blur:** Downsampled (`320×180`) `fast_blur(12.0)` runs once on `tokio::task::spawn_blocking` and caches in `OnceLock`.
- **Animations:** `AnimationRegistry` is strictly capped (`MAX_ACTIVE_ANIMATIONS = 256`), prunes finished tweens immediately, and emits `Subscription::none()` when idle.
- **Toasts:** `ToastQueue` caps visible toasts at `MAX_VISIBLE_TOASTS = 5`.
- **Data Tables:** Bounded visible row slice (max 100 rows rendered per page).

## Not Yet Measured
- Elevated release runtime startup/RSS on Windows (manifest keeps `requireAdministrator`).
- Frame-time histograms / Criterion benchmarks and repeated-dialog leak profiling (scheduled for Phase 18).
- Linux X11 / Wayland runtime behavior (host is Windows 11).
