# Shell Performance Measurements (Phase 4)

All measurements were captured honestly on the actual Windows host using isolated temporary directories (`PSM_DATA_DIR_OVERRIDE`). No fabricated benchmarks are recorded.

## Host Environment
- **OS:** Windows (x86_64), WGPU `27.0.1` (`Bgra8UnormSrgb` / `PreMultiplied`), Winit `0.30.13`, Iced `0.14.0`
- **Release Binary (`target\release\palworld-server-manager.exe`):** `32,249,856` bytes (**`30.76 MiB`**), `opt-level = 3`, LTO, `strip = true`, Windows `requireAdministrator` manifest preserved.

## Live Windows Smoke Measurements (Unoptimized Debug Build, `asInvoker`)
*Note: Release `.exe` carries `requireAdministrator` and was intentionally not elevated automatically during automated checks (per `AGENTS.md` test safety rules).*

| Run | Mode | Working Set (t1 → t2) | Settled Idle CPU | Notes |
| --- | --- | --- | --- | --- |
| Safe mode (`--safe-mode`) | Isolated temp DB | `149.97 MB` (3s, mid-init) → `306.41 MB` (7s) | `0.6719 s/s` *(during startup/GPU init)* | `opening_database=55ms`, `migrations=0ms`, `prefs=0ms`, `init_services=527ms`, `inventory=8ms`, `single_instance=0ms`, `first_frame=3554ms`, `main_handoff=4094ms`; clean shutdown & `DB_CREATED=True` |
| Normal mode | Isolated temp DB | `313.18 MB` (8s) → `312.05 MB` (13s) | **`0.0000 s/s`** *(5s settled window)* | `init_services=325ms`, `inventory=8ms`, `first_frame=2947ms`, `main_handoff=3433ms`, `Native system tray initialized`, scheduler started & stopped cleanly on `CloseMainWindow` |

## Zero-Idle & Bounded Resource Design
- `ShellAnimations` uses `psm_ui::animation::AnimationRegistry` (bounded `MAX_ACTIVE_ANIMATIONS = 256`), returns `Subscription::none()` when idle, and pauses while hidden to tray.
- `NavigationHistory` capped at `64` entries; `NotificationCenter` capped at `200` non-critical entries + `32` pinned critical errors; `ToastQueue` capped at `5` visible toasts.
- Toast timer runs only when non-persistent toasts are visible; persistence debounce timer runs only while settings are dirty.
- System tray event forwarding uses `mpsc::channel(32)` awaited asynchronously (zero polling).
- Blurred `pal2.jpeg` backdrop is decoded and blurred once lazily post-handoff; Lucide SVGs and logo RGBA handle are cached in `OnceLock`.

## Not Measured in This Session
- Elevated release-mode startup latency / working set (skipped to avoid triggering UAC elevation automatically).
- Frame-time histograms during interactive 60 FPS sidebar/drawer drag animations and multi-cycle tray hide/restore memory profiling (require interactive manual desktop session).
- Linux Xvfb/Wayland runtime verification of the Phase 4 shell.
