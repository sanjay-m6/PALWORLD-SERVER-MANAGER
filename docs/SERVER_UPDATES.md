# Server Updates & Safe Validation/Repair (Phase 7)

## Update Discovery (`crates/services/src/update_manager.rs`)
- Checks SteamCMD API build ID for the server's persisted `branch` against local `appmanifest_2394010.acf` (`buildid` extracted with `steamcmd_engine::parser::parse_manifest_build_id`).
- Honest states (`UpdateStatusBadge`): `Unknown`, `Checking`, `UpToDate`, `UpdateAvailable`, `Failed(reason)`. A failed check never reports `Up to date`.
- `run_update` now guards against `is_remote = 1` server rows.

## Update vs Validation & Repair
- **Ordinary Update (`OperationKind::UpdateServer`):** omits SteamCMD `validate` flag to reduce risk to custom/modded files; requires explicit confirmation modal; blocked while the server is running.
- **Validation & Repair (`OperationKind::ValidateAndRepair`):** appends `validate`; presents explicit destructive-impact confirmation disclosing that SteamCMD may replace modified official files while preserving `Saved/` and `PalWorldSettings.ini`.
- **No silent wipes or scheduled auto-updates in Phase 7** (scheduled update orchestration belongs to Phase 13).
