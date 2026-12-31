# Notification Center & Toasts (Phase 4)

## Architecture (`apps/desktop/src/shell/notifications.rs` & `views/shell/notification_center.rs`)
- Subscribes to the existing bounded `EventBus` through `subscriptions.rs` (zero duplicate event listeners).
- Session-only bounded memory model:
  - Non-critical history capped at `MAX_HISTORY_ENTRIES = 200`.
  - Active critical errors stored separately (capped at `MAX_CRITICAL_ERRORS = 32`) and preserved across `Clear history`.
- Deduplicates repeated entries sharing a `dedup_key`, incrementing `repeat_count` (`×N`).
- Redacts tokens, passwords, bearer headers, API keys, and Discord webhook URLs via `psm_core::redact::redact_sensitive_text`.
- Filters out noisy high-frequency progress/log/metric events (`InstallationLog`, `SystemMetricsUpdated`, etc.).
- Avoids showing both a transient toast and a native OS notification for the same `AppEvent::Notification { desktop: true, .. }`.
- Safe mode suppresses Discord status notifications and transient info toasts.

## UI Drawer & Toast Rendering
- `380px` right-side overlay drawer (clamped safely on compact viewports), accessible via the title-bar bell button or `Ctrl+Shift+N`.
- Uses solid elevated surface fill (`alpha = 1.0`) to eliminate WGPU linear-sRGB ghosting of bright text underneath the drawer and toasts.
- Supports severity filters (`All`, `Errors`, `Warnings`, `Info`), `Mark read`, `Mark all read`, `Dismiss`, `Clear history`, and route navigation when an entry carries a valid `Route`.
- Reuses `psm_ui::components::overlays::ToastQueue` / `toast_stack` anchored bottom-right above the `30px` status bar; toast timer runs only while non-persistent toasts exist and the window is visible.
