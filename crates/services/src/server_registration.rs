//! Safe DB-only server registration, bounded port allocation/assessment,
//! and bounded remote endpoint testing (zero SteamCMD, zero firewall edits,
//! zero file writes into existing or new server directories).

use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use psm_core::models::{Server, ServerPorts, ServerRegistrationSpec};
use psm_core::AppEvent;

use crate::config_generator::ConfigGenerator;
use crate::directory_validation::path_comparison_key;
use crate::hub::ServiceHub;
use crate::network::NetworkUtils;

const MAX_PORT_SCAN_STEPS: u16 = 500;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PortCheckStatus {
    Available,
    ReservedByServer(String),
    DuplicateWithinForm(&'static str),
    InUseByProcess,
    Invalid,
    PermissionUnavailable,
    Unknown,
    NotChecked,
}

impl PortCheckStatus {
    pub const fn is_blocking(&self) -> bool {
        matches!(
            self,
            PortCheckStatus::ReservedByServer(_)
                | PortCheckStatus::DuplicateWithinForm(_)
                | PortCheckStatus::InUseByProcess
                | PortCheckStatus::Invalid
        )
    }

    pub fn summary(&self) -> String {
        match self {
            PortCheckStatus::Available => "Available at validation time".to_string(),
            PortCheckStatus::ReservedByServer(name) => {
                format!("Reserved by registered local server \"{name}\"")
            }
            PortCheckStatus::DuplicateWithinForm(other) => {
                format!("Duplicates {other} in this setup")
            }
            PortCheckStatus::InUseByProcess => {
                "Currently in use by another local process".to_string()
            }
            PortCheckStatus::Invalid => "Port must be between 1 and 65535".to_string(),
            PortCheckStatus::PermissionUnavailable => {
                "Permission unavailable to probe port".to_string()
            }
            PortCheckStatus::Unknown => "Availability could not be confirmed".to_string(),
            PortCheckStatus::NotChecked => "Not checked".to_string(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct PortRoleAssessment {
    pub role: &'static str,
    pub protocol: &'static str,
    pub port: u16,
    pub status: PortCheckStatus,
    pub suggested: Option<u16>,
}

#[derive(Debug, Clone)]
pub struct PortAssessment {
    pub game: PortRoleAssessment,
    pub query: PortRoleAssessment,
    pub rcon: PortRoleAssessment,
    pub rest_api: PortRoleAssessment,
}

impl PortAssessment {
    pub fn has_blocking_conflict(&self, rcon_enabled: bool, rest_enabled: bool) -> bool {
        self.game.status.is_blocking()
            || self.query.status.is_blocking()
            || (rcon_enabled && self.rcon.status.is_blocking())
            || (rest_enabled && self.rest_api.status.is_blocking())
    }
}

/// Mockable TCP/UDP probe allowing deterministic unit tests and isolated previews.
pub trait PortProbe: Send + Sync {
    fn is_udp_available(&self, port: u16) -> bool;
    fn is_tcp_available(&self, port: u16) -> bool;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct LocalPortProbe;

impl PortProbe for LocalPortProbe {
    fn is_udp_available(&self, port: u16) -> bool {
        NetworkUtils::is_udp_port_available(port)
    }

    fn is_tcp_available(&self, port: u16) -> bool {
        NetworkUtils::is_tcp_port_available(port)
    }
}

/// Assesses the 4 configured ports against mutual duplicates, registered local servers,
/// and live local TCP/UDP availability (skipped for remote servers).
pub fn assess_ports(
    ports: &ServerPorts,
    is_remote: bool,
    rcon_enabled: bool,
    rest_api_enabled: bool,
    existing_servers: &[Server],
    probe: &dyn PortProbe,
) -> PortAssessment {
    let mut reserved_local: Vec<(u16, &str)> = Vec::new();
    if !is_remote {
        for srv in existing_servers.iter().filter(|s| !s.is_remote) {
            reserved_local.push((srv.ports.game_port, srv.name.as_str()));
            reserved_local.push((srv.ports.query_port, srv.name.as_str()));
            reserved_local.push((srv.ports.rcon_port, srv.name.as_str()));
            reserved_local.push((srv.ports.rest_api_port, srv.name.as_str()));
        }
    }

    let check_one = |role: &'static str,
                     protocol: &'static str,
                     port: u16,
                     is_udp: bool,
                     active: bool,
                     others: &[(&'static str, u16)],
                     start_hint: u16| {
        if !active {
            return PortRoleAssessment {
                role,
                protocol,
                port,
                status: PortCheckStatus::NotChecked,
                suggested: None,
            };
        }
        if port == 0 {
            return PortRoleAssessment {
                role,
                protocol,
                port,
                status: PortCheckStatus::Invalid,
                suggested: Some(start_hint),
            };
        }
        if let Some((dup_role, _)) = others.iter().find(|&&(_, p)| p == port) {
            let suggested = find_free_candidate(start_hint, is_udp, &reserved_local, others, probe);
            return PortRoleAssessment {
                role,
                protocol,
                port,
                status: PortCheckStatus::DuplicateWithinForm(dup_role),
                suggested,
            };
        }
        if is_remote {
            return PortRoleAssessment {
                role,
                protocol,
                port,
                status: PortCheckStatus::NotChecked,
                suggested: None,
            };
        }
        if let Some((_, owner)) = reserved_local.iter().find(|&&(p, _)| p == port) {
            let suggested = find_free_candidate(
                port.saturating_add(1),
                is_udp,
                &reserved_local,
                others,
                probe,
            );
            return PortRoleAssessment {
                role,
                protocol,
                port,
                status: PortCheckStatus::ReservedByServer((*owner).to_string()),
                suggested,
            };
        }
        let free = if is_udp {
            probe.is_udp_available(port)
        } else {
            probe.is_tcp_available(port)
        };
        if !free {
            let suggested = find_free_candidate(
                port.saturating_add(1),
                is_udp,
                &reserved_local,
                others,
                probe,
            );
            return PortRoleAssessment {
                role,
                protocol,
                port,
                status: PortCheckStatus::InUseByProcess,
                suggested,
            };
        }
        PortRoleAssessment {
            role,
            protocol,
            port,
            status: PortCheckStatus::Available,
            suggested: None,
        }
    };

    let game = check_one(
        "Game Port",
        "UDP",
        ports.game_port,
        true,
        true,
        &[
            ("Query Port", ports.query_port),
            ("RCON Port", ports.rcon_port),
            ("REST API Port", ports.rest_api_port),
        ],
        8211,
    );
    let query = check_one(
        "Query Port",
        "UDP",
        ports.query_port,
        true,
        true,
        &[
            ("Game Port", ports.game_port),
            ("RCON Port", ports.rcon_port),
            ("REST API Port", ports.rest_api_port),
        ],
        27015,
    );
    let rcon = check_one(
        "RCON Port",
        "TCP",
        ports.rcon_port,
        false,
        rcon_enabled,
        &[
            ("Game Port", ports.game_port),
            ("Query Port", ports.query_port),
            ("REST API Port", ports.rest_api_port),
        ],
        25575,
    );
    let rest_api = check_one(
        "REST API Port",
        "TCP",
        ports.rest_api_port,
        false,
        rest_api_enabled,
        &[
            ("Game Port", ports.game_port),
            ("Query Port", ports.query_port),
            ("RCON Port", ports.rcon_port),
        ],
        8212,
    );

    PortAssessment {
        game,
        query,
        rcon,
        rest_api,
    }
}

/// Deterministically allocates a non-conflicting set of 4 distinct ports with bounded search.
pub fn suggest_available_ports(
    is_remote: bool,
    existing_servers: &[Server],
    probe: &dyn PortProbe,
) -> Option<ServerPorts> {
    let mut reserved: HashSet<u16> = HashSet::new();
    if !is_remote {
        for srv in existing_servers.iter().filter(|s| !s.is_remote) {
            reserved.insert(srv.ports.game_port);
            reserved.insert(srv.ports.query_port);
            reserved.insert(srv.ports.rcon_port);
            reserved.insert(srv.ports.rest_api_port);
        }
    }
    let pick = |start: u16, is_udp: bool, taken: &mut HashSet<u16>| -> Option<u16> {
        for offset in 0..MAX_PORT_SCAN_STEPS {
            let Some(candidate) = start.checked_add(offset) else {
                break;
            };
            if candidate == 0 || taken.contains(&candidate) || reserved.contains(&candidate) {
                continue;
            }
            let ok = if is_remote {
                true
            } else if is_udp {
                probe.is_udp_available(candidate)
            } else {
                probe.is_tcp_available(candidate)
            };
            if ok {
                taken.insert(candidate);
                return Some(candidate);
            }
        }
        None
    };

    let mut taken = HashSet::new();
    Some(ServerPorts {
        game_port: pick(8211, true, &mut taken)?,
        query_port: pick(27015, true, &mut taken)?,
        rcon_port: pick(25575, false, &mut taken)?,
        rest_api_port: pick(8212, false, &mut taken)?,
    })
}

fn find_free_candidate(
    start: u16,
    is_udp: bool,
    reserved: &[(u16, &str)],
    others: &[(&'static str, u16)],
    probe: &dyn PortProbe,
) -> Option<u16> {
    let base = start.max(1);
    for offset in 0..MAX_PORT_SCAN_STEPS {
        let Some(p) = base.checked_add(offset) else {
            break;
        };
        if p == 0
            || reserved.iter().any(|&(rp, _)| rp == p)
            || others.iter().any(|&(_, op)| op == p)
        {
            continue;
        }
        let ok = if is_udp {
            probe.is_udp_available(p)
        } else {
            probe.is_tcp_available(p)
        };
        if ok {
            return Some(p);
        }
    }
    None
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum RemoteTestStatus {
    #[default]
    NotTested,
    Connected(String),
    AuthFailed,
    TimedOut,
    Unavailable(String),
    UnsupportedProtocol(String),
}

impl RemoteTestStatus {
    pub fn summary(&self) -> String {
        match self {
            RemoteTestStatus::NotTested => "Not tested".to_string(),
            RemoteTestStatus::Connected(info) => format!("Connected — {info}"),
            RemoteTestStatus::AuthFailed => "Authentication failed".to_string(),
            RemoteTestStatus::TimedOut => "Connection timed out".to_string(),
            RemoteTestStatus::Unavailable(msg) => format!("Endpoint unavailable: {msg}"),
            RemoteTestStatus::UnsupportedProtocol(msg) => format!("Unsupported protocol: {msg}"),
        }
    }
}

/// Explicitly probes a single remote server endpoint via REST API (if enabled) with bounded timeout.
/// Never scans networks, never tries multiple credentials, never leaks passwords in output.
pub async fn test_remote_endpoint(
    host: &str,
    rest_enabled: bool,
    rest_port: u16,
    admin_password: &str,
) -> RemoteTestStatus {
    let trimmed = host.trim();
    if trimmed.is_empty() {
        return RemoteTestStatus::Unavailable("Host address is empty.".to_string());
    }
    if !rest_enabled {
        return RemoteTestStatus::UnsupportedProtocol(
            "Enable Palworld REST API to test remote connectivity.".to_string(),
        );
    }
    if admin_password.is_empty() {
        return RemoteTestStatus::AuthFailed;
    }
    let client =
        crate::palworld_rest_api::PalworldRestApiClient::new(trimmed, rest_port, admin_password);
    match tokio::time::timeout(Duration::from_secs(4), client.get_server_info()).await {
        Ok(Ok(info)) => {
            RemoteTestStatus::Connected(format!("{} (v{})", info.server_name, info.version))
        }
        Ok(Err(err)) => {
            let lower = err.to_ascii_lowercase();
            if lower.contains("401") || lower.contains("403") || lower.contains("unauthorized") {
                RemoteTestStatus::AuthFailed
            } else {
                RemoteTestStatus::Unavailable(psm_core::redact::redact_sensitive_text(&err))
            }
        }
        Err(_) => RemoteTestStatus::TimedOut,
    }
}

/// Database-only transactional server registration for Phase 6.
///
/// Guarantees:
/// - Zero filesystem creation, deletion, or INI rewrites (existing installations stay 100% intact).
/// - Zero SteamCMD downloads, firewall edits, or server process launches.
/// - Atomic `IMMEDIATE` transaction via `Database::register_server_tx`.
/// - Publishes exactly one non-sensitive `AppEvent` strictly after commit succeeds.
pub async fn register_server_db_only(
    hub: &Arc<ServiceHub>,
    spec: ServerRegistrationSpec,
    remote_verified: bool,
) -> Result<Server, String> {
    let mut cfg = ConfigGenerator::from_preset(&spec.preset);
    cfg.server_name = spec.name.clone();
    cfg.server_description = spec.description.clone();
    cfg.public_port = spec.game_port;
    cfg.query_port = spec.query_port;
    cfg.rcon_enabled = spec.rcon_enabled;
    cfg.rcon_port = spec.rcon_port;
    cfg.rest_api_enabled = spec.rest_api_enabled;
    cfg.rest_api_port = spec.rest_api_port;
    cfg.server_player_max_num = spec.max_players;
    cfg.admin_password = spec.admin_password.clone();
    if let Some(ref pw) = spec.server_password {
        cfg.server_password = pw.clone();
    }
    if spec.is_remote {
        cfg.public_ip = spec.host.clone();
    }
    let config_json = serde_json::to_string(&cfg).map_err(|e| e.to_string())?;
    let norm_path = (!spec.is_remote).then(|| path_comparison_key(&spec.install_path));

    let db_arc = hub.db.clone();
    let spec_clone = spec.clone();
    let persisted = tokio::task::spawn_blocking(move || {
        let db = db_arc
            .lock()
            .map_err(|e| format!("Database lock error: {e}"))?;
        db.register_server_tx(&spec_clone, &config_json, norm_path.as_deref())
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| format!("Registration task failed: {e}"))??;

    // Emit exactly ONE non-sensitive event strictly after the SQLite transaction commits.
    let event = if spec.is_remote {
        AppEvent::RemoteServerRegistered {
            server_id: persisted.id,
            name: persisted.name.clone(),
            verified: remote_verified,
        }
    } else if spec.is_import {
        AppEvent::ServerImported {
            server_id: persisted.id,
            name: persisted.name.clone(),
            branch: persisted.branch.clone(),
        }
    } else {
        AppEvent::ServerRegistered {
            server_id: persisted.id,
            name: persisted.name.clone(),
            branch: persisted.branch.clone(),
        }
    };
    hub.ctx.emit(event);
    Ok(persisted)
}

#[cfg(test)]
mod tests {
    use super::*;
    use psm_core::events::EventBus;
    use psm_core::models::InstallationReadiness;
    use psm_database::Database;
    use psm_platform::AppPaths;

    struct FakeProbe {
        busy_udp: HashSet<u16>,
        busy_tcp: HashSet<u16>,
    }

    impl PortProbe for FakeProbe {
        fn is_udp_available(&self, port: u16) -> bool {
            !self.busy_udp.contains(&port)
        }
        fn is_tcp_available(&self, port: u16) -> bool {
            !self.busy_tcp.contains(&port)
        }
    }

    #[test]
    fn detects_conflicts_distinguishes_protocols_and_suggests_free_ports() {
        let probe = FakeProbe {
            busy_udp: [8211].into_iter().collect(),
            busy_tcp: [25575].into_iter().collect(),
        };
        let ports = ServerPorts {
            game_port: 8211,
            query_port: 27015,
            rcon_port: 25575,
            rest_api_port: 8212,
        };
        let a = assess_ports(&ports, false, true, true, &[], &probe);
        assert!(matches!(a.game.status, PortCheckStatus::InUseByProcess));
        assert_eq!(a.game.suggested, Some(8213));
        assert!(matches!(a.rcon.status, PortCheckStatus::InUseByProcess));
        assert_eq!(a.rcon.suggested, Some(25576));
        assert_eq!(a.query.status, PortCheckStatus::Available);

        // Remote servers never conflict with local OS listeners.
        let r = assess_ports(&ports, true, true, true, &[], &probe);
        assert!(!r.has_blocking_conflict(true, true));
    }

    #[test]
    fn exhausted_port_probe_terminates_cleanly() {
        let probe = FakeProbe {
            busy_udp: (8211..9000).collect(),
            busy_tcp: HashSet::new(),
        };
        assert!(suggest_available_ports(false, &[], &probe).is_none());
    }

    #[tokio::test]
    async fn transactional_registration_prevents_duplicates_and_redacts_events() {
        let tmp = tempfile::tempdir().unwrap();
        let paths = AppPaths::from_root(tmp.path().join("psm"));
        paths.ensure_dirs().unwrap();
        let db = Database::new(paths.db_path()).unwrap();
        let events = EventBus::new(32);
        let mut rx = events.subscribe();
        let hub = ServiceHub::from_database(paths, events, db, true).unwrap();

        let target_dir = tmp.path().join("FreshServer");
        let spec = ServerRegistrationSpec {
            name: "Alpha Guild".into(),
            description: "Main survival".into(),
            install_path: target_dir.to_string_lossy().to_string(),
            save_path: String::new(),
            branch: "public".into(),
            preset: "Balanced".into(),
            game_port: 8211,
            query_port: 27015,
            rcon_port: 25575,
            rcon_enabled: false,
            rest_api_port: 8212,
            rest_api_enabled: false,
            max_players: 32,
            admin_password: "UltraSecretAdminPassword".into(),
            server_password: Some("JoinSecret".into()),
            is_public: false,
            auto_start: false,
            auto_restart: false,
            run_as_admin: false,
            optimize_ram: false,
            startup_args: None,
            host: "127.0.0.1".into(),
            is_remote: false,
            is_import: false,
            artwork_index: Some(2),
            readiness: InstallationReadiness::InstallationRequired,
        };

        let created = register_server_db_only(&hub, spec.clone(), false)
            .await
            .expect("first registration succeeds");
        assert!(created.id > 0);
        assert!(
            !target_dir.exists(),
            "DB-only registration must not touch disk"
        );

        let ev = rx.recv().await.unwrap();
        let ev_dbg = format!("{ev:?}");
        assert!(!ev_dbg.contains("UltraSecretAdminPassword"));
        assert!(!ev_dbg.contains("JoinSecret"));

        // Second identical submission MUST fail atomically inside the transaction.
        let dup_err = register_server_db_only(&hub, spec, false)
            .await
            .expect_err("duplicate path must be rejected");
        assert!(dup_err.contains("already registered"));

        hub.shutdown().await;
    }
}
