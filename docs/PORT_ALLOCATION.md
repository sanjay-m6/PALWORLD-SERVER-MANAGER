# Port Assessment & Allocation (Phase 6)

Module: `crates/services/src/server_registration.rs`.

## Protocol Separation
| Role | Protocol | Default Hint | Active When |
| --- | --- | --- | --- |
| Game Port | UDP | `8211` | Always |
| Query Port | UDP | `27015` | Always |
| RCON Port | TCP | `25575` | `rcon_enabled` (or checked during DB local collision guard) |
| REST API Port | TCP | `8212` | `rest_api_enabled` (or checked during DB local collision guard) |

## Conflict Detection & Mockable Probe
- `PortProbe` trait abstracts UDP/TCP binding checks (`LocalPortProbe` delegates to `NetworkUtils::is_udp_port_available` / `is_tcp_port_available`), allowing deterministic unit tests with `FakeProbe`.
- Detects:
  - `DuplicateWithinForm` (two fields in the wizard share a port).
  - `ReservedByServer(name)` (matches any port of a registered local server; `is_remote = 1` servers are excluded).
  - `InUseByProcess` (local OS bind probe reports occupied).
  - `Invalid` (port `0` or out of range `1`–`65535`).
- `suggest_available_ports` and per-role conflict suggestions are strictly bounded by `MAX_PORT_SCAN_STEPS = 500` and terminate cleanly returning `None` when exhausted.

## Limitations Disclosure
Local port availability reflects point-in-time binding only; it does not verify external NAT/router forwarding or firewall rules. No firewall rules are modified during Phase 6.
