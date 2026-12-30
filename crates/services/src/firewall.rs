/// Firewall Service — cross-platform port-opening for the game/query/RCON/REST API ports.
///
/// Windows: PowerShell + New-NetFirewallRule, elevated via UAC (`-Verb RunAs`).
/// Linux: ufw or firewalld if present, elevated via pkexec (a graphical polkit prompt --
///        the Linux equivalent of UAC) for anything that actually changes rules. All
///        four ports are batched into a single `sh -c` command so pkexec only prompts
///        once per open_ports() call, not once per port.
///        Status *reads* never elevate: ufw's own rule/config files are world-readable,
///        so polling for status doesn't repeatedly prompt for a password.
/// Anything else (no known firewall detected, or configuration fails outright): returns
/// a clear, actionable error explaining exactly what to open manually, rather than
/// hanging or silently failing.
use psm_core::models::FirewallStatus;

pub struct PortRule {
    pub label: &'static str,
    pub port: u16,
    pub protocol: &'static str, // "udp" | "tcp"
}

fn port_rules(
    game_port: u16,
    query_port: u16,
    rcon_port: u16,
    rest_api_port: u16,
) -> [PortRule; 4] {
    [
        PortRule {
            label: "Game Port",
            port: game_port,
            protocol: "udp",
        },
        PortRule {
            label: "Query Port",
            port: query_port,
            protocol: "udp",
        },
        PortRule {
            label: "RCON Port",
            port: rcon_port,
            protocol: "tcp",
        },
        PortRule {
            label: "REST API Port",
            port: rest_api_port,
            protocol: "tcp",
        },
    ]
}

fn manual_instructions(rules: &[PortRule]) -> String {
    let list = rules
        .iter()
        .map(|r| format!("{} ({}/{})", r.label, r.port, r.protocol))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "Automatic firewall configuration isn't supported on this system. Please manually allow inbound traffic for: {}. Use \"Check Firewall Status\" afterward to confirm.",
        list
    )
}

pub struct FirewallService;

impl FirewallService {
    pub async fn open_ports(
        server_name: &str,
        game_port: u16,
        query_port: u16,
        rcon_port: u16,
        rest_api_port: u16,
    ) -> Result<(), String> {
        #[cfg(target_os = "windows")]
        {
            windows_impl::open_ports(server_name, game_port, query_port, rcon_port, rest_api_port)
        }
        #[cfg(target_os = "linux")]
        {
            linux_impl::open_ports(server_name, game_port, query_port, rcon_port, rest_api_port)
                .await
        }
        #[cfg(not(any(target_os = "windows", target_os = "linux")))]
        {
            let rules = port_rules(game_port, query_port, rcon_port, rest_api_port);
            Err(manual_instructions(&rules))
        }
    }

    pub async fn check_status(
        server_name: &str,
        game_port: u16,
        query_port: u16,
        rcon_port: u16,
        rest_api_port: u16,
    ) -> Result<FirewallStatus, String> {
        #[cfg(target_os = "windows")]
        {
            let _ = (game_port, query_port, rcon_port, rest_api_port);
            windows_impl::check_status(server_name)
        }
        #[cfg(target_os = "linux")]
        {
            let _ = server_name; // ufw/firewalld rules aren't tagged by server name on Linux
            let rules = port_rules(game_port, query_port, rcon_port, rest_api_port);
            linux_impl::check_status(&rules).await
        }
        #[cfg(not(any(target_os = "windows", target_os = "linux")))]
        {
            let _ = server_name;
            let _ = (game_port, query_port, rcon_port, rest_api_port);
            // No known way to introspect on this platform. Report everything as not
            // allowed rather than falsely claiming success -- open_ports' error message
            // is what actually guides the user here.
            Ok(FirewallStatus {
                game_port_allowed: false,
                query_port_allowed: false,
                rcon_port_allowed: false,
                rest_api_port_allowed: false,
            })
        }
    }
}

