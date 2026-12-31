# Remote Server Registration (Phase 6)

## Scope & Honest Capabilities
`WizardMode::RegisterRemote` registers an existing remotely hosted Palworld dedicated server inside `servers` (`is_remote = 1`, `install_path = ""`) without requiring a local folder.
- Local process controls (Start/Stop/Restart), local elevation (`run_as_admin`), `auto_start`, `auto_restart`, and `Engine.ini` GC tuning (`optimize_ram`) are disabled/ignored for remote profiles.
- Remote servers are excluded from local port collision checks both in `assess_ports` and inside `Database::register_server_tx`; duplicate detection checks normalized `(LOWER(TRIM(host)), game_port)`.

## Host Validation (`apps/desktop/src/server_wizard/validation.rs`)
- Accepts valid IPv4, IPv6, and DNS hostnames.
- Rejects blank hosts, wildcards/unspecified addresses (`ip.is_unspecified()`, e.g. `0.0.0.0` and `::`), and invalid URL/whitespace input.

## Bounded Connectivity Test (`test_remote_endpoint`)
- Optional, user-initiated only (never runs automatically on typing or registration).
- Uses `PalworldRestApiClient::get_server_info()` wrapped in a `4s` `tokio::time::timeout`.
- Reports typed outcomes (`RemoteTestStatus`): `NotTested`, `Connected(info)`, `AuthFailed`, `TimedOut`, `Unavailable(redacted_err)`, `UnsupportedProtocol`.
- Never scans networks, never tries multiple credentials, and redacts error strings via `psm_core::redact::redact_sensitive_text`.
- Allows registering as an unverified remote profile when connectivity cannot be tested immediately; emits `AppEvent::RemoteServerRegistered { server_id, name, verified }`.
