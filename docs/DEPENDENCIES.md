# Dependencies & Asset Licenses

## Added Native Crates (Phase 1)

| Crate | Version | Purpose |
| --- | --- | --- |
| `iced` | `0.14.0` | Native Rust UI framework (`wgpu`, `crisp`, `tokio`, `image`, `x11`, `wayland`, `linux-theme-detection`) |
| `rfd` | `0.18.0` | Native OS file and folder dialogs (replaces `tauri-plugin-dialog`) |
| `open` | `5.4.5` | Open local folders and allowed `http`/`https` URLs (replaces `tauri-plugin-opener`) |
| `directories` | `6.0.0` | Cross-platform `BaseDirs::data_dir()` matching Tauri v2 `app_data_dir()` |
| `single-instance` | `0.3.3` | Prevent duplicate manager instances (replaces `tauri-plugin-single-instance`) |
| `tray-icon` | `0.29.0` | System tray icon abstraction (replaces Tauri tray module; full UI wiring in Phase 4) |
| `muda` | `0.22.3` | Native tray/popup menu definitions paired with `tray-icon` |
| `image` | `0.25.10` (`png` only) | Decode embedded PNG app icon to RGBA for Iced native window icon |
| `tracing` | `0.1.45` | Structured diagnostics and logging facade |
| `tracing-subscriber` | `0.3.24` | Log formatting & env filtering |
| `winresource` | `0.1.34` (build, Windows) | Embed `icon.ico` and Windows application manifest (`ComCtl32 v6`, `perMonitorV2`, UTF-8) |

## Preserved Backend Crates (from v1.11.0 `src-tauri/Cargo.toml`)
`tokio`, `futures-util`, `serde`, `serde_json`, `thiserror`, `anyhow`, `log`, `rusqlite` (`bundled`, `backup`), `ini`, `sysinfo`, `regex`, `chrono`, `reqwest`, `zip`, `tar`, `flate2`, `bytes`, `cron`, `walkdir`, `notify`, `uuid`, `base64`, `local-ip-address`, `lazy_static`, `sha2`, `hex`, `urlencoding`, `serenity`, `windows-sys`, `libc`, `tempfile` (dev).

## Removed Dependencies (Tauri & Web Stack)
- **Rust:** `tauri`, `tauri-build`, `tauri-plugin-opener`, `tauri-plugin-dialog`, `tauri-plugin-updater`, `tauri-plugin-process`, `tauri-plugin-single-instance`, `simplelog` (replaced by `tracing` + `tracing-subscriber`).
- **Node/JS/CSS (entire `package.json` & `package-lock.json`):** `react`, `react-dom`, `typescript`, `vite`, `tailwindcss`, `postcss`, `autoprefixer`, `zustand`, `react-router-dom`, `recharts`, `lucide-react`, `date-fns`, `@headlessui/react`, `@hello-pangea/dnd`, `react-hot-toast`, `clsx`, `tailwind-merge`, `@tauri-apps/*`, `vitest`, `webdriverio`, `@wdio/*`, `@testing-library/*`, `eslint*`, `jsdom`.

## Future Optional Dependencies (Deferred Until Needed)
- `fluent` / `fluent-bundle` (Phase 17 localization)
- `resvg` (Phase 2 when local Lucide SVG icons are bundled)
- `rust-embed` (only if asset count justifies compile-time directory embedding)
- `criterion` (Phase 18 performance benchmarking)