#[cfg(target_os = "windows")]
mod windows_impl {
    use super::FirewallStatus;
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x08000000;

    pub fn open_ports(
        server_name: &str,
        game_port: u16,
        query_port: u16,
        rcon_port: u16,
        rest_api_port: u16,
    ) -> Result<(), String> {
        let ps1_content = format!(
            "Remove-NetFirewallRule -DisplayName \"Palworld - {0} - Game Port (UDP)\" -ErrorAction SilentlyContinue
Remove-NetFirewallRule -DisplayName \"Palworld - {0} - Query Port (UDP)\" -ErrorAction SilentlyContinue
Remove-NetFirewallRule -DisplayName \"Palworld - {0} - RCON Port (TCP)\" -ErrorAction SilentlyContinue
Remove-NetFirewallRule -DisplayName \"Palworld - {0} - REST API Port (TCP)\" -ErrorAction SilentlyContinue
New-NetFirewallRule -DisplayName \"Palworld - {0} - Game Port (UDP)\" -Direction Inbound -Action Allow -Protocol UDP -LocalPort {1}
New-NetFirewallRule -DisplayName \"Palworld - {0} - Query Port (UDP)\" -Direction Inbound -Action Allow -Protocol UDP -LocalPort {2}
New-NetFirewallRule -DisplayName \"Palworld - {0} - RCON Port (TCP)\" -Direction Inbound -Action Allow -Protocol TCP -LocalPort {3}
New-NetFirewallRule -DisplayName \"Palworld - {0} - REST API Port (TCP)\" -Direction Inbound -Action Allow -Protocol TCP -LocalPort {4}",
            server_name, game_port, query_port, rcon_port, rest_api_port
        );

        let mut temp_file = std::env::temp_dir();
        temp_file.push("palworld_firewall.ps1");
        std::fs::write(&temp_file, ps1_content)
            .map_err(|e| format!("Failed to write temporary script: {}", e))?;

        let cmd = format!(
            "Start-Process powershell -WindowStyle Hidden -ArgumentList '-NoProfile -ExecutionPolicy Bypass -File \"{}\"' -Verb RunAs -Wait",
            temp_file.to_string_lossy().replace('\\', "/")
        );

        let mut cmd_obj = std::process::Command::new("powershell");
        cmd_obj.args(["-Command", &cmd]);
        cmd_obj.creation_flags(CREATE_NO_WINDOW);

        let output = cmd_obj
            .output()
            .map_err(|e| format!("Failed to start PowerShell UAC prompt: {}", e))?;

        let _ = std::fs::remove_file(&temp_file);

        if !output.status.success() {
            let err = String::from_utf8_lossy(&output.stderr);
            if err.contains("canceled") || err.contains("cancelled") {
                return Err(
                    "Firewall configuration was cancelled or UAC permission was denied."
                        .to_string(),
                );
            }
            return Err(format!("Failed to execute UAC command: {}", err));
        }

        Ok(())
    }

    pub fn check_status(server_name: &str) -> Result<FirewallStatus, String> {
        let filter = format!("Palworld - {} - *", server_name);
        let mut cmd_obj = std::process::Command::new("powershell");
        cmd_obj.args([
            "-NoProfile",
            "-Command",
            &format!("Get-NetFirewallRule -DisplayName '{}' -ErrorAction SilentlyContinue | Select-Object DisplayName, Enabled | ConvertTo-Json", filter)
        ]);
        cmd_obj.creation_flags(CREATE_NO_WINDOW);

        let output = cmd_obj.output().map_err(|e| e.to_string())?;
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();

        let mut game_allowed = false;
        let mut query_allowed = false;
        let mut rcon_allowed = false;
        let mut rest_allowed = false;

        if output.status.success() && !stdout.is_empty() {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&stdout) {
                let items = if val.is_array() {
                    val.as_array().unwrap().clone()
                } else {
                    vec![val]
                };

                for item in items {
                    if let Some(display_name) = item.get("DisplayName").and_then(|d| d.as_str()) {
                        let enabled_val = item.get("Enabled");
                        let enabled = if let Some(b) = enabled_val.and_then(|v| v.as_bool()) {
                            b
                        } else if let Some(s) = enabled_val.and_then(|v| v.as_str()) {
                            s == "True" || s == "1"
                        } else if let Some(i) = enabled_val.and_then(|v| v.as_i64()) {
                            i == 1
                        } else {
                            false
                        };

                        if enabled {
                            if display_name.contains("Game Port") {
                                game_allowed = true;
                            } else if display_name.contains("Query Port") {
                                query_allowed = true;
                            } else if display_name.contains("RCON Port") {
                                rcon_allowed = true;
                            } else if display_name.contains("REST API Port") {
                                rest_allowed = true;
                            }
                        }
                    }
                }
            }
        }

