//! Pure validation rules and structured review issues for the Phase 6 wizard.
//!
//! Never touches SQLite, filesystem, or network directly.

use std::net::IpAddr;

use psm_core::models::Server;
use psm_services::directory_validation::DirectoryStatus;
use psm_services::server_import::InstallationDetectionKind;
use psm_services::server_registration::RemoteTestStatus;

use crate::server_wizard::config::{MAX_DESCRIPTION_LEN, MAX_SERVER_NAME_LEN};
use crate::server_wizard::state::{parse_port, WizardMode, WizardState, WizardStep};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidationSeverity {
    Error,
    Warning,
    Info,
}

#[derive(Debug, Clone)]
pub struct ValidationIssue {
    pub severity: ValidationSeverity,
    pub step: WizardStep,
    pub message: String,
}

/// Validates display name while allowing Unicode, spaces, Tamil, and international characters.
pub fn validate_display_name(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Server display name is required.".to_string());
    }
    if trimmed.chars().any(|c| c.is_control()) {
        return Err("Server name cannot contain control characters.".to_string());
    }
    if trimmed.chars().count() > MAX_SERVER_NAME_LEN {
        return Err(format!(
            "Server name cannot exceed {MAX_SERVER_NAME_LEN} characters."
        ));
    }
    Ok(trimmed.to_string())
}

/// Validates a remote hostname, IPv4, or bracketed/plain IPv6 literal.
pub fn validate_remote_host(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Enter a remote hostname or IP address.".to_string());
    }
    if trimmed.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("Host cannot contain spaces or control characters.".to_string());
    }
    let bare = trimmed.trim_start_matches('[').trim_end_matches(']');
    if let Ok(ip) = bare.parse::<IpAddr>() {
        if ip.is_unspecified() {
            return Err("Wildcard bind addresses cannot be used as a remote host.".to_string());
        }
        return Ok(bare.to_string());
    }
    if trimmed.len() > 253 {
        return Err("Hostname is too long.".to_string());
    }
    let valid = trimmed.split('.').all(|label| {
        !label.is_empty()
            && label.len() <= 63
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    });
    if valid {
        Ok(trimmed.to_string())
    } else {
        Err("Enter a valid hostname, IPv4, or IPv6 address.".to_string())
    }
}

/// Returns a blocking error if the active step cannot continue yet.
pub fn validate_step(state: &WizardState, servers: &[Server]) -> Result<(), String> {
    let d = &state.draft;
    match state.step {
        WizardStep::SelectMethod => Ok(()),
        WizardStep::Identity => {
            validate_display_name(&d.display_name)?;
            if d.description.chars().count() > MAX_DESCRIPTION_LEN {
                return Err(format!(
                    "Description cannot exceed {MAX_DESCRIPTION_LEN} characters."
                ));
            }
            Ok(())
        }
        WizardStep::Directory => {
            let Some(ref assess) = state.dir_assessment else {
                return Err("Validate the installation directory before continuing.".to_string());
            };
            if !assess.is_valid_for_new_server() {
                return Err(assess.message.clone());
            }
            Ok(())
        }
        WizardStep::DetectExisting => {
            let Some(ref imp) = state.import_result else {
                return Err("Scan an existing Palworld server directory first.".to_string());
            };
            if !imp.detection.can_import() {
                return Err(match imp.detection {
                    InstallationDetectionKind::AlreadyRegistered => {
                        "This installation is already registered. Open the existing server instead."
                            .to_string()
                    }
                    other => format!("Cannot import: {}.", other.label()),
                });
            }
            Ok(())
        }
        WizardStep::ImportReview => validate_display_name(&d.display_name).map(|_| ()),
        WizardStep::Branch => {
            if d.branch
                .trim()
                .chars()
                .any(|c| c.is_whitespace() || c.is_control())
            {
                return Err("Branch identifier cannot contain whitespace.".to_string());
            }
            Ok(())
        }
        WizardStep::Network => validate_network_ports(state),
        WizardStep::Gameplay => {
            let players =
                d.max_players_raw.trim().parse::<u32>().map_err(|_| {
                    "Player capacity must be a number between 1 and 128.".to_string()
                })?;
            if !(1..=128).contains(&players) {
                return Err("Player capacity must be between 1 and 128.".to_string());
            }
            Ok(())
        }
        WizardStep::Security => {
            if d.rcon_enabled && parse_port(&d.rcon_port_raw).is_none() {
                return Err("Enter a valid RCON port (1–65535).".to_string());
            }
            if d.rest_api_enabled && parse_port(&d.rest_api_port_raw).is_none() {
                return Err("Enter a valid REST API port (1–65535).".to_string());
            }
            if (d.rcon_enabled || d.rest_api_enabled) && d.admin_password.trim().is_empty() {
                return Err(
                    "An administrator password is required when RCON or REST API is enabled."
                        .to_string(),
                );
            }
            Ok(())
        }
        WizardStep::RemoteConnection => {
            validate_display_name(&d.display_name)?;
            let host = validate_remote_host(&d.host)?;
            let game = parse_port(&d.game_port_raw)
                .ok_or_else(|| "Enter a valid game port (1–65535).".to_string())?;
            let dup = servers.iter().any(|s| {
                s.is_remote && s.host.eq_ignore_ascii_case(&host) && s.ports.game_port == game
            });
            if dup {
                return Err(
                    "A remote server with this host and game port is already registered."
                        .to_string(),
                );
            }
            Ok(())
        }
        WizardStep::FinalReview => {
            let issues = collect_review_issues(state, servers);
            if let Some(first_err) = issues
                .iter()
                .find(|i| i.severity == ValidationSeverity::Error)
            {
                return Err(first_err.message.clone());
            }
            Ok(())
        }
        WizardStep::Registering | WizardStep::Completed => Ok(()),
    }
}

