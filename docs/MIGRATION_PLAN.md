# Migration Plan — Legacy v1.11.0 to Native Rust 2.0

## Baseline & Recovery
- Legacy baseline: tag `v1.11.0`, commit `800c7fe08f7c0879046884940c83729db96ba2cc`.
- Recovery: the complete legacy Tauri 2 + React 19 source remains permanently inspectable via `git show v1.11.0:<path>` or `git checkout v1.11.0` in a separate worktree.

## Controlled Removal Sequence (Phase 1)
1. **Step A:** Complete audit inventory (114 commands, 16 services, 12 emitted events, 6 `localStorage` keys, 94 Rust unit tests + 3 integration tests, assets, i18n).
2. **Step B:** Create root Cargo workspace and 7 crates (`psm-core`, `psm-database`, `psm-platform`, `psm-services`, `psm-theme`, `psm-ui`, `psm-desktop`).
3. **Step C:** Extract existing Rust backend from `src-tauri/src/` into `crates/core`, `crates/database`, `crates/platform`, and `crates/services`.
4. **Step D:** Replace all Tauri APIs (`tauri::State`, `AppHandle`, `app.emit`, `app.path()`, `tauri::async_runtime`, `WebviewWindowBuilder`) with typed Rust interfaces and `EventBus`.
5. **Step E:** Compile and test native backend crates (`cargo test -p psm-core -p psm-database -p psm-platform -p psm-services`).
6. **Step F:** Build and launch native Iced + WGPU foundation app (`psm-desktop`).
7. **Step G:** Run 12-scenario SQLite database compatibility test suite against synthetic fixtures.
8. **Step H:** Copy reusable assets into `assets/` and export legacy `i18n.ts` strings (`locales/legacy/`) + `palDatabase.ts` (`assets/data/pal_database.json`).
9. **Step I:** Verify tag `v1.11.0` points to `800c7fe08f7c0879046884940c83729db96ba2cc`.
10. **Step J:** Remove obsolete build/runtime files (`src-tauri/`, `package.json`, `package-lock.json`, `index.html`, `vite.config.ts`, `tailwind.config.js`, `postcss.config.js`, `tsconfig.json`, `tsconfig.node.json`, `e2e/`, `public/`, `src/`).

## Legacy `src/` File Responsibility Mapping

| Legacy file | Target native location / Phase |
| --- | --- |
| `src/App.tsx` | `apps/desktop/src/app.rs` & `bootstrap.rs` (Phase 1 shell; Phase 3 splash) |
| `src/lib/tauri.ts` | Replaced by typed `psm-services` + `psm-core::events::EventBus` (Phase 1) |
| `src/stores/useAppStore.ts` | `apps/desktop/src/state.rs` (Phase 1 core; grown per phase) |
| `src/components/layout/TitleBar.tsx` | Phase 4 native custom title bar |
| `src/components/layout/Sidebar.tsx` | Phase 4 collapsible navigation sidebar |
| `src/components/views/Dashboard.tsx` (81 KB) | Phase 5 (split into focused dashboard modules) |
| `src/components/views/CreateServer.tsx` (33 KB) | Phase 6 server creation wizard |
| `src/components/views/ServerDetail.tsx` (157 KB) | Phase 8–16 decomposed workspace tabs |
| `src/components/views/SettingsView.tsx` (38 KB) | Phase 17 application settings |
| `src/components/tabs/ConfigEditor.tsx` (90 KB) | Phase 9 configuration editor |
| `src/components/tabs/RconConsole.tsx` (35 KB) | Phase 10 RCON console |
| `src/components/tabs/LogsTab.tsx` (19 KB) | Phase 10 live log viewer |
| `src/components/tabs/PlayersTab.tsx` (26 KB) | Phase 11 player management & access control |
| `src/components/tabs/BackupsTab.tsx` (35 KB) | Phase 12 backups & migration |
| `src/components/tabs/SchedulerTab.tsx` | Phase 13 scheduler |
| `src/components/tabs/ModsTab.tsx` (106 KB) | Phase 14 mod manager |
| `src/components/tabs/FirewallTab.tsx` (18 KB) | Phase 15 network & firewall |
| `src/components/tabs/DiscordTab.tsx` (33 KB) | Phase 16 Discord integration |
| `src/components/ui/*` | Phase 2–4 native `psm-ui` widgets & overlays |
| `src/lib/i18n.ts` (288 KB) | Exported to `locales/legacy/<lang>/strings.json` (Fluent migration in Phase 17) |
| `src/lib/palDatabase.ts` | Exported to `assets/data/pal_database.json` |
| `src/lib/debug.ts` | Replaced by `tracing` diagnostics (Phase 1) |
| `src/hooks/useInstallPipelineVisibility.ts` | Phase 7 installation view state |
| `src/styles/globals.css` | Replaced by `crates/theme` tokens (Phase 1–2) |

## Browser `localStorage` Migration Plan

All 6 keys found in the legacy frontend lived inside WebView2/WebKit `localStorage`, which is **not** reliably readable by the native Rust binary across platforms/installs without launching a WebView. We therefore **do not claim** automatic migration of those 6 browser-only preferences. Instead, Phase 1 defines canonical SQLite `settings` keys in `psm_core::settings`:

| Legacy `localStorage` key | Native SQLite `settings` key | Default | Notes |
| --- | --- | --- | --- |
| `debug_mode` | `debug_mode` | `"false"` | User can re-toggle in Settings (Phase 17) or via env var `RUST_LOG` |
| `app_language` | `language` | `"en"` | Already seeded in `schema.sql` (`settings.key = 'language'`) |
| `palworld_auto_update` | `auto_update` | `"false"` | User-configurable in Phase 17 |
| `suppressDonationAlert` | `suppress_donation_alert` | `"false"` | User-configurable in Phase 17 |
| `lastDonationAlertTime` | `last_donation_alert_time` | `""` | Ephemeral UI timer |
| `rcon_autoconnect_${serverId}` | `rcon_autoconnect_${serverId}` | `"true"` | Per-server preference (Phase 10) |

Users upgrading from v1.11.0 keep 100% of their servers, configs, backups, schedules, installation history/recovery, Discord configs, and SQLite settings automatically; only the 6 browser-local UI preferences revert to defaults until re-selected (or imported via a future optional helper).

## Remaining Legacy Files Retained Outside Active Build

- `scripts/extract_i18n.py` and `scripts/translate_i18n.py`: retained for reference until Fluent `.ftl` tooling is finalized in Phase 17.
- `.github/workflows/release.yml`: kept with automatic push-to-`main` Tauri publishing disabled (`workflow_dispatch` only with notice) to preserve historical signing/updater metadata until Phase 19 native packaging replaces it.
- `CONTRIBUTING.md`, `LICENSE`: preserved.
