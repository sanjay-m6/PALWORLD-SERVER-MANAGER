//! Once-compiled, independently testable SteamCMD stdout/stderr parser and redactor.

use std::sync::OnceLock;

use regex::Regex;

use psm_core::models::InstallStage;

fn dl_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)Update state \((0x[0-9a-f]+)\)\s*([^,]+),\s*progress:\s*([0-9.]+)\s*\((\d+)\s*/\s*(\d+)\)",
        )
        .expect("static dl_regex")
    })
}

fn state_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)Update state \((0x[0-9a-f]+)\)\s*([^,]+),\s*progress:\s*([0-9.]+)")
            .expect("static state_regex")
    })
}

fn percent_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"^\[\s*([0-9.]+)%\]\s*(.*?)(?:\s*\(([\d,]+)\s+of\s+([\d,]+)\s*(KB|MB|GB|B)?\))?$",
        )
        .expect("static percent_regex")
    })
}

fn success_app_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)Success!\s*App\s*'(\d+)'\s*(fully installed|already up to date)")
            .expect("static success_app_regex")
    })
}

fn build_id_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#""buildid"\s+"(\d+)""#).expect("static build_id_regex"))
}

fn auth_flag_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)(\+login\s+)(\S+)\s+(\S+)").expect("static auth_flag_regex"))
}

/// Extracts `buildid` from an `appmanifest_2394010.acf` file using a static regex.
pub fn parse_manifest_build_id(content: &str) -> Option<String> {
    build_id_regex()
        .captures(content)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_string())
}

/// Sanitizes SteamCMD output lines before logging or UI display.
pub fn redact_steam_line(raw: &str) -> String {
    let base = psm_core::redact::redact_sensitive_text(raw);
    auth_flag_regex()
        .replace_all(&base, |caps: &regex::Captures<'_>| {
            if caps[2].eq_ignore_ascii_case("anonymous") {
                caps[0].to_string()
            } else {
                format!("{}{} [REDACTED]", &caps[1], &caps[2])
            }
        })
        .into_owned()
}

#[derive(Debug, Clone, PartialEq)]
pub enum ParsedSteamEvent {
    StageChanged {
        stage: InstallStage,
        status: String,
    },
    ProgressChanged {
        stage: InstallStage,
        /// Clamped valid stage percent `0.0..=100.0` (never `NaN`/`Inf`).
        percent: f32,
        bytes_downloaded: Option<u64>,
        bytes_total: Option<u64>,
        is_progress_update: bool,
    },
    SuccessSignal {
        app_id: String,
        already_up_to_date: bool,
    },
    Warning(String),
    FatalError(String),
    DiagnosticLine(String),
}