        Ok(FirewallStatus {
            game_port_allowed: game_allowed,
            query_port_allowed: query_allowed,
            rcon_port_allowed: rcon_allowed,
            rest_api_port_allowed: rest_allowed,
        })
    }
}

#[cfg(target_os = "linux")]
mod linux_impl {
    use super::{manual_instructions, FirewallStatus, PortRule};
    use std::path::Path;

    enum FirewallTool {
        Ufw,
        FirewallCmd,
        None,
    }

    fn command_exists(bin: &str) -> bool {
        std::process::Command::new("which")
            .arg(bin)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }

    fn detect_tool() -> FirewallTool {
        if command_exists("ufw") {
            return FirewallTool::Ufw;
        }
        if command_exists("firewall-cmd") {
            return FirewallTool::FirewallCmd;
        }
        FirewallTool::None
    }

    /// Runs a privileged command, trying unprivileged execution first (in case the app
    /// is already running with sufficient rights) and falling back to a graphical
    /// polkit prompt via pkexec -- the Linux equivalent of Windows' UAC elevation.
    /// *Only* called from `open_ports` (a rare, user-initiated action); status reads
    /// never call this, so this is the only place a password/auth prompt can appear,
    /// and only when the user actually asked the app to change something.
    ///
    /// Callers that need to change multiple things (e.g. all four ports) should batch
    /// them into one `sh -c "cmd1 && cmd2 && ..."` invocation and call this once for
    /// the whole batch, rather than calling this once per change -- pkexec has no
    /// concept of "you already authenticated a moment ago", so N separate calls means
    /// N separate password prompts.
    ///
    /// - pkexec available, granted: rules get changed.
    /// - pkexec available, denied/cancelled: reported as such -- the user chose not to
    ///   grant root, so this app falls back to validate-only for this action.
    /// - pkexec not installed at all: this app has no way to ask for root here, so it's
    ///   validate-only *by design* on this system -- the returned error says so plainly
    ///   instead of a generic permissions failure.
    async fn run_elevated(program: &str, args: &[String]) -> Result<(), String> {
        let direct = tokio::process::Command::new(program)
            .args(args)
            .output()
            .await;
        if let Ok(out) = &direct {
            if out.status.success() {
                return Ok(());
            }
        }

        if command_exists("pkexec") {
            // pkexec normally shows a graphical prompt and returns once the user
            // answers it -- but if there's no polkit authentication agent running for
            // this session (headless/minimal window manager setups, some automated
            // environments), it can sit waiting for an agent that will never appear
            // instead of failing fast. Bound it so a missing agent can never hang this
            // (and everything awaiting it, like the create-server flow) indefinitely.
            let pkexec_call = tokio::process::Command::new("pkexec")
                .arg(program)
                .args(args)
                .output();

            let out = match tokio::time::timeout(std::time::Duration::from_secs(120), pkexec_call)
                .await
            {
                Ok(result) => result.map_err(|e| {
                    format!(
                        "Failed to launch the root authentication prompt (pkexec): {}",
                        e
                    )
                })?,
                Err(_) => {
                    return Err("Timed out waiting for root authentication (no response after 2 minutes -- there may be no authentication agent available on this session). This app can still validate whether ports are open with \"Check Firewall Status\"; you can also run the command yourself with sudo.".to_string());
                }
            };

            if out.status.success() {
                return Ok(());
            }
            let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
            return Err(format!(
                "Root access was not granted (the authentication prompt was cancelled or denied), so this change was not made. {}This app can still validate whether ports are open with \"Check Firewall Status\" -- it just can't modify firewall rules without that permission.",
                if stderr.is_empty() { String::new() } else { format!("{} ", stderr) }
            ));
        }

        let stderr = match direct {
            Ok(o) => String::from_utf8_lossy(&o.stderr).trim().to_string(),
            Err(e) => e.to_string(),
        };
        Err(format!(
            "This action needs root access to change firewall rules, and no way to request it (pkexec) is installed on this system -- so this app is validate-only here: it can check whether ports are open, but can't open them itself. {}",
            stderr
        ))
    }

