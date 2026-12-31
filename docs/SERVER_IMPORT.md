# Existing Server Import (Phase 6)

## Strictly Read-Only Guarantee
`psm_services::server_import::detect_and_parse_installation` performs read-only filesystem inspection only. It never creates, deletes, renames, moves, reformats, or executes any file inside the selected installation directory, world saves, INI files, or Steam manifests.

## Supported Input Paths
Users can browse or paste:
- Server root directory (e.g., `D:\PalworldServers\MyServer`).
- Dedicated server executable (`PalServer.exe` / `PalServer.sh`).
- Configuration folder (`Pal/Saved/Config/WindowsServer` or `LinuxServer`).
- `PalWorldSettings.ini`.

Resolution checks the target directory, walks upward at most 5 levels, or performs a single-level non-symlink child scan (capped at 64 entries) looking for a recognized dedicated server executable.

## Detection States (`InstallationDetectionKind`)
- `ValidWithConfig`, `ValidWithoutConfig`, `ValidNoSavedWorld` (importable)
- `AlreadyRegistered` (matched via component-aware normalized path against local rows; offers direct link to existing registration)
- `Partial`, `MissingExecutable`, `ConfigOnly`, `Invalid`

## INI & Steam Manifest Parsing
- `psm_services::ini_parser::parse_palworld_settings` strips UTF-8 BOM (`\u{FEFF}`) and tracks quoted strings (`in_quotes` + `\"` escapes) so descriptions containing commas parse intact.
- Tracks field origin (`Imported`, `Missing`, `DefaultSuggestion`, `Attention`) and counts unknown keys preserved untouched in the original file.
- Never invents `"admin"` when `AdminPassword` is missing or malformed (unlike legacy `extended_details::parse_existing_server_config`).
- Passwords are displayed strictly as `Configured (masked)` in import review and final review.
- Reads `steamapps/appmanifest_2394010.acf` read-only for `buildid` and `BetaKey`; missing `BetaKey` sets `branch_detected_unknown = true` so the user confirms the branch explicitly.

## Verification
Unit tests in `crates/services/src/server_import.rs` snapshot every byte of a synthetic tree (BOM, CRLF, quoted commas, `Level.sav`, custom note, `appmanifest_2394010.acf`) before and after import and assert exact equality.