/// Parses a single trimmed SteamCMD line into a typed event.
/// Never invents percentages, rejects `NaN`/`Inf`, and only emits `SuccessSignal`
/// on authoritative `Success! App '2394010' ...` lines.
pub fn parse_steamcmd_line(raw_line: &str) -> Option<ParsedSteamEvent> {
    let sanitized = redact_steam_line(raw_line);
    let trimmed = sanitized.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();

    // Authoritative completion signal (strictly requires App ID match).
    if let Some(caps) = success_app_regex().captures(trimmed) {
        let app_id = caps.get(1)?.as_str().to_string();
        let already = caps.get(2).is_some_and(|m| {
            m.as_str()
                .to_ascii_lowercase()
                .contains("already up to date")
        });
        return Some(ParsedSteamEvent::SuccessSignal {
            app_id,
            already_up_to_date: already,
        });
    }

    // Fatal SteamCMD errors.
    if lower.contains("error! app '")
        || lower.contains("failed to install app")
        || lower.contains("no subscription")
        || lower.contains("invalid password")
        || lower.contains("rate limit exceeded")
        || lower.contains("disk write failure")
        || lower.contains("not enough disk space")
        || lower.contains("missing configuration")
        || lower.contains("failed to load")
        || (lower.contains("error") && lower.contains("invalid platform"))
        || lower.contains("cannot find beta")
        || lower.contains("branch") && lower.contains("not found")
    {
        return Some(ParsedSteamEvent::FatalError(trimmed.to_string()));
    }

    // Structured `Update state (0x..) <state>, progress: <pct> (<dl> / <total>)`
    if let Some(caps) = dl_regex().captures(trimmed) {
        if let Some(pct) = caps.get(3).and_then(|m| parse_valid_percent(m.as_str())) {
            let state_text = caps.get(2).map_or("", |m| m.as_str().trim());
            let stage = classify_update_state(state_text);
            let dl = caps.get(4).and_then(|m| m.as_str().parse::<u64>().ok());
            let tot = caps.get(5).and_then(|m| m.as_str().parse::<u64>().ok());
            let (dl_clean, tot_clean) = sanitize_byte_pair(dl, tot);
            return Some(ParsedSteamEvent::ProgressChanged {
                stage,
                percent: pct,
                bytes_downloaded: dl_clean,
                bytes_total: tot_clean,
                is_progress_update: true,
            });
        }
        return Some(ParsedSteamEvent::DiagnosticLine(trimmed.to_string()));
    }

    // `[ 42.5%] Downloading update (12,345 of 90,000 KB)`
    if let Some(caps) = percent_regex().captures(trimmed) {
        if let Some(pct) = caps.get(1).and_then(|m| parse_valid_percent(m.as_str())) {
            let desc = caps.get(2).map_or("", |m| m.as_str().trim());
            let stage = classify_update_state(desc);
            let unit_mult = match caps.get(5).map(|m| m.as_str().to_ascii_uppercase()) {
                Some(u) if u == "GB" => 1024 * 1024 * 1024u64,
                Some(u) if u == "MB" => 1024 * 1024u64,
                Some(u) if u == "KB" => 1024u64,
                Some(_) => 1u64,
                None => 0u64, // Unknown units -> do NOT fabricate byte totals!
            };
            let (dl_clean, tot_clean) = if unit_mult > 0 {
                let dl = caps
                    .get(3)
                    .and_then(|m| m.as_str().replace(',', "").parse::<u64>().ok())
                    .and_then(|v| v.checked_mul(unit_mult));
                let tot = caps
                    .get(4)
                    .and_then(|m| m.as_str().replace(',', "").parse::<u64>().ok())
                    .and_then(|v| v.checked_mul(unit_mult));
                sanitize_byte_pair(dl, tot)
            } else {
                (None, None)
            };
            return Some(ParsedSteamEvent::ProgressChanged {
                stage,
                percent: pct,
                bytes_downloaded: dl_clean,
                bytes_total: tot_clean,
                is_progress_update: true,
            });
        }
        return Some(ParsedSteamEvent::DiagnosticLine(trimmed.to_string()));
    }

    // `Update state (0x..) <state>, progress: <pct>` (without byte counts)
    if let Some(caps) = state_regex().captures(trimmed) {
        if let Some(pct) = caps.get(3).and_then(|m| parse_valid_percent(m.as_str())) {
            let state_text = caps.get(2).map_or("", |m| m.as_str().trim());
            let stage = classify_update_state(state_text);
            return Some(ParsedSteamEvent::ProgressChanged {
                stage,
                percent: pct,
                bytes_downloaded: None,
                bytes_total: None,
                is_progress_update: true,
            });
        }
        return Some(ParsedSteamEvent::DiagnosticLine(trimmed.to_string()));
    }

    // Stage transitions without numeric percentages.
    if lower.contains("checking for available updates") || lower.contains("checking steamcmd") {
        return Some(ParsedSteamEvent::StageChanged {
            stage: InstallStage::CheckingUpdates,
            status: "Checking SteamCMD updates…".to_string(),
        });
    }
    if lower.contains("connecting anonymously") || lower.contains("connecting to steam") {
        return Some(ParsedSteamEvent::StageChanged {
            stage: InstallStage::Connecting,
            status: "Connecting to Steam…".to_string(),
        });
    }
    if lower.contains("logging in") || lower.contains("waiting for user info") {
        return Some(ParsedSteamEvent::StageChanged {
            stage: InstallStage::Authenticating,
            status: "Authenticating anonymous session…".to_string(),
        });
    }
    if lower.contains("logged in ok") {
        return Some(ParsedSteamEvent::StageChanged {
            stage: InstallStage::FetchingManifest,
            status: "Authenticated — requesting app info…".to_string(),
        });
    }
    if lower.contains("fetching depot manifest") || lower.contains("loading steam api") {
        return Some(ParsedSteamEvent::StageChanged {
            stage: InstallStage::FetchingManifest,
            status: "Retrieving depot manifest…".to_string(),
        });
    }
    if lower.contains("preallocating") || lower.contains("allocating") {
        return Some(ParsedSteamEvent::StageChanged {
            stage: InstallStage::AllocatingDiskSpace,
            status: "Allocating disk space…".to_string(),
        });
    }
    if lower.contains("verifying") || lower.contains("validating") {
        return Some(ParsedSteamEvent::StageChanged {
            stage: InstallStage::Verifying,
            status: "Verifying installation files…".to_string(),
        });
    }
    if lower.contains("warning") || lower.contains("retrying") {
        return Some(ParsedSteamEvent::Warning(trimmed.to_string()));
    }

    Some(ParsedSteamEvent::DiagnosticLine(trimmed.to_string()))
}