    pub async fn open_ports(
        server_name: &str,
        game_port: u16,
        query_port: u16,
        rcon_port: u16,
        rest_api_port: u16,
    ) -> Result<(), String> {
        let rules = super::port_rules(game_port, query_port, rcon_port, rest_api_port);

        match detect_tool() {
            FirewallTool::None => {
                log::info!("[FIREWALL] No firewall tool (ufw/firewalld) detected on this system -- assuming ports are already reachable.");
                Ok(())
            }
            FirewallTool::Ufw => open_via_ufw(server_name, &rules).await,
            FirewallTool::FirewallCmd => open_via_firewall_cmd(&rules).await,
        }
    }

    /// POSIX single-quoting for embedding a value in a `sh -c` command line. Wraps in
    /// single quotes and escapes any embedded single quote as `'\''` (close the quote,
    /// emit an escaped literal quote, reopen). This is the only thing standing between
    /// a crafted server name (arbitrary user input, embedded in the ufw rule comment
    /// below) and running arbitrary shell commands *as root* once this whole line goes
    /// through pkexec -- so it must be airtight, not just "probably fine". Verified
    /// against a real shell in this module's tests rather than trusted by inspection.
    fn shell_quote(s: &str) -> String {
        format!("'{}'", s.replace('\'', "'\\''"))
    }

    /// Builds one shell command line that adds allow rules for all four ports, so the
    /// whole batch can go through `run_elevated` as a *single* pkexec call -- the fix
    /// for pkexec otherwise prompting for the root password once per port.
    fn build_ufw_script(server_name: &str, rules: &[PortRule]) -> String {
        rules
            .iter()
            .map(|rule| {
                let comment = format!("Palworld - {} - {}", server_name, rule.label);
                format!(
                    "ufw allow {} comment {}",
                    shell_quote(&format!("{}/{}", rule.port, rule.protocol)),
                    shell_quote(&comment)
                )
            })
            .collect::<Vec<_>>()
            .join(" && ")
    }

    /// Same batching, for firewalld: all --add-port calls plus the trailing --reload
    /// in one shell command line, one pkexec prompt total.
    fn build_firewall_cmd_script(rules: &[PortRule]) -> String {
        let mut commands: Vec<String> = rules
            .iter()
            .map(|rule| {
                format!(
                    "firewall-cmd --permanent --add-port={}",
                    shell_quote(&format!("{}/{}", rule.port, rule.protocol))
                )
            })
            .collect();
        commands.push("firewall-cmd --reload".to_string());
        commands.join(" && ")
    }

    async fn open_via_ufw(server_name: &str, rules: &[PortRule]) -> Result<(), String> {
        let script = build_ufw_script(server_name, rules);
        run_elevated("sh", &["-c".to_string(), script])
            .await
            .map_err(|e| {
                let manual = rules
                    .iter()
                    .map(|r| format!("sudo ufw allow {}/{}", r.port, r.protocol))
                    .collect::<Vec<_>>()
                    .join(" && ");
                format!(
                    "Failed to configure ufw: {}. You can do it yourself with: {}",
                    e, manual
                )
            })
    }

