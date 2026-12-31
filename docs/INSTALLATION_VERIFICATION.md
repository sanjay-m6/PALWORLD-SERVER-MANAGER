# Installation Verification (Phase 7)

Module: `crates/services/src/installation_engine/verification.rs`.

Completion is **never** declared purely from `100%` progress or exit code `0` alone. `verify_installation` checks:
- Dedicated server executable (`PalServer.exe` / `PalServer.sh` / Linux shipping script) exists on disk.
- Child process exited cleanly (`exit_code == 0`).
- Zero contradictory fatal SteamCMD errors were observed.
- If `steamapps/appmanifest_2394010.acf` exists, verifies App ID `2394010` matches and extracts `buildid` via static regex.
- Missing first-run `PalWorldSettings.ini` or `SaveGames` does **not** fail verification of a fresh install (recorded accurately as `"First-run config pending initial launch"`).
- Never launches `PalServer` merely to verify installation.

## Readiness Persistence & Import Provenance
- On verified completion, `server_install_readiness_{id}` transitions to `installation_verified` **unless** it was `existing_detected`, preserving import provenance.
- Existing `PalWorldSettings.ini` and `SaveGames` directories are never overwritten or deleted during verification.