fn classify_update_state(state_text: &str) -> InstallStage {
    let lower = state_text.to_ascii_lowercase();
    if lower.contains("verify") || lower.contains("validat") {
        InstallStage::Verifying
    } else if lower.contains("preallocat") || lower.contains("allocat") {
        InstallStage::AllocatingDiskSpace
    } else if lower.contains("extract") || lower.contains("commit") || lower.contains("staging") {
        InstallStage::Installing
    } else if lower.contains("download") {
        InstallStage::Downloading
    } else {
        InstallStage::Preparing
    }
}

fn parse_valid_percent(raw: &str) -> Option<f32> {
    let v = raw.parse::<f32>().ok()?;
    if !v.is_finite() || v < 0.0 || v > 100.0 {
        return None;
    }
    Some(v)
}

fn sanitize_byte_pair(dl: Option<u64>, tot: Option<u64>) -> (Option<u64>, Option<u64>) {
    match (dl, tot) {
        (Some(d), Some(0)) => (Some(d), None),
        (Some(d), Some(t)) if d <= t.saturating_mul(2) => (Some(d), Some(t)),
        (Some(d), Some(_)) => (Some(d), None),
        (d, t) => (d, t),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_download_verification_percent_and_rejects_bad_values() {
        let ev = parse_steamcmd_line(
            "Update state (0x61) downloading, progress: 42.75 (427500 / 1000000)",
        )
        .unwrap();
        assert_eq!(
            ev,
            ParsedSteamEvent::ProgressChanged {
                stage: InstallStage::Downloading,
                percent: 42.75,
                bytes_downloaded: Some(427_500),
                bytes_total: Some(1_000_000),
                is_progress_update: true,
            }
        );

        let verify = parse_steamcmd_line(
            "Update state (0x5) verifying install, progress: 18.20 (100 / 500)",
        )
        .unwrap();
        assert!(matches!(
            verify,
            ParsedSteamEvent::ProgressChanged {
                stage: InstallStage::Verifying,
                ..
            }
        ));

        // Unknown percentage or >100 rejected instead of fabricated.
        let invalid =
            parse_steamcmd_line("Update state (0x61) downloading, progress: 145.0 (5 / 5)");
        assert!(matches!(invalid, Some(ParsedSteamEvent::DiagnosticLine(_))));

        // Unrelated "success" MUST NOT trigger SuccessSignal.
        let decoy = parse_steamcmd_line("Successfully initialized local cache");
        assert!(matches!(decoy, Some(ParsedSteamEvent::DiagnosticLine(_))));

        // Authoritative completion line triggers SuccessSignal.
        let ok = parse_steamcmd_line("Success! App '2394010' fully installed.").unwrap();
        assert_eq!(
            ok,
            ParsedSteamEvent::SuccessSignal {
                app_id: "2394010".to_string(),
                already_up_to_date: false,
            }
        );

        // Missing unit omits bytes rather than fabricating KB multiplier.
        let no_unit = parse_steamcmd_line("[ 55.0%] Downloading update (55 of 100)").unwrap();
        assert_eq!(
            no_unit,
            ParsedSteamEvent::ProgressChanged {
                stage: InstallStage::Downloading,
                percent: 55.0,
                bytes_downloaded: None,
                bytes_total: None,
                is_progress_update: true,
            }
        );
    }

    #[test]
    fn redacts_non_anonymous_login_and_flags_errors() {
        let redacted = redact_steam_line("+login alice SuperSecretPass123 +quit");
        assert!(!redacted.contains("SuperSecretPass123"));
        assert!(redacted.contains("[REDACTED]"));

        let err = parse_steamcmd_line("ERROR! App '2394010' state is 0x202 after update job.");
        assert!(matches!(err, Some(ParsedSteamEvent::FatalError(_))));
    }
}