    async fn open_via_firewall_cmd(rules: &[PortRule]) -> Result<(), String> {
        let script = build_firewall_cmd_script(rules);
        run_elevated("sh", &["-c".to_string(), script]).await.map_err(|e| {
            let manual = rules
                .iter()
                .map(|r| format!("sudo firewall-cmd --permanent --add-port={}/{}", r.port, r.protocol))
                .collect::<Vec<_>>()
                .join(" && ");
            format!("Failed to configure firewalld: {}. You can do it yourself with: {} && sudo firewall-cmd --reload", e, manual)
        })
    }

    pub async fn check_status(rules: &[PortRule]) -> Result<FirewallStatus, String> {
        match detect_tool() {
            FirewallTool::None => Ok(all_allowed()),
            FirewallTool::Ufw => check_via_ufw(rules),
            FirewallTool::FirewallCmd => check_via_firewall_cmd(rules).await,
        }
    }

    fn all_allowed() -> FirewallStatus {
        FirewallStatus {
            game_port_allowed: true,
            query_port_allowed: true,
            rcon_port_allowed: true,
            rest_api_port_allowed: true,
        }
    }

    fn none_allowed() -> FirewallStatus {
        FirewallStatus {
            game_port_allowed: false,
            query_port_allowed: false,
            rcon_port_allowed: false,
            rest_api_port_allowed: false,
        }
    }

    /// Reads ufw's own config/rules files directly instead of shelling out to the `ufw`
    /// CLI, which unconditionally refuses to run unless invoked as root -- even for a
    /// read-only status query. These files are root-owned but world-readable by design,
    /// so this lets status polling stay unprivileged (no repeated auth prompts every
    /// few seconds) while only `open_ports` (a rare, user-initiated action) needs to
    /// elevate.
    fn check_via_ufw(rules: &[PortRule]) -> Result<FirewallStatus, String> {
        let enabled = std::fs::read_to_string("/etc/ufw/ufw.conf")
            .map(|content| is_ufw_enabled(&content))
            .unwrap_or(false);

        if !enabled {
            // ufw installed but not active: nothing is being blocked.
            return Ok(all_allowed());
        }

        let mut rules_text = String::new();
        for path in ["/etc/ufw/user.rules", "/etc/ufw/user6.rules"] {
            if let Ok(content) = std::fs::read_to_string(Path::new(path)) {
                rules_text.push_str(&content);
                rules_text.push('\n');
            }
        }

        if rules_text.is_empty() {
            // ufw is active but we couldn't read its rule files (permissions changed,
            // unexpected install layout, etc.) -- report unknown rather than guessing.
            return Ok(none_allowed());
        }

        Ok(parse_ufw_rules(&rules_text, rules))
    }

    /// Pure logic extracted from `check_via_ufw` so it's testable without touching
    /// real system files: does this ufw.conf content say the firewall is enabled?
    fn is_ufw_enabled(conf_content: &str) -> bool {
        conf_content
            .lines()
            .any(|line| line.trim().eq_ignore_ascii_case("ENABLED=yes"))
    }

    /// Pure logic extracted from `check_via_ufw`: given the raw content of ufw's
    /// user.rules (+ user6.rules), which of our ports have an ACCEPT rule?
    fn parse_ufw_rules(rules_text: &str, rules: &[PortRule]) -> FirewallStatus {
        let is_allowed = |rule: &PortRule| {
            rules_text.lines().any(|line| {
                let l = line.trim();
                l.starts_with("-A ufw-user-input")
                    && l.contains("-j ACCEPT")
                    && l.contains(&format!("-p {}", rule.protocol))
                    && l.contains(&format!("--dport {}", rule.port))
            })
        };

        FirewallStatus {
            game_port_allowed: is_allowed(&rules[0]),
            query_port_allowed: is_allowed(&rules[1]),
            rcon_port_allowed: is_allowed(&rules[2]),
            rest_api_port_allowed: is_allowed(&rules[3]),
        }
    }

