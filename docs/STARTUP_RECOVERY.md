# Startup Recovery & Safe Mode (Phase 3)

## Database Safety Guarantees
- Uses `com.palworld.servermanager` and `palworld_manager.db` via `psm_platform::AppPaths` (honoring `PSM_DATA_DIR_OVERRIDE`).
- Preserves WAL mode, `busy_timeout = 5000`, `synchronous = NORMAL`, `foreign_keys = ON`, idempotent schema migrations, and online backups.
- Never creates a second database, never replaces a failing database with an empty one, and never automatically renames or deletes a corrupted file.

## Error Classification & Recovery Eligibility

| `StartupErrorKind` | Code | Retry | Continue in Safe Mode | Open Data Folder |
| --- | --- | --- | --- | --- |
| `DatabaseLocked` | `DB_LOCKED` | Yes | **No** (never bypass DB lock) | If folder exists |
| `DatabaseCorrupt` | `DB_CORRUPT` | Yes | **No** (never bypass corruption) | If folder exists |
| `DatabaseUnsupportedSchema` | `DB_SCHEMA_UNSUPPORTED` | No | **No** | If folder exists |
| `DatabaseInterruptedMigration` | `DB_MIGRATION_FAILED` | Yes | **No** | If folder exists |
| `PermissionDenied` | `PERMISSION_DENIED` | Yes | **No** | If folder exists |
| `FilesystemInvalid` | `FILESYSTEM_INVALID` | Yes | **No** | If folder exists |
| `DiskSpaceFull` | `DISK_FULL` | Yes | **No** | If folder exists |
| `RequiredResourceMissing` | `REQUIRED_RESOURCE_MISSING` | Yes | **No** | If folder exists |
| `ServiceInitFailed` | `SERVICE_INIT_FAILED` | Yes | **Yes** | If folder exists |
| `OptionalResourceFailed` | `OPTIONAL_RESOURCE_FAILED` | Yes | **Yes** (auto-fallback) | If folder exists |
| `RendererFailed` | `RENDERER_FAILED` | No | **No** (uses OS alert fallback) | If folder exists |
| `Unexpected` | `UNEXPECTED_STARTUP_ERROR` | Yes | **No** | If folder exists |

## Recovery Surface (`apps/desktop/src/views/startup_error.rs`)
- Expands window cleanly (`600 × 396` collapsed, `600 × 532` with technical details expanded, scaled for `text_scale`).
- Displays error icon, clear title, calm non-destructive description, primary `Retry` button, `Continue in Safe Mode` only when safe, `Copy diagnostics`, `Open data folder` (when path exists), and `Exit`.
- Expandable technical details show all 8 diagnostic fields with generous scroll height (`148px`) and zero clipping.
- `psm_core::redact::redact_sensitive_text` redacts Discord webhook tokens, `Authorization: Bearer <token>`, passwords, API keys, and bot tokens before displaying or copying diagnostics.

## Safe Mode Behavior (`--safe-mode`)
- Uses `AppearanceMode::DarkOpaqueFallback` (`Level4OpaqueFallback`) — disables artwork and blurred backdrop.
- Displays a compact amber `Safe Mode` badge in the splash top-right and preserves `(Safe Mode)` window title.
- Skips `SchedulerService`, `DiscordBotService`, and server auto-start.
- Does **not** overwrite or reset saved user appearance or server preferences.

## Renderer Failure Fallback
Panics or failures occurring before Iced can render invoke `psm_platform::ui_alerts::show_fatal_error` (native `MessageBoxW` on Windows, stderr elsewhere) without attempting GPU error rendering or looping restarts.
