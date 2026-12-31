//! Strictly read-only Palworld existing installation detection and INI inspection.
//!
//! Never modifies, creates, renames, deletes, or executes any file inside the target directory.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use psm_core::models::Server;

use crate::directory_validation::{normalize_install_path, paths_equal};
use crate::ini_parser;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallationDetectionKind {
    ValidWithConfig,
    ValidWithoutConfig,
    ValidNoSavedWorld,
    Partial,
    MissingExecutable,
    ConfigOnly,
    Invalid,
    AlreadyRegistered,
}

impl InstallationDetectionKind {
    pub const fn label(self) -> &'static str {
        match self {
            InstallationDetectionKind::ValidWithConfig => "Valid installation with configuration",
            InstallationDetectionKind::ValidWithoutConfig => {
                "Valid installation (no generated INI yet)"
            }
            InstallationDetectionKind::ValidNoSavedWorld => "Valid installation (no saved world)",
            InstallationDetectionKind::Partial => "Partial installation detected",
            InstallationDetectionKind::MissingExecutable => "Missing PalServer executable",
            InstallationDetectionKind::ConfigOnly => "Configuration files only",
            InstallationDetectionKind::Invalid => "Not a recognized Palworld installation",
            InstallationDetectionKind::AlreadyRegistered => "Already registered in manager",
        }
    }

    pub const fn can_import(self) -> bool {
        matches!(
            self,
            InstallationDetectionKind::ValidWithConfig
                | InstallationDetectionKind::ValidWithoutConfig
                | InstallationDetectionKind::ValidNoSavedWorld
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldOrigin {
    Imported,
    Missing,
    DefaultSuggestion,
    Attention,
}

impl FieldOrigin {
    pub const fn label(self) -> &'static str {
        match self {
            FieldOrigin::Imported => "Imported",
            FieldOrigin::Missing => "Missing",
            FieldOrigin::DefaultSuggestion => "Default",
            FieldOrigin::Attention => "Attention",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ImportedConfiguration {
    pub detection: InstallationDetectionKind,
    pub install_root: PathBuf,
    pub executable_found: Option<PathBuf>,
    pub config_path: Option<PathBuf>,
    pub saved_world_present: bool,
    pub detected_platform: &'static str,
    pub branch: Option<String>,
    pub build_id: Option<String>,
    pub existing_registration: Option<(i64, String)>,

    // Parsed non-sensitive fields (missing stays `None`, never invented).
    pub server_name: Option<String>,
    pub description: Option<String>,
    pub max_players: Option<u32>,
    pub game_port: Option<u16>,
    pub query_port: Option<u16>,
    pub rcon_enabled: Option<bool>,
    pub rcon_port: Option<u16>,
    pub rest_api_enabled: Option<bool>,
    pub rest_api_port: Option<u16>,
    pub public_ip: Option<String>,

    // Sensitive credentials kept strictly masked in summaries/logs.
    pub admin_password: Option<String>,
    pub server_password: Option<String>,
    pub admin_password_configured: bool,
    pub server_password_configured: bool,

    pub unknown_keys_count: usize,
    pub malformed_warning: Option<String>,
    pub field_origins: HashMap<&'static str, FieldOrigin>,
    pub evidence: Vec<String>,
}

impl ImportedConfiguration {
    pub fn empty(raw_path: PathBuf, reason: impl Into<String>) -> Self {
        Self {
            detection: InstallationDetectionKind::Invalid,
            install_root: raw_path,
            executable_found: None,
            config_path: None,
            saved_world_present: false,
            detected_platform: "Unknown",
            branch: None,
            build_id: None,
            existing_registration: None,
            server_name: None,
            description: None,
            max_players: None,
            game_port: None,
            query_port: None,
            rcon_enabled: None,
            rcon_port: None,
            rest_api_enabled: None,
            rest_api_port: None,
            public_ip: None,
            admin_password: None,
            server_password: None,
            admin_password_configured: false,
            server_password_configured: false,
            unknown_keys_count: 0,
            malformed_warning: None,
            field_origins: HashMap::new(),
            evidence: vec![reason.into()],
        }
    }
}

/// Performs strictly read-only inspection of `raw_path` (accepting a root folder,
/// executable path, `Pal/Saved/Config/...` folder, or `PalWorldSettings.ini`).
pub fn detect_and_parse_installation(
    raw_path: &str,
    existing_servers: &[Server],
) -> ImportedConfiguration {
    let cleaned = raw_path.trim().trim_matches('"').trim();
    if cleaned.is_empty() {
        return ImportedConfiguration::empty(PathBuf::new(), "No path entered.");
    }

    let start = normalize_install_path(cleaned);
    if !start.exists() {
        return ImportedConfiguration::empty(start, "The selected path does not exist.");
    }

    let candidate_dir = if start.is_file() {
        start
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| start.clone())
    } else {
        start.clone()
    };

    // Resolve server root unambiguously: exact dir, walk up <= 5 levels, or 1-level child scan.
    let mut root = candidate_dir.clone();
    let mut exe_found = crate::process_manager::resolve_server_executable(&root);

    if exe_found.is_none() {
        let mut cur = candidate_dir.clone();
        for _ in 0..5 {
            if let Some(exe) = crate::process_manager::resolve_server_executable(&cur) {
                root = cur;
                exe_found = Some(exe);
                break;
            }
            let Some(parent) = cur.parent() else {
                break;
            };
            cur = parent.to_path_buf();
        }
    }

    if exe_found.is_none() {
        if let Ok(entries) = std::fs::read_dir(&candidate_dir) {
            for entry in entries.take(64).flatten() {
                if let Ok(ft) = entry.file_type() {
                    if ft.is_dir() && !ft.is_symlink() {
                        let sub = entry.path();
                        if let Some(exe) = crate::process_manager::resolve_server_executable(&sub) {
                            root = sub;
                            exe_found = Some(exe);
                            break;
                        }
                    }
                }
            }
        }
    }

    // Check if root matches an already registered local server before parsing.
    let dup = existing_servers
        .iter()
        .filter(|s| !s.is_remote)
        .find(|s| {
            paths_equal(
                &root,
                &normalize_install_path(&s.install_path.to_string_lossy()),
            )
        })
        .map(|s| (s.id, s.name.clone()));

    let detected_platform = detect_platform(&root, exe_found.as_deref());
    let (config_path, config_is_default) = find_config_file(&root);
    let saved_world_present = has_saved_world(&root);
    let (build_id, branch) = read_steam_manifest_metadata(&root);

    let mut evidence = Vec::new();
    if exe_found.is_some() {
        evidence.push("PalServer dedicated executable found.".to_string());
    } else {
        evidence.push("PalServer executable not found.".to_string());
    }
    if let Some(ref cfg) = config_path {
        evidence.push(if config_is_default {
            format!("Default settings template found: {}", cfg.display())
        } else {
            format!("Configuration found: {}", cfg.display())
        });
    } else {
        evidence.push("No PalWorldSettings.ini found yet.".to_string());
    }
    if saved_world_present {
        evidence.push("Existing saved world data detected (will be preserved).".to_string());
    }
    if let Some(ref bid) = build_id {
        evidence.push(format!("Steam appmanifest build {bid} detected."));
    }

    let detection = if dup.is_some() {
        InstallationDetectionKind::AlreadyRegistered
    } else if let Some(_exe) = exe_found.as_ref() {
        if config_path.is_some() && !config_is_default {
            if saved_world_present {
                InstallationDetectionKind::ValidWithConfig
            } else {
                InstallationDetectionKind::ValidNoSavedWorld
            }
        } else {
            InstallationDetectionKind::ValidWithoutConfig
        }
    } else if config_path.is_some() {
        InstallationDetectionKind::ConfigOnly
    } else if root.join("Pal").exists() || root.join("steamapps").exists() {
        InstallationDetectionKind::Partial
    } else if candidate_dir.join("PalWorldSettings.ini").is_file() {
        InstallationDetectionKind::ConfigOnly
    } else {
        InstallationDetectionKind::MissingExecutable
    };

    let mut out = ImportedConfiguration {
        detection,
        install_root: root,
        executable_found: exe_found,
        config_path: config_path.clone(),
        saved_world_present,
        detected_platform,
        branch,
        build_id,
        existing_registration: dup,
        server_name: None,
        description: None,
        max_players: None,
        game_port: None,
        query_port: None,
        rcon_enabled: None,
        rcon_port: None,
        rest_api_enabled: None,
        rest_api_port: None,
        public_ip: None,
        admin_password: None,
        server_password: None,
        admin_password_configured: false,
        server_password_configured: false,
        unknown_keys_count: 0,
        malformed_warning: None,
        field_origins: HashMap::new(),
        evidence,
    };

    if let Some(path) = config_path {
        parse_ini_into(&path, &mut out);
    }
    out
}

fn parse_ini_into(path: &Path, out: &mut ImportedConfiguration) {
    let raw = match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(err) => {
            out.malformed_warning = Some(format!("Unable to read configuration file: {err}"));
            return;
        }
    };
    let trimmed = raw.strip_prefix('\u{FEFF}').unwrap_or(&raw).trim();
    if trimmed.is_empty() {
        out.malformed_warning = Some("Configuration file is empty.".to_string());
        return;
    }

    let map = ini_parser::parse_palworld_settings(&raw);
    if map.is_empty() {
        out.malformed_warning =
            Some("No recognizable OptionSettings=(...) block found in INI file.".to_string());
        return;
    }

    let known_keys = [
        "ServerName",
        "ServerDescription",
        "ServerPlayerMaxNum",
        "PublicPort",
        "QueryPort",
        "RCONEnabled",
        "RCONPort",
        "RESTAPIEnabled",
        "RESTAPIPort",
        "PublicIP",
        "AdminPassword",
        "ServerPassword",
    ];
    out.unknown_keys_count = map
        .keys()
        .filter(|k| !known_keys.contains(&k.as_str()))
        .count();

    if let Some(v) = map.get("ServerName") {
        let s = unquote(v);
        if !s.is_empty() {
            out.server_name = Some(s);
            out.field_origins.insert("name", FieldOrigin::Imported);
        }
    }
    if let Some(v) = map.get("ServerDescription") {
        out.description = Some(unquote(v));
        out.field_origins
            .insert("description", FieldOrigin::Imported);
    }
    if let Some(v) = map.get("ServerPlayerMaxNum") {
        if let Ok(n) = v.parse::<u32>() {
            out.max_players = Some(n);
            out.field_origins
                .insert("max_players", FieldOrigin::Imported);
        } else {
            out.field_origins
                .insert("max_players", FieldOrigin::Attention);
        }
    }
    if let Some(v) = map.get("PublicPort") {
        if let Ok(p) = v.parse::<u16>() {
            out.game_port = Some(p);
            out.field_origins.insert("game_port", FieldOrigin::Imported);
        }
    }
    if let Some(v) = map.get("QueryPort") {
        if let Ok(p) = v.parse::<u16>() {
            out.query_port = Some(p);
            out.field_origins
                .insert("query_port", FieldOrigin::Imported);
        }
    }
    if let Some(v) = map.get("RCONEnabled") {
        if let Some(b) = parse_ini_bool(v) {
            out.rcon_enabled = Some(b);
            out.field_origins
                .insert("rcon_enabled", FieldOrigin::Imported);
        }
    }
    if let Some(v) = map.get("RCONPort") {
        if let Ok(p) = v.parse::<u16>() {
            out.rcon_port = Some(p);
            out.field_origins.insert("rcon_port", FieldOrigin::Imported);
        }
    }
    if let Some(v) = map.get("RESTAPIEnabled") {
        if let Some(b) = parse_ini_bool(v) {
            out.rest_api_enabled = Some(b);
            out.field_origins
                .insert("rest_api_enabled", FieldOrigin::Imported);
        }
    }
    if let Some(v) = map.get("RESTAPIPort") {
        if let Ok(p) = v.parse::<u16>() {
            out.rest_api_port = Some(p);
            out.field_origins
                .insert("rest_api_port", FieldOrigin::Imported);
        }
    }
    if let Some(v) = map.get("PublicIP") {
        let s = unquote(v);
        if !s.is_empty() {
            out.public_ip = Some(s);
            out.field_origins.insert("public_ip", FieldOrigin::Imported);
        }
    }
    if let Some(v) = map.get("AdminPassword") {
        let p = unquote(v);
        if !p.is_empty() {
            out.admin_password = Some(p);
            out.admin_password_configured = true;
            out.field_origins
                .insert("admin_password", FieldOrigin::Imported);
        }
    }
    if let Some(v) = map.get("ServerPassword") {
        let p = unquote(v);
        if !p.is_empty() {
            out.server_password = Some(p);
            out.server_password_configured = true;
            out.field_origins
                .insert("server_password", FieldOrigin::Imported);
        }
    }
}

fn find_config_file(root: &Path) -> (Option<PathBuf>, bool) {
    let win_cfg = root
        .join("Pal")
        .join("Saved")
        .join("Config")
        .join("WindowsServer")
        .join("PalWorldSettings.ini");
    let lin_cfg = root
        .join("Pal")
        .join("Saved")
        .join("Config")
        .join("LinuxServer")
        .join("PalWorldSettings.ini");
    if win_cfg.is_file() {
        return (Some(win_cfg), false);
    }
    if lin_cfg.is_file() {
        return (Some(lin_cfg), false);
    }
    let default_cfg = root.join("DefaultPalWorldSettings.ini");
    if default_cfg.is_file() {
        return (Some(default_cfg), true);
    }
    (None, false)
}

fn has_saved_world(root: &Path) -> bool {
    let save_games = root.join("Pal").join("Saved").join("SaveGames");
    save_games.is_dir()
        && std::fs::read_dir(&save_games)
            .ok()
            .is_some_and(|mut it| it.next().is_some())
}

fn detect_platform(root: &Path, exe: Option<&Path>) -> &'static str {
    if let Some(p) = exe {
        let name = p
            .file_name()
            .map(|n| n.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();
        if name.ends_with(".exe") {
            return "Windows";
        }
        if name.ends_with(".sh") {
            return "Linux";
        }
    }
    if root
        .join("Pal")
        .join("Saved")
        .join("Config")
        .join("WindowsServer")
        .exists()
    {
        return "Windows";
    }
    if root
        .join("Pal")
        .join("Saved")
        .join("Config")
        .join("LinuxServer")
        .exists()
    {
        return "Linux";
    }
    "Unknown"
}

fn read_steam_manifest_metadata(root: &Path) -> (Option<String>, Option<String>) {
    let manifest = root.join("steamapps").join("appmanifest_2394010.acf");
    let Ok(content) = std::fs::read_to_string(&manifest) else {
        return (None, None);
    };
    let build_id = extract_acf_value(&content, "buildid");
    let beta_key = extract_acf_value(&content, "BetaKey").filter(|s| !s.is_empty());
    (build_id, beta_key)
}

fn extract_acf_value(content: &str, key: &str) -> Option<String> {
    for line in content.lines() {
        let t = line.trim();
        let needle = format!("\"{key}\"");
        if let Some(rest) = t.strip_prefix(&needle) {
            let trimmed = rest.trim();
            if let Some(val) = trimmed.strip_prefix('"') {
                if let Some(end) = val.find('"') {
                    return Some(val[..end].to_string());
                }
            }
        }
    }
    None
}

fn parse_ini_bool(raw: &str) -> Option<bool> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "true" | "1" => Some(true),
        "false" | "0" => Some(false),
        _ => None,
    }
}

