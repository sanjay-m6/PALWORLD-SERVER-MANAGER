# Metrics Accuracy & Units Specification (Phase 5)

## Core Principle

> Unknown, unreported, or failed measurements are never replaced with `0`. They render honestly as `—`, `Not reported`, or `Unavailable`.

## CPU Semantics

- **Host CPU utilization:** Normalized `0.0..=100.0%` aggregate system CPU reported by `sysinfo::System::global_cpu_usage()`.
- **Server process CPU utilization:** Normalized by host logical core count (`system_analyzer::normalize_cpu_usage`) to `0.0..=100.0%` of total machine capacity, preventing confusing `>100%` multi-core readings from looking invalid while documenting the chosen normalization.

## Memory Units

- `SystemAnalyzer::get_system_info_from` divides `sysinfo` byte counts by `1024 * 1024`. Values are therefore **MiB** (`1 MiB = 1,048,576 bytes`), even where legacy struct fields carry `_mb` suffixes (`total_memory_mb`, `used_memory_mb`, `available_memory_mb`, `ProcessStats::memory_mb`).
- UI formatters (`format_mib`, `format_bytes_iec`) convert consistently to binary IEC units (`MiB`, `GiB`, `TiB`) using safe checked/float conversion.
- Disk volume snapshots use raw `u64` bytes from `sysinfo::Disk::available_space()` / `total_space()`.

## Connection Address Safety

`format_connection_address(host, game_port, is_remote)` enforces:

- Wildcard bind addresses (`""`, `"0.0.0.0"`, `"::"`, `"[::]"`) are **never** labeled as copyable public connection endpoints; local wildcard binds display `"Local bind :<port>"` with `copyable = false`.
- IPv6 literals are parsed safely via `rsplit_once(':')` during clipboard copy.
- Only `game_port` is displayed on Dashboard cards — `rcon_port`, RCON passwords, REST API passwords, and server passwords are never displayed or searched.

## Sample Freshness Model (`MetricFreshness`)

| State | Meaning |
|---|---|
| `Loading` | No sample received yet and no error recorded. |
| `Fresh` | Valid sample received within `STALE_AFTER` (`8s`). |
| `Stale` | Previous sample retained after `>8s` without refresh or after a failed poll; warning badge shown. |
| `Failed` | Poll returned an error; previous valid reading kept (if any) rather than zeroed. |
| `Unsupported` | Metric cannot be collected for this source (e.g., local `sysinfo` for a remote server). |
| `Unavailable` | Reserved for unsupported/missing platform metric sources. |

## Bounded History & Discontinuity Handling

- Ring capacity: `MAX_HISTORY_SAMPLES = 450` per series (`15 min` at `2s` cadence).
- `1m` window shows up to `30` samples, `5m` up to `150`, `15m` up to `450`.
- Non-finite (`NaN`, `±Infinity`) or negative values are rejected at ingestion.
- If the monotonic interval between samples exceeds `SLEEP_GAP_THRESHOLD` (`10s`) or a poll fails, an explicit `None` entry is inserted so `area_line_chart` lifts the pen instead of fabricating a continuous line across sleep/resume or outages.
- Zero history is backfilled before startup; empty series display `"Collecting real-time samples…"`.
