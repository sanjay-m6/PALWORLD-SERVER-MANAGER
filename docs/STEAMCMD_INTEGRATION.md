# SteamCMD Integration & Command Construction (Phase 7)

## Official References
- Palworld Dedicated Server Steam App ID: **`2394010`** (`+login anonymous`).
- Official Valve installer URLs (HTTPS, TLS verification always enabled):
  - Windows: `https://steamcdn-a.akamaihd.net/client/installer/steamcmd.zip`
  - Linux: `https://steamcdn-a.akamaihd.net/client/installer/steamcmd_linux.tar.gz`
  - macOS: `https://steamcdn-a.akamaihd.net/client/installer/steamcmd_osx.tar.gz`

## Native Argument Construction (`steamcmd_engine/arguments.rs`)
Passed as separate `OsString` entries directly to `tokio::process::Command::args` (zero shell concatenation, zero `cmd.exe /C`, zero manual quoting):
- Fresh install: `+force_install_dir <dir> +login anonymous +app_update 2394010 [-beta <key>] validate +quit`
- Ordinary update: omits `validate` so custom/modded files aren't blindly replaced.
- Validate & repair: explicitly confirmed, appends `validate`.
- `validate_branch` rejects leading `-`/`+`, whitespace, or invalid chars and never silently falls back to `"public"` when a custom branch fails.

## Discovery (`steamcmd_engine/detection.rs`)
Targeted checks only (never recursively scans drives or launches executables):
1. User-configured `steamcmd_path` (errors honestly when invalid; never silently downloads over a bad custom path).
2. Application-managed `<data_dir>/steamcmd/steamcmd.{exe,sh}`.
3. Well-known platform locations.
4. `PATH` environment variable.

Handles spaces, Unicode paths, broken symlinks, directories, unsupported filenames, and Unix execute permissions.

## Staged Bootstrap (`steamcmd_engine/bootstrap.rs`)
- Triggered only by explicit user action (**Install SteamCMD** on Windows). Never runs silently on startup or route open.
- Enforces HTTPS, maximum archive size (`256 MiB`), entry count (`1024`), single-file limit (`128 MiB`), total uncompressed limit (`512 MiB`), rejects absolute paths, `..` traversal, Windows roots, NUL bytes, symlinks, and hardlinks.
- Extracts into a unique staging directory inside the parent folder and cleans only staging on failure.
- **Honest disclosure:** Valve does not publish a detached cryptographic checksum alongside the installer URLs; the UI explicitly avoids claiming signature verification.
- On Linux, automatic `sudo` / package-manager invocation is intentionally omitted; users install via their distro package manager and select the binary with **Browse Existing**.
