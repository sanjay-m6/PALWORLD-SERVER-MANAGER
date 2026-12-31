# Navigation & Routing (Phase 4)

## Typed Route Model (`apps/desktop/src/navigation.rs`)
All navigation uses typed `Route` and `ServerSection` enums backed by `Route::descriptor()`. No free-form route strings are passed through shell logic.

### Global Sidebar Sections
| Group | Route | Availability | Target Phase |
| --- | --- | --- | --- |
| Workspace | `Dashboard` | Available (real monitoring, charts, cards/list, quick actions, alerts, prefs) | — |
| Workspace | `Servers` | Partial (read-only inventory; toolbar & empty-state Create Server wired) | 8 |
| Workspace | `CreateServer` | Available (`Route::CreateServer`, unified `CreateLocal` / `ImportExisting` / `RegisterRemote` wizard) | — |
| Management | `Installations` | Available (`Route::Installations`, SteamCMD discovery/setup, queue, preflight, console, chart, history, recovery) | — |
| Management | `Backups` | Unavailable | 12 |
| Management | `Scheduler` | Unavailable | 13 |
| Community | `Mods` (Mod Manager) | Unavailable | 14 |
| Community | `Discord` | Unavailable | 16 |
| System | `ActivityLogs` | Unavailable | 10 |
| System | `NetworkAndFirewall` | Unavailable | 15 |
| Application (Bottom) | `Settings` | Partial (shell prefs, appearance/backdrop toolbar actions) | 17 |
| Application (Bottom) | `Help` | Available | — |
| Application (Bottom) | `About` | Available | — |

### Contextual Server Navigation (`Route::ServerDetail { server_id, section }`)
Selecting a server exposes contextual sub-sections inside the sidebar without polluting the global rail:
`Overview` (read-only metadata), `Configuration`, `Rcon`, `Players`, `Backups`, `Mods`, `Logs`, `Scheduler`, `Firewall`, and `Discord`.

## Navigation History & Validation (`apps/desktop/src/shell/routing.rs`)
- Bounded to `64` back/forward entries (`MAX_HISTORY_ENTRIES`).
- Suppresses consecutive duplicate routes and clears forward history upon new navigation.
- Validates `ServerDetail` against live `AppState::servers`; removed or unknown server IDs redirect cleanly to `Route::Servers` with a user-visible notice.
- Includes `UnsavedChangesGuard` ready for future editor phases; intercepts dirty navigation away from `Route::CreateServer` with the solid `"Discard server setup?"` confirmation overlay (also dismissible via `Escape`).

## Breadcrumbs & Global Toolbar
- Breadcrumbs render `>` separators between every segment, make valid ancestors clickable, truncate long server names with tooltips (`22` chars in sidebar header, `18`/`32` chars in toolbar), and collapse intermediate segments to `...` in Compact mode.
- The global search trigger appears in the custom title bar on wide/standard viewports (`>= 1180px`, `text_scale < 1.2`) and moves into the toolbar on smaller, large-text, or native-decorated layouts—never duplicated simultaneously.
- Route toolbar actions (`ToolbarActionId`): `Dashboard` declares `DashboardRefresh`, `DashboardPreferences`, and enabled `CreateServer` (routes to `Route::CreateServer`); `Servers` declares `CreateServer` and `OpenDataFolder`; `CreateServer` declares `BackToServers`; `Installations` declares `InstallRefresh`, `InstallSteamCmdSetup`, and `InstallRunDiagnostics`; `Settings` declares `CycleAppearance` and `OpenBackgroundMenu`; `Help` declares `OpenDataFolder`; `ServerDetail` declares `BackToServers`.
