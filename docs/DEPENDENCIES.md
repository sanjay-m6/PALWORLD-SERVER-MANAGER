# Dependencies & Asset Licenses

## Phase 2 Changes
- `iced` (`0.14.0`): updated features to `["wgpu", "crisp", "tokio", "image-without-codecs", "svg", "canvas", "advanced", "x11", "wayland", "linux-theme-detection"]` (adds `resvg`/`usvg` for local SVG rendering and `canvas` for charts; switches `"image"` → `"image-without-codecs"` to avoid pulling `rav1e`, `exr`, and `tiff` codecs).
- `image` (`0.25.10`): expanded features from `["png"]` to `["png", "jpeg"]` for decoding `assets/backgrounds/pal1.jpeg` (cached Level 2 pre-blurred backdrop) and saving dev gallery screenshots.
- `psm-ui`: added `image = { workspace = true }`.
- `psm-desktop`: added optional feature `ui-gallery = []` (zero extra crates).
- **Lockfile:** `cargo tree --workspace -e normal,build` confirms **0** `tauri`/`wry`/`webview2`/`tao`, **single** `wgpu v27.0.1`, **single** `winit v0.30.13`.

## Added Native Crates (Phase 1)

| Crate | Version | Purpose |
| --- | --- | --- |
| `iced` | `0.14.0` | Native Rust UI framework (`wgpu`, `crisp`, `tokio`, `image-without-codecs`, `svg`, `canvas`, `advanced`, `x11`, `wayland`, `linux-theme-detection`) |
| `rfd` | `0.18.0` | Native OS file and folder dialogs (replaces `tauri-plugin-dialog`) |
| `open` | `5.4.5` | Open local folders and allowed `http`/`https` URLs (replaces `tauri-plugin-opener`) |
| `directories` | `6.0.0` | Cross-platform `BaseDirs::data_dir()` matching Tauri v2 `app_data_dir()` |
| `single-instance` | `0.3.3` | Prevent duplicate manager instances (replaces `tauri-plugin-single-instance`) |
| `tray-icon` | `0.29.0` | System tray icon abstraction (Phase 4 wiring) |
| `muda` | `0.22.3` | Native tray/popup menu definitions paired with `tray-icon` |
| `image` | `0.25.10` (`png`, `jpeg`) | Decode PNG app icon / JPEG backdrop and save dev screenshots |
| `tracing` | `0.1.45` | Structured diagnostics and logging facade |
| `tracing-subscriber` | `0.3.24` | Log formatting & env filtering |
| `winresource` | `0.1.34` (build, Windows) | Embed `icon.ico` and Windows manifest (`ComCtl32 v6`, `perMonitorV2`, UTF-8, `requireAdministrator` in release) |

## Preserved Backend Crates (from v1.11.0)
`tokio`, `futures-util`, `serde`, `serde_json`, `thiserror`, `anyhow`, `log`, `rusqlite` (`bundled`, `backup`), `ini`, `sysinfo`, `regex`, `chrono`, `reqwest`, `zip`, `tar`, `flate2`, `bytes`, `cron`, `walkdir`, `notify`, `uuid`, `base64`, `local-ip-address`, `lazy_static`, `sha2`, `hex`, `urlencoding`, `serenity`, `windows-sys`, `libc`, `tempfile` (dev).

## Known Transitive Duplications (Unchanged from Phase 1)
- `reqwest 0.12.28` (via `serenity`) alongside `reqwest 0.13.6` (direct).
- `windows-sys` (`0.52.0`, `0.61.2`, `0.101.0` transitively).

## Local Assets & Licenses
See `assets/licenses/THIRD_PARTY_NOTICES.md` for Inter v4.1 (OFL-1.1), JetBrains Mono v2.304 (OFL-1.1), and Lucide v1.96.0 (ISC).