    /// firewalld's read-only queries are typically permitted for local users without
    /// elevation via its default polkit policy (unlike ufw, which has no such daemon/
    /// polkit layer and refuses all invocations outright without root). Tries
    /// unprivileged first; if that's refused on a given system, reports unknown rather
    /// than silently prompting for a password on every automatic status poll.
    async fn check_via_firewall_cmd(rules: &[PortRule]) -> Result<FirewallStatus, String> {
        let output = tokio::process::Command::new("firewall-cmd")
            .arg("--list-ports")
            .output()
            .await;

        let stdout = match output {
            Ok(out) if out.status.success() => String::from_utf8_lossy(&out.stdout).to_string(),
            _ => return Ok(none_allowed()),
        };

        let open_ports: Vec<&str> = stdout.split_whitespace().collect();
        let is_allowed = |rule: &PortRule| {
            open_ports.contains(&format!("{}/{}", rule.port, rule.protocol).as_str())
        };

        Ok(FirewallStatus {
            game_port_allowed: is_allowed(&rules[0]),
            query_port_allowed: is_allowed(&rules[1]),
            rcon_port_allowed: is_allowed(&rules[2]),
            rest_api_port_allowed: is_allowed(&rules[3]),
        })
    }

    #[allow(dead_code)]
    fn manual_fallback(rules: &[PortRule]) -> String {
        manual_instructions(rules)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn sample_rules() -> [PortRule; 4] {
            super::super::port_rules(8211, 27015, 25575, 8212)
        }

        #[test]
        fn test_is_ufw_enabled_true() {
            let conf = "# comment\nENABLED=yes\nLOGLEVEL=low\n";
            assert!(is_ufw_enabled(conf));
        }

        #[test]
        fn test_is_ufw_enabled_false() {
            let conf = "# comment\nENABLED=no\nLOGLEVEL=low\n";
            assert!(!is_ufw_enabled(conf));
        }

        #[test]
        fn test_is_ufw_enabled_missing_line_defaults_false() {
            assert!(!is_ufw_enabled("# nothing relevant here\n"));
        }

        #[test]
        fn test_parse_ufw_rules_empty_ruleset_allows_nothing() {
            // Matches the real, freshly-installed /etc/ufw/user.rules format on this
            // machine: headers/chains present, RULES section empty.
            let content =
                "*filter\n:ufw-user-input - [0:0]\n### RULES ###\n\n### END RULES ###\nCOMMIT\n";
            let status = parse_ufw_rules(content, &sample_rules());
            assert!(!status.game_port_allowed);
            assert!(!status.query_port_allowed);
            assert!(!status.rcon_port_allowed);
            assert!(!status.rest_api_port_allowed);
        }

        #[test]
        fn test_parse_ufw_rules_detects_matching_allow_rule() {
            // Realistic line shape produced by `ufw allow 8211/udp comment '...'`.
            let content = "*filter\n### RULES ###\n-A ufw-user-input -p udp --dport 8211 -j ACCEPT -m comment --comment 'Palworld - Test - Game Port'\n### END RULES ###\nCOMMIT\n";
            let status = parse_ufw_rules(content, &sample_rules());
            assert!(
                status.game_port_allowed,
                "should detect the matching udp/8211 allow rule"
            );
            assert!(
                !status.query_port_allowed,
                "should not report ports with no rule as allowed"
            );
        }

        #[test]
        fn test_parse_ufw_rules_does_not_cross_match_protocol() {
            // A TCP allow rule on the game port's number must NOT satisfy the game
            // port (which this app always treats as UDP) -- protocol matters.
            let content = "-A ufw-user-input -p tcp --dport 8211 -j ACCEPT\n";
            let status = parse_ufw_rules(content, &sample_rules());
            assert!(!status.game_port_allowed);
        }

        #[test]
        fn test_parse_ufw_rules_ignores_non_accept_actions() {
            // A DENY/REJECT rule on the same port must not read as "allowed".
            let content = "-A ufw-user-input -p udp --dport 8211 -j REJECT\n";
            let status = parse_ufw_rules(content, &sample_rules());
            assert!(!status.game_port_allowed);
        }

        #[test]
        fn test_parse_ufw_rules_all_four_ports_independently() {
            let content = "\
-A ufw-user-input -p udp --dport 8211 -j ACCEPT
-A ufw-user-input -p udp --dport 27015 -j ACCEPT
-A ufw-user-input -p tcp --dport 25575 -j ACCEPT
-A ufw-user-input -p tcp --dport 8212 -j ACCEPT
";
            let status = parse_ufw_rules(content, &sample_rules());
            assert!(status.game_port_allowed);
            assert!(status.query_port_allowed);
            assert!(status.rcon_port_allowed);
            assert!(status.rest_api_port_allowed);
        }

        #[test]
        fn test_port_rules_assigns_correct_protocols() {
            let rules = sample_rules();
            assert_eq!(rules[0].protocol, "udp"); // game
            assert_eq!(rules[1].protocol, "udp"); // query
            assert_eq!(rules[2].protocol, "tcp"); // rcon
            assert_eq!(rules[3].protocol, "tcp"); // rest api
        }

        #[test]
        fn test_manual_instructions_lists_every_port() {
            let rules = sample_rules();
            let msg = manual_instructions(&rules);
            assert!(msg.contains("8211/udp"));
            assert!(msg.contains("27015/udp"));
            assert!(msg.contains("25575/tcp"));
            assert!(msg.contains("8212/tcp"));
        }

        #[test]
        fn test_build_ufw_script_batches_all_four_ports_into_one_command_line() {
            // The actual fix: this must be ONE shell command line covering all ports,
            // so it goes through run_elevated (and therefore pkexec) exactly once
            // instead of once per port.
            let script = build_ufw_script("My Server", &sample_rules());
            assert_eq!(script.matches("ufw allow").count(), 4);
            assert_eq!(script.matches(" && ").count(), 3);
            assert!(script.contains("8211/udp"));
            assert!(script.contains("27015/udp"));
            assert!(script.contains("25575/tcp"));
            assert!(script.contains("8212/tcp"));
        }

        #[test]
        fn test_build_firewall_cmd_script_batches_ports_and_reload_into_one_command_line() {
            let script = build_firewall_cmd_script(&sample_rules());
            assert_eq!(script.matches("--add-port=").count(), 4);
            assert_eq!(script.matches("--reload").count(), 1);
            assert_eq!(script.matches(" && ").count(), 4); // 4 add-port + 1 reload = 5 commands, 4 joins
        }

        #[test]
        fn test_shell_quote_round_trips_through_a_real_shell_for_tricky_inputs() {
            // The security-critical property: whatever shell_quote produces must, when
            // actually parsed by a real POSIX shell, reproduce the exact original
            // string -- not something merely "probably safe" by inspection. This
            // includes attempted command substitution and quote-breakout payloads, since
            // server_name is arbitrary user input embedded in a command that runs as
            // root via pkexec.
            for input in [
                "Palworld - My Server - Game Port",
                "Foo'; rm -rf ~; echo 'gotcha",
                "just a normal name",
                "'''",
                "$(echo pwned)",
                "`echo pwned`",
                "a\"b",
                "",
            ] {
                let quoted = shell_quote(input);
                let output = std::process::Command::new("sh")
                    .arg("-c")
                    .arg(format!("printf '%s' {}", quoted))
                    .output()
                    .expect("sh must be available to run this test");
                let got = String::from_utf8_lossy(&output.stdout);
                assert_eq!(
                    got, input,
                    "shell_quote must round-trip exactly through a real shell for input {:?}",
                    input
                );
            }
        }
    }
}
