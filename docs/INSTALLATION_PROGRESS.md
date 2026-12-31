# Installation Progress, Transfer Stats & Console (Phase 7)

## Once-Compiled Output Parser (`steamcmd_engine/parser.rs`)
- All regexes compile once via `OnceLock<Regex>` (legacy loop compilation removed).
- Handles `Update state (0x..) <state>, progress: <pct> (<dl> / <total>)`, `[ 42.5%] Downloading update (.. KB/MB/GB)`, stage transitions without percentages, warnings, fatal Steam errors, and authoritative `Success! App '2394010' ...`.
- Rejects `NaN`, `Inf`, `< 0`, `> 100`, and unknown byte units without fabricating values; malformed lines remain visible as sanitized `DiagnosticLine` output.
- Unrelated lines containing `"success"` never emit `SuccessSignal`.

## Honest Transfer Metrics (`installation_engine/metrics.rs`)
- Rolling 6-sample average using monotonic `Instant` deltas (`>= 0.2s`), decaying to `0` after `5s` silence.
- Resets cleanly on counter drops or sleep jumps (`>= 30s`).
- ETA is shown (`—` otherwise) **only** during `Downloading` when `bytes_total` is known, remaining > 0, at least 2 rate samples exist, and speed >= `1 KiB/s`.
- Overall progress is capped below `100%` (`Downloading <= 85%`, `Verifying <= 97%`) until verification and DB finalization pass.

## Bounded Live Console (`installation_engine/buffer.rs`)
- Per-server `BoundedConsoleBuffer` capped at `3,000` lines **and** `1.5 MiB` total bytes (`4,096` bytes max per line).
- Coalesces consecutive carriage-return progress updates and redacts credentials (`+login <user> <pass>` → `[REDACTED]`, plus `psm_core::redact::redact_sensitive_text`).
- UI console (`views/installations/console.rs`) uses `JetBrains Mono 13px`, min height `220px` (expandable to `420px`), search, severity filters, auto-scroll toggle, `"Return to latest"`, `Copy`, `Export` sanitized logs, and explicitly labeled `Clear View`.
