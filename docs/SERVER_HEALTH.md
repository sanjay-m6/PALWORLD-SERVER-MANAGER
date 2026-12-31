# Server Health & Alerting Rules (Phase 5)

## Observational Contract

Phase 5 health monitoring is **strictly observational**:

- No automatic RAM trimming or working-set purging.
- No automatic server kill, force-stop, suspension, or restart triggered by resource charts.
- No automatic world rollback or config modification.

## Health States (`apps/desktop/src/dashboard/health.rs`)

| State | Triggers |
|---|---|
| `Healthy` | Verified running/stopped state with no active sustained warning. |
| `Attention` | Sustained host CPU `>90%` for `>=30s`, sustained host RAM `>90%` for `>=30s`, or stale monitoring warning. |
| `Critical` | Confirmed `ServerStatus::Crashed`, or tracked local installation volume below `8 GiB` free. |
| `Unknown` | Missing/unsupported metrics without confirmed failure. |

## Thresholds & Hysteresis

| Metric | Enter Threshold | Recovery Threshold | Sustained Window |
|---|---|---|---|
| Host CPU | `> 90.0%` | `< 80.0%` | `30 seconds` |
| Host Memory | `> 90.0%` | `< 80.0%` | `30 seconds` |
| Local Install Disk Free | `< 8 GiB` | `>= 10 GiB` | Immediate on disk poll (`45s` cadence) |

## Deduplication & Stale Suppression

- Each warning key (`host_cpu`, `host_ram`, `low_disk`) emits **at most one** `AppEvent::Notification` when transitioning into warning state and one recovery notification when crossing back below the recovery threshold.
- When `freshness` is `Stale`, `Loading`, or `Failed`, threshold timers reset/suppress new false-positive alerts so a single timeout never triggers a crash or pressure alert.
- Health notifications pass `desktop: false` to stay inside the existing Notification Center / toast pipeline without duplicating OS notifications.
