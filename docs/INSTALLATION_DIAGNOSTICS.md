# Installation Diagnostics (Phase 7)

- **Read-only guarantee:** `InstallationManager::run_diagnostics` no longer writes `.perms_check.tmp` into user server folders and no longer fabricates `firewall_status: "configured"`.
- Returns honest offline-safe fields:
  - `steam_status`: `"not probed (offline-safe)"`
  - `internet_ping`: `"not probed"`
  - `write_permissions`: `"unverified (read-only check)"`
  - `firewall_status`: `"not checked"`
  - `disk_space`: measured from `sysinfo::Disks` (`healthy` / `low` / `critical` / `unknown`)
  - `steamcmd_status`: live `SteamCmdDiscovery` status label
- `diagnose_failure` translates 10+ failure classes (missing SteamCMD, permission denied, low disk, unsupported branch, auth/login failure, network/Steam timeout, running server, file/DB lock, cancelled, verification failure, unexpected exit code) into actionable, secret-redacted summaries.