fn unquote(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.len() >= 2 && trimmed.starts_with('"') && trimmed.ends_with('"') {
        trimmed[1..trimmed.len() - 1].replace("\\\"", "\"")
    } else {
        trimmed.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot_tree(root: &Path) -> HashMap<PathBuf, Vec<u8>> {
        let mut out = HashMap::new();
        for entry in walkdir::WalkDir::new(root).into_iter().flatten() {
            if entry.file_type().is_file() {
                let rel = entry.path().strip_prefix(root).unwrap().to_path_buf();
                out.insert(rel, std::fs::read(entry.path()).unwrap());
            }
        }
        out
    }

    #[test]
    fn import_parses_bom_crlf_quoted_commas_and_preserves_every_file_untouched() {
        let tmp = tempfile::tempdir().unwrap();
        let srv = tmp.path().join("ExistingSrv");
        let cfg_dir = srv
            .join("Pal")
            .join("Saved")
            .join("Config")
            .join("WindowsServer");
        let world_dir = srv
            .join("Pal")
            .join("Saved")
            .join("SaveGames")
            .join("0")
            .join("WORLD1");
        let steam_dir = srv.join("steamapps");
        std::fs::create_dir_all(&cfg_dir).unwrap();
        std::fs::create_dir_all(&world_dir).unwrap();
        std::fs::create_dir_all(&steam_dir).unwrap();

        std::fs::write(srv.join("PalServer.exe"), b"MZ-synthetic-fixture").unwrap();
        std::fs::write(world_dir.join("Level.sav"), b"WORLD-PROGRESS-BYTES").unwrap();
        std::fs::write(srv.join("custom_user_note.txt"), b"do-not-touch").unwrap();
        std::fs::write(
            steam_dir.join("appmanifest_2394010.acf"),
            "\"AppState\"\n{\n\t\"buildid\"\t\"24181105\"\n}\n",
        )
        .unwrap();

        let ini = "\u{FEFF}[/Script/Pal.PalGameWorldSettings]\r\nOptionSettings=(ServerName=\"Guild, West\",ServerDescription=\"Hello, friends!\",PublicPort=8221,QueryPort=27025,RCONEnabled=True,RCONPort=25585,RESTAPIEnabled=False,RESTAPIPort=8222,ServerPlayerMaxNum=24,AdminPassword=\"TopSecret123\",CustomFutureKey=KeepMe)\r\n";
        std::fs::write(cfg_dir.join("PalWorldSettings.ini"), ini.as_bytes()).unwrap();

        let before = snapshot_tree(&srv);
        let parsed = detect_and_parse_installation(&srv.to_string_lossy(), &[]);
        let after = snapshot_tree(&srv);

        assert_eq!(
            before, after,
            "import must NEVER alter or add any file on disk"
        );
        assert_eq!(parsed.detection, InstallationDetectionKind::ValidWithConfig);
        assert_eq!(parsed.server_name.as_deref(), Some("Guild, West"));
        assert_eq!(parsed.description.as_deref(), Some("Hello, friends!"));
        assert_eq!(parsed.game_port, Some(8221));
        assert_eq!(parsed.query_port, Some(27025));
        assert_eq!(parsed.rcon_enabled, Some(true));
        assert_eq!(parsed.rest_api_enabled, Some(false));
        assert_eq!(parsed.max_players, Some(24));
        assert!(parsed.admin_password_configured);
        assert!(parsed.saved_world_present);
        assert_eq!(parsed.build_id.as_deref(), Some("24181105"));
        assert_eq!(parsed.branch, None, "missing BetaKey must stay unknown");
        assert!(parsed.unknown_keys_count >= 1);
    }

    #[test]
    fn missing_config_and_malformed_ini_do_not_invent_admin_password() {
        let tmp = tempfile::tempdir().unwrap();
        let srv = tmp.path().join("NoCfg");
        std::fs::create_dir_all(&srv).unwrap();
        std::fs::write(srv.join("PalServer.exe"), b"MZ").unwrap();

        let parsed = detect_and_parse_installation(&srv.to_string_lossy(), &[]);
        assert_eq!(
            parsed.detection,
            InstallationDetectionKind::ValidWithoutConfig
        );
        assert_eq!(parsed.admin_password, None);
        assert!(!parsed.admin_password_configured);

        let bad_dir = srv
            .join("Pal")
            .join("Saved")
            .join("Config")
            .join("WindowsServer");
        std::fs::create_dir_all(&bad_dir).unwrap();
        std::fs::write(bad_dir.join("PalWorldSettings.ini"), "not valid ini").unwrap();
        let bad = detect_and_parse_installation(&srv.to_string_lossy(), &[]);
        assert!(bad.malformed_warning.is_some());
    }
}
