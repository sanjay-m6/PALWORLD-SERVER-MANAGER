# System Tray & Close Policy (Phase 4)

## Implementation (`crates/platform/src/tray.rs`)
- Powered by existing `tray-icon 0.29.0` and `muda 0.22.3` (zero Tauri/WebView dependencies).
- Constructed on the main UI thread once after entering the main window (skipped in `--safe-mode`).
- Event-driven forwarding via `MenuEvent::set_event_handler` and a `Once`-installed `TrayIconEvent::set_event_handler` routing through a replaceable `Mutex<Option<mpsc::Sender<TrayEvent>>>` (capacity `32`) — zero polling timers.
- Cleaned up on shutdown (`Drop` clears the sender, detaches `MenuEvent` handler, and hides the tray icon).

## Context Menu
- Show Palworld Server Manager
- Hide to Tray
- *(separator)*
- Open Server List
- Open Notification Center
- *(separator)*
- About
- Exit Manager

No unimplemented server actions (`Start All` / `Stop All`) are exposed in the tray menu.

## Close, Hide, Minimize & Exit Rules
- **Default policy:** `ClosePolicy::ExitManager` (closing the window shuts down manager background services gracefully).
- **Optional policy:** `ClosePolicy::HideToTray` (configurable in Settings only while `TrayStatus::Available`).
- **Recovery guarantee (`SHELL RULE 11`):** `resolve_close_decision` always falls back to `ExitManager` when the tray is unavailable; the app can never strand itself hidden without a tray icon.
- **Hide to tray:** Sets `window::Mode::Hidden`, pauses shell animations, leaves `ServiceHub` and background workers running, and never stops game servers.
- **Restore from tray:** Sets `window::Mode::Windowed`, unminimizes, focuses, resumes animations, and preserves route/history without replaying splash or reinitializing SQLite/`ServiceHub`.
- **Explicit Exit:** Always shuts down manager workers (flushing pending shell preferences first), drops tray and `InstanceGuard`, and **never** terminates independently running `PalServer` processes.

## Platform Notes
- **Windows:** Native tray initialization compiled and tested via unit tests and live app execution (interactive Windows taskbar right-click menu capture requires manual desktop verification; see `docs/PHASE_04_REPORT.md`).
- **Linux:** Hosts without a tray host fail `TrayIconBuilder::build()` gracefully into `TrayStatus::Unavailable(reason)` with normal close behavior.