fn validate_network_ports(state: &WizardState) -> Result<(), String> {
    let d = &state.draft;
    let game = parse_port(&d.game_port_raw)
        .ok_or_else(|| "Enter a valid Game Port (1–65535).".to_string())?;
    let query = parse_port(&d.query_port_raw)
        .ok_or_else(|| "Enter a valid Query Port (1–65535).".to_string())?;
    let rcon = parse_port(&d.rcon_port_raw)
        .ok_or_else(|| "Enter a valid RCON Port (1–65535).".to_string())?;
    let rest = parse_port(&d.rest_api_port_raw)
        .ok_or_else(|| "Enter a valid REST API Port (1–65535).".to_string())?;

    if game == query
        || game == rcon
        || game == rest
        || query == rcon
        || query == rest
        || rcon == rest
    {
        return Err("Game, Query, RCON, and REST API ports must all be distinct.".to_string());
    }
    if let Some(ref pa) = state.port_assessment {
        if pa.has_blocking_conflict(d.rcon_enabled, d.rest_api_enabled) {
            return Err("Resolve highlighted port conflicts before continuing.".to_string());
        }
    }
    Ok(())
}

/// Builds the full structured Error/Warning/Info summary displayed on Final Review.
pub fn collect_review_issues(state: &WizardState, servers: &[Server]) -> Vec<ValidationIssue> {
    let mut issues = Vec::new();
    let d = &state.draft;

    match validate_display_name(&d.display_name) {
        Ok(name) => {
            if servers.iter().any(|s| s.name.eq_ignore_ascii_case(&name)) {
                issues.push(ValidationIssue {
                    severity: ValidationSeverity::Warning,
                    step: match d.mode {
                        WizardMode::ImportExisting => WizardStep::ImportReview,
                        WizardMode::RegisterRemote => WizardStep::RemoteConnection,
                        WizardMode::CreateLocal => WizardStep::Identity,
                    },
                    message: format!("Another registered server is also named \"{name}\"."),
                });
            }
        }
        Err(msg) => issues.push(ValidationIssue {
            severity: ValidationSeverity::Error,
            step: match d.mode {
                WizardMode::ImportExisting => WizardStep::ImportReview,
                WizardMode::RegisterRemote => WizardStep::RemoteConnection,
                WizardMode::CreateLocal => WizardStep::Identity,
            },
            message: msg,
        }),
    }

    match d.mode {
        WizardMode::CreateLocal => match &state.dir_assessment {
            Some(a) if a.is_valid_for_new_server() => {
                if a.permission_uncertain {
                    issues.push(ValidationIssue {
                        severity: ValidationSeverity::Info,
                        step: WizardStep::Directory,
                        message: "Write permission is not tested until server files are created during installation.".to_string(),
                    });
                }
                if a.status == DirectoryStatus::AbsentReady {
                    issues.push(ValidationIssue {
                        severity: ValidationSeverity::Info,
                        step: WizardStep::Directory,
                        message: "Directory does not exist yet; registration saves metadata only and does not install PalServer.".to_string(),
                    });
                }
            }
            Some(a) => issues.push(ValidationIssue {
                severity: ValidationSeverity::Error,
                step: WizardStep::Directory,
                message: a.message.clone(),
            }),
            None => issues.push(ValidationIssue {
                severity: ValidationSeverity::Error,
                step: WizardStep::Directory,
                message: "Installation directory has not been validated.".to_string(),
            }),
        },
        WizardMode::ImportExisting => match &state.import_result {
            Some(imp) => {
                if !imp.detection.can_import() {
                    issues.push(ValidationIssue {
                        severity: ValidationSeverity::Error,
                        step: WizardStep::DetectExisting,
                        message: format!("Cannot import: {}.", imp.detection.label()),
                    });
                } else {
                    issues.push(ValidationIssue {
                        severity: ValidationSeverity::Info,
                        step: WizardStep::ImportReview,
                        message: "Import is strictly read-only: existing world saves and INI files will not be altered.".to_string(),
                    });
                }
                if imp.detection == InstallationDetectionKind::ValidWithoutConfig {
                    issues.push(ValidationIssue {
                        severity: ValidationSeverity::Warning,
                        step: WizardStep::ImportReview,
                        message: "No generated PalWorldSettings.ini was found yet; manager defaults are shown.".to_string(),
                    });
                }
                if imp.branch.is_none() {
                    issues.push(ValidationIssue {
                        severity: ValidationSeverity::Warning,
                        step: WizardStep::Branch,
                        message: "Steam branch could not be detected from appmanifest_2394010.acf."
                            .to_string(),
                    });
                }
                if let Some(ref w) = imp.malformed_warning {
                    issues.push(ValidationIssue {
                        severity: ValidationSeverity::Warning,
                        step: WizardStep::ImportReview,
                        message: w.clone(),
                    });
                }
            }
            None => issues.push(ValidationIssue {
                severity: ValidationSeverity::Error,
                step: WizardStep::DetectExisting,
                message: "No existing installation has been scanned yet.".to_string(),
            }),
        },
        WizardMode::RegisterRemote => {
            if let Err(e) = validate_remote_host(&d.host) {
                issues.push(ValidationIssue {
                    severity: ValidationSeverity::Error,
                    step: WizardStep::RemoteConnection,
                    message: e,
                });
            }
            if !matches!(state.remote_test_status, RemoteTestStatus::Connected(_)) {
                issues.push(ValidationIssue {
                    severity: ValidationSeverity::Warning,
                    step: WizardStep::RemoteConnection,
                    message: "Remote connection has not been verified yet. You may still register this profile as unverified.".to_string(),
                });
            }
        }
    }

    if let Err(e) = validate_network_ports(state) {
        issues.push(ValidationIssue {
            severity: ValidationSeverity::Error,
            step: WizardStep::Network,
            message: e,
        });
    } else if d.mode != WizardMode::RegisterRemote {
        issues.push(ValidationIssue {
            severity: ValidationSeverity::Info,
            step: WizardStep::Network,
            message: "Port availability can change later; firewall rules are not modified during registration.".to_string(),
        });
    }

    if (d.rcon_enabled || d.rest_api_enabled) && d.admin_password.trim().is_empty() {
        issues.push(ValidationIssue {
            severity: ValidationSeverity::Error,
            step: WizardStep::Security,
            message: "Administrator password is required when RCON or REST API is enabled."
                .to_string(),
        });
    }

    issues
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_unicode_tamil_and_rejects_control_chars_in_display_name() {
        assert_eq!(
            validate_display_name("  தமிழ் Guild  ").unwrap(),
            "தமிழ் Guild"
        );
        assert!(validate_display_name("   ").is_err());
        assert!(validate_display_name("bad\0name").is_err());
        assert!(validate_display_name(&"x".repeat(81)).is_err());
    }

    #[test]
    fn validates_ipv4_ipv6_and_rejects_wildcard_hosts() {
        assert_eq!(
            validate_remote_host("192.168.1.10").unwrap(),
            "192.168.1.10"
        );
        assert_eq!(
            validate_remote_host("[2001:db8::1]").unwrap(),
            "2001:db8::1"
        );
        assert_eq!(
            validate_remote_host("pal.example.net").unwrap(),
            "pal.example.net"
        );
        assert!(validate_remote_host("0.0.0.0").is_err());
        assert!(validate_remote_host("bad host!").is_err());
    }
}
