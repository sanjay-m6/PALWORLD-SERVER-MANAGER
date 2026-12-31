# Server Creation Wizard (Phase 6)

## Overview
Phase 6 implements a unified, multi-step native Rust wizard rendered inside the existing Phase 4 application shell at `Route::CreateServer`. Both `ToolbarActionId::CreateServer` (on `Dashboard` and `Servers`) and the Dashboard empty-state `"Create Server"` button route to this single workflow.

## Setup Modes (`WizardMode`)
1. **Create New Server (`CreateLocal`)** — 8 steps: `SelectMethod` → `Identity` → `Directory` → `Branch` → `Network` → `Gameplay` → `Security` → `FinalReview` → `Registering` → `Completed`.
2. **Import Existing Server (`ImportExisting`)** — 7 steps: `SelectMethod` → `DetectExisting` → `ImportReview` → `Branch` → `Network` → `Security` → `FinalReview` → `Registering` → `Completed`.
3. **Connect Remote Server (`RegisterRemote`)** — 4 steps: `SelectMethod` → `RemoteConnection` → `Security` → `FinalReview` → `Registering` → `Completed`.

## Separation of Registration vs Installation
Registration saves server metadata in SQLite only. It never:
- Creates or deletes server directories.
- Writes `PalWorldSettings.ini` or `Engine.ini`.
- Downloads SteamCMD or Palworld dedicated server files.
- Alters firewall rules, port forwarding, or OS startup entries.
- Launches `PalServer` automatically.

## Layout & Ergonomics
- Constrained centered width (`1140px`), `220px` left vertical stepper (replaced by a compact step header at `1024×640`), `14px` setup method cards, and a pinned `68px` footer (`Cancel`, `Back`, `Continue` / final action) kept reachable via independent inner scrolling (`views/shell/mod.rs` skips outer scroll for `Route::CreateServer`).
- Dirty drafts are guarded by `UnsavedChangesGuard` with the solid (`a = 1.0`) `"Discard server setup?"` overlay (also dismissible via `Escape`).
- Method switching and preset overwrites over custom values prompt explicit confirmation before clearing entered fields.
