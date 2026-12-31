# Installation Performance & Bounds (Phase 7)

## Architectural Protections
- Zero blocking SteamCMD execution, archive extraction, directory scans, or SQLite writes on the UI thread.
- Single `ServiceHub` and single Tokio runtime shared across all tasks.
- Constant regexes compiled once via `OnceLock<Regex>`.
- Progress event emission throttled (`PROGRESS_EMIT_MIN_INTERVAL = 220ms`, ~4.5 Hz cap) to avoid UI thrash.
- UI poll tick (`750ms`) activates **only** when `Route::Installations` is visible and unhidden; backend job execution continues unaffected when hidden or in tray.
- `BoundedConsoleBuffer` enforces both line (`3,000`) and byte (`1.5 MiB`) ceilings plus `4,096`-byte single-line truncation and CR-progress coalescing.
- `TransferTracker` history capped at `180` points; desktop chart series capped at `120` points.
- `installation_history` display capped at `100` rows per filter query; raw console streams are never written into SQLite recovery rows.

## Measured Test Observations
- Synthetic stress unit test (`buffer_enforces_line_and_byte_caps_coalesces_progress_and_redacts`) verifies 1,000 rapid lines + 12 KiB single line stay strictly within caps with CR coalescing and redaction.
- Synthetic child-process test (`drains_stdout_and_stderr_concurrently_and_supports_cancellation`) verifies real OS stdout/stderr concurrency and clean kill cancellation.
- Full-scale multi-GB real network SteamCMD downloads and live Windows memory curves under real Steam traffic remain unmeasured (deferred until user-authorized live installation testing).
