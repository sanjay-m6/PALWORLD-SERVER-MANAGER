# Wizard Security & Data Preservation (Phase 6)

## Core Guarantees
- **Read-only import:** Zero writes, deletes, renames, INI rewrites, Steam manifest edits, or binary executions during detection and parsing.
- **DB-only registration:** Zero directory creation, file writes, SteamCMD downloads, firewall edits, OS startup edits, or automatic `PalServer` launches.
- **SQL safety:** `Database::register_server_tx` uses `TransactionBehavior::Immediate` and strictly parameterized queries (`params![]`), preventing SQL injection and race-condition duplicate registrations.
- **No fabricated defaults:** Missing or malformed `AdminPassword` stays absent (`None` / `false`), never defaulting to `"admin"`.

## Credential Handling & Redaction
- `admin_password` and `server_password` are masked by default in input controls (explicit reveal toggle).
- Review summaries and import summaries display `"Configured (masked)"` or `"Not configured"` — never raw password text.
- `SanitizedDraftSnapshot` strictly excludes password fields.
- `AppEvent::ServerRegistered`, `AppEvent::ServerImported`, and `AppEvent::RemoteServerRegistered` carry only non-sensitive metadata (`server_id`, `name`, `branch` / `verified`).
- Remote endpoint probe failures are sanitized via `psm_core::redact::redact_sensitive_text`.
- **Known limitation (honestly disclosed in UI & docs):** Passwords stored in SQLite `servers.admin_password` / `servers.server_password` are **not encrypted at rest** in `v2.0.0-alpha.1` (preserved for compatibility with v1.11.0 schema).

## Filesystem & Process Safety
- `normalize_install_path` + component-aware `paths_overlap` reject filesystem roots, regular files, unrelated non-empty folders, and overlaps with existing registered servers.
- Import directory scanning caps child directory traversal to 1 non-symlink level (64 entries) and upward traversal to 5 levels, never following arbitrary symlink chains or scanning full drives.
- Previews and automated tests operate strictly inside `tempfile::tempdir()` or in-memory synthetic fixtures (`--features wizard-preview`).
