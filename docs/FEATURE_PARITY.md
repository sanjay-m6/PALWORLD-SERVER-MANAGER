# Feature Parity Matrix

Status values: `COMPLETE`, `PARTIAL`, `BLOCKED`, `NOT STARTED`.

| Area | Legacy v1.11.0 | Native Backend Status | Native UI Status | Phase |
| --- | --- | --- | --- | --- |
| Cargo workspace & Tauri removal | Tauri 2 + React 19 | COMPLETE | COMPLETE (Phase 1 foundation) | 1 |
| Design system (Liquid Glass + Fluent) | Tailwind CSS | N/A | PARTIAL (tokens + minimal Phase 1 widgets; full system Phase 2) | 2 |
| Startup splash & recovery UI | React splash + progress | COMPLETE (`bootstrap.rs` + safe DB error path) | PARTIAL (init status + retry banner) | 3 |
| App shell (custom title bar, sidebar, tray) | Frameless WebView + tray | COMPLETE (validated window state + event-driven `SystemTray` + `PlatformCapabilities`) | COMPLETE (custom title bar, collapsible glass sidebar, toolbar, command palette, notifications, status bar, `shell-preview`; live Windows Snap hover not hooked in Iced 0.14) | 4 |
| Dashboard | `Dashboard.tsx` | COMPLETE (`server_service`, `system_analyzer`, `ServiceHub::host_and_process_snapshot`, `disk_space_snapshot`) | PARTIAL (production Dashboard complete with overview stats, CPU/RAM charts, cards/list, filters, quick actions, health alerts, activity, operations, prefs, `dashboard-preview`, 30 Windows WGPU PNGs inspected; live managed-`PalServer` process metrics/stop/restart pending real server installation) | 5 |
| Server creation & import wizard | `CreateServer.tsx` | COMPLETE (`directory_validation`, `server_import`, `server_registration`, `Database::register_server_tx`, `ini_parser` quote/BOM fix) | PARTIAL (unified `CreateLocal` / `ImportExisting` / `RegisterRemote` wizard inside `Route::CreateServer`, pinned `68px` footer, solid confirmation overlays, `wizard-preview`, 30 Windows WGPU PNGs inspected; live SteamCMD install handoff Phase 7, interactive OS RFD click & elevated release / Linux runtime unverified) | 6 |
| SteamCMD & installation manager | `installation_manager.rs`, `steamcmd.rs` | COMPLETE (`steamcmd_engine`, `installation_engine`, hardened `InstallationManager` queue/verification/recovery, `update_manager` static regex + remote guard) | PARTIAL (`Route::Installations` workspace complete with SteamCMD setup, preflight, active card, stage timeline, transfer chart, bounded console, queue, history, diagnostics, recovery, solid confirmation modals, active-install exit guard, Phase 6 handoff enabled, `installation-preview`, 35 Windows WGPU PNGs; live SteamCMD download / real Palworld install / Linux & elevated release runtime unverified) | 7 |
| Server lifecycle & overview | `process_manager.rs`, `server_lifecycle.rs` | COMPLETE (extracted, lifecycle separated) | Read-only server list only | 8 |
| Configuration editor & presets | `config_generator.rs`, `ini_parser.rs` | COMPLETE (extracted) | NOT STARTED | 9 |
| RCON console, live logs & pop-outs | `rcon.rs`, `log_watcher.rs`, `WebviewWindow` | COMPLETE (extracted; `WindowRegistry` descriptor ready) | NOT STARTED | 10 |
| Player management, bans & whitelist | `access_control.rs`, `rcon.rs` | COMPLETE (extracted) | NOT STARTED | 11 |
| Backups, restore & migration | `backup_service.rs`, `commands/backup.rs` | COMPLETE (extracted + WAL online backup helper) | NOT STARTED | 12 |
| Automated scheduler | `scheduler.rs` | COMPLETE (extracted + cancellable `tokio::select!`) | NOT STARTED | 13 |
| Mod manager (local, online, Workshop, UE4SS) | `system.rs`, `workshop.rs`, `compatibility.rs` | COMPLETE (split across 4 focused modules) | NOT STARTED | 14 |
| Network & firewall | `network.rs`, `firewall.rs` | COMPLETE (extracted) | NOT STARTED | 15 |
| Discord bot & webhooks | `discord_bot.rs`, `commands/discord.rs` | COMPLETE (extracted) | NOT STARTED | 16 |
| Settings, i18n, startup & updates | `SettingsView.tsx`, `i18n.ts`, updater | PARTIAL (DB settings + Windows startup + updater metadata; 7 langs exported JSON) | NOT STARTED | 17 |
| Native optimization & accessibility | N/A | NOT STARTED | NOT STARTED | 18 |
| Production packaging & native updater | `release.yml` (Tauri) | NOT STARTED (`ci.yml` added; `release.yml` paused) | NOT STARTED | 19 |
