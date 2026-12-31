//! Safe, read-only directory validation and cross-platform folder name suggestion.
//!
//! Never creates directories, never writes probe files, never deletes user data,
//! and never recursively scans unrelated user directories.

use std::path::{Component, Path, PathBuf};

use psm_core::models::Server;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectoryStatus {
    /// Target does not exist yet, parent directory exists and looks valid.
    AbsentReady,
    /// Target exists and is empty.
    EmptyReady,
    /// Target exists and contains a recognizable Palworld dedicated server installation.
    ExistingInstallation,
    /// Target exists and contains unrelated files (must not be overwritten for new installs).
    NonEmptyUnrelated,
    /// Path points to a regular file instead of a directory.
    IsFile,
    /// Path is empty or blank.
    EmptyPath,
    /// Path is a filesystem root (e.g. `C:\` or `/`).
    FilesystemRoot,
    /// Nearest existing parent directory does not exist.
    MissingParent,
    /// Path overlaps or equals an already registered local server installation.
    OverlapsRegistered,
    /// Access denied or unreadable metadata.
    PermissionDenied,
}

#[derive(Debug, Clone)]
pub struct DirectoryAssessment {
    pub raw_input: String,
    pub normalized: PathBuf,
    pub status: DirectoryStatus,
    pub exists: bool,
    pub is_dir: bool,
    pub is_empty: Option<bool>,
    pub has_palworld_indicators: bool,
    pub overlapping_server: Option<(i64, String)>,
    pub disk_available_bytes: Option<u64>,
    pub message: String,
    pub permission_uncertain: bool,
}

impl DirectoryAssessment {
    pub fn is_valid_for_new_server(&self) -> bool {
        matches!(
            self.status,
            DirectoryStatus::AbsentReady | DirectoryStatus::EmptyReady
        )
    }
}

/// Sanitizes a human-readable server display name into a filesystem-safe folder name
/// without altering the user's actual display name.
pub fn sanitize_directory_name(display_name: &str) -> String {
    let mut out = String::with_capacity(display_name.len());
    for ch in display_name.trim().chars() {
        if ch.is_control() {
            continue;
        }
        match ch {
            '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => {}
            c if c.is_whitespace() => {
                if !out.ends_with('_') && !out.is_empty() {
                    out.push('_');
                }
            }
            c => out.push(c),
        }
    }
    let trimmed = out.trim_matches(['.', ' ', '_']);
    let mut limited: String = trimmed.chars().take(64).collect();
    limited = limited.trim_end_matches(['.', ' ']).to_string();
    if limited.is_empty() {
        return "PalworldServer".to_string();
    }
    if is_windows_reserved_name(&limited) {
        return format!("{limited}_Server");
    }
    limited
}

/// Returns true if `name` (without extension) matches a Windows reserved device name.
pub fn is_windows_reserved_name(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or(name).to_ascii_uppercase();
    matches!(
        stem.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

/// Suggests a default new-server directory under `base_dir` (or OS-appropriate default root).
pub fn suggest_server_directory(display_name: &str, base_dir: Option<&Path>) -> PathBuf {
    let folder = sanitize_directory_name(display_name);
    let root = if let Some(b) = base_dir.filter(|p| !p.as_os_str().is_empty()) {
        b.to_path_buf()
    } else if cfg!(target_os = "windows") {
        PathBuf::from(r"C:\PalworldServers")
    } else {
        std::env::var_os("HOME")
            .map(|h| PathBuf::from(h).join("palworld-servers"))
            .unwrap_or_else(|| PathBuf::from("/opt/palworld-servers"))
    };
    root.join(folder)
}

/// Strips accidental surrounding quotes and resolves the nearest existing ancestor when possible.
pub fn normalize_install_path(raw: &str) -> PathBuf {
    let cleaned = raw.trim().trim_matches('"').trim();
    if cleaned.is_empty() {
        return PathBuf::new();
    }
    let path = PathBuf::from(cleaned);
    if path.exists() {
        if let Ok(canon) = std::fs::canonicalize(&path) {
            return strip_windows_verbatim(canon);
        }
    }
    // Walk up to the nearest existing ancestor and re-attach remaining suffixes.
    let mut suffix: Vec<std::ffi::OsString> = Vec::new();
    let mut cur = path.as_path();
    while !cur.exists() {
        let Some(name) = cur.file_name() else {
            break;
        };
        suffix.push(name.to_os_string());
        let Some(parent) = cur.parent() else {
            break;
        };
        cur = parent;
    }
    if cur.exists() {
        if let Ok(mut base) = std::fs::canonicalize(cur) {
            base = strip_windows_verbatim(base);
            for part in suffix.into_iter().rev() {
                base.push(part);
            }
            return base;
        }
    }
    path
}

/// Component-aware path overlap check rejecting misleading string prefixes (`C:\srv\a` vs `C:\srv\ab`).
pub fn paths_overlap(a: &Path, b: &Path) -> bool {
    let comps_a = normalized_components(a);
    let comps_b = normalized_components(b);
    if comps_a.is_empty() || comps_b.is_empty() {
        return false;
    }
    let min_len = comps_a.len().min(comps_b.len());
    (0..min_len).all(|i| comps_a[i] == comps_b[i])
}

/// Exact path equality using component normalization (Windows case-insensitive).
pub fn paths_equal(a: &Path, b: &Path) -> bool {
    let comps_a = normalized_components(a);
    let comps_b = normalized_components(b);
    !comps_a.is_empty() && comps_a == comps_b
}

/// Stable string key suitable for transactional DB duplicate detection.
pub fn path_comparison_key(raw: &str) -> String {
    let norm = normalize_install_path(raw);
    let s = norm.to_string_lossy().replace('\\', "/");
    let trimmed = s.trim_end_matches('/');
    if cfg!(target_os = "windows") {
        trimmed.to_ascii_lowercase()
    } else {
        trimmed.to_string()
    }
}

/// Read-only filesystem inspection for a proposed or existing installation path.
pub fn assess_directory(raw_path: &str, existing_servers: &[Server]) -> DirectoryAssessment {
    let cleaned = raw_path.trim().trim_matches('"').trim();
    if cleaned.is_empty() {
        return DirectoryAssessment {
            raw_input: raw_path.to_string(),
            normalized: PathBuf::new(),
            status: DirectoryStatus::EmptyPath,
            exists: false,
            is_dir: false,
            is_empty: None,
            has_palworld_indicators: false,
            overlapping_server: None,
            disk_available_bytes: None,
            message: "Choose or enter an installation directory.".to_string(),
            permission_uncertain: false,
        };
    }

    let normalized = normalize_install_path(cleaned);
    let is_root = is_filesystem_root(&normalized);
    if is_root {
        return DirectoryAssessment {
            raw_input: raw_path.to_string(),
            normalized,
            status: DirectoryStatus::FilesystemRoot,
            exists: true,
            is_dir: true,
            is_empty: Some(false),
            has_palworld_indicators: false,
            overlapping_server: None,
            disk_available_bytes: None,
            message: "Cannot use a filesystem root directory as a server folder.".to_string(),
            permission_uncertain: false,
        };
    }

    // Check overlap against already registered local servers first (component-aware).
    let overlap = existing_servers
        .iter()
        .filter(|s| !s.is_remote)
        .find(|s| {
            let existing_norm = normalize_install_path(&s.install_path.to_string_lossy());
            paths_overlap(&normalized, &existing_norm)
        })
        .map(|s| (s.id, s.name.clone()));

    let disk_available_bytes = query_disk_free_bytes(&normalized);

    match std::fs::metadata(&normalized) {
        Ok(meta) => {
            if !meta.is_dir() {
                return DirectoryAssessment {
                    raw_input: raw_path.to_string(),
                    normalized,
                    status: DirectoryStatus::IsFile,
                    exists: true,
                    is_dir: false,
                    is_empty: None,
                    has_palworld_indicators: false,
                    overlapping_server: overlap,
                    disk_available_bytes,
                    message: "The selected path points to a file, not a directory.".to_string(),
                    permission_uncertain: false,
                };
            }
            if let Some((eid, ename)) = overlap {
                return DirectoryAssessment {
                    raw_input: raw_path.to_string(),
                    normalized,
                    status: DirectoryStatus::OverlapsRegistered,
                    exists: true,
                    is_dir: true,
                    is_empty: None,
                    has_palworld_indicators: has_palworld_markers(Path::new(cleaned)),
                    overlapping_server: Some((eid, ename.clone())),
                    disk_available_bytes,
                    message: format!(
                        "Path overlaps registered server \"{ename}\" (ID {eid}). Choose a separate folder."
                    ),
                    permission_uncertain: false,
                };
            }

            let indicators = has_palworld_markers(&normalized);
            match std::fs::read_dir(&normalized) {
                Ok(mut iter) => {
                    let is_empty = iter.next().is_none();
                    let (status, message) = if is_empty {
                        (
                            DirectoryStatus::EmptyReady,
                            "Empty directory is ready for registration (write permission not verified without creating files).".to_string(),
                        )
                    } else if indicators {
                        (
                            DirectoryStatus::ExistingInstallation,
                            "Existing Palworld installation indicators detected. Use Import Existing Server to preserve files and worlds.".to_string(),
                        )
                    } else {
                        (
                            DirectoryStatus::NonEmptyUnrelated,
                            "Directory is not empty and contains unrelated files. Choose a dedicated empty folder.".to_string(),
                        )
                    };
                    DirectoryAssessment {
                        raw_input: raw_path.to_string(),
                        normalized,
                        status,
                        exists: true,
                        is_dir: true,
                        is_empty: Some(is_empty),
                        has_palworld_indicators: indicators,
                        overlapping_server: None,
                        disk_available_bytes,
                        message,
                        permission_uncertain: true,
                    }
                }
                Err(err) => DirectoryAssessment {
                    raw_input: raw_path.to_string(),
                    normalized,
                    status: DirectoryStatus::PermissionDenied,
                    exists: true,
                    is_dir: true,
                    is_empty: None,
                    has_palworld_indicators: indicators,
                    overlapping_server: None,
                    disk_available_bytes,
                    message: format!("Unable to inspect directory contents: {err}"),
                    permission_uncertain: true,
                },
            }
        }
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            if let Some((eid, ename)) = overlap {
                return DirectoryAssessment {
                    raw_input: raw_path.to_string(),
                    normalized,
                    status: DirectoryStatus::OverlapsRegistered,
                    exists: false,
                    is_dir: false,
                    is_empty: None,
                    has_palworld_indicators: false,
                    overlapping_server: Some((eid, ename.clone())),
                    disk_available_bytes,
                    message: format!("Path overlaps registered server \"{ename}\" (ID {eid})."),
                    permission_uncertain: false,
                };
            }
            let parent_ok = normalized.parent().is_some_and(Path::exists);
            if parent_ok {
                DirectoryAssessment {
                    raw_input: raw_path.to_string(),
                    normalized,
                    status: DirectoryStatus::AbsentReady,
                    exists: false,
                    is_dir: false,
                    is_empty: None,
                    has_palworld_indicators: false,
                    overlapping_server: None,
                    disk_available_bytes,
                    message: "Folder will be created during installation (not during registration). Write permission not tested.".to_string(),
                    permission_uncertain: true,
                }
            } else {
                DirectoryAssessment {
                    raw_input: raw_path.to_string(),
                    normalized,
                    status: DirectoryStatus::MissingParent,
                    exists: false,
                    is_dir: false,
                    is_empty: None,
                    has_palworld_indicators: false,
                    overlapping_server: None,
                    disk_available_bytes,
                    message: "Parent directory does not exist. Select an accessible base folder."
                        .to_string(),
                    permission_uncertain: true,
                }
            }
        }
        Err(err) => DirectoryAssessment {
            raw_input: raw_path.to_string(),
            normalized,
            status: DirectoryStatus::PermissionDenied,
            exists: false,
            is_dir: false,
            is_empty: None,
            has_palworld_indicators: false,
            overlapping_server: overlap,
            disk_available_bytes,
            message: format!("Cannot access path: {err}"),
            permission_uncertain: true,
        },
    }
}

fn has_palworld_markers(dir: &Path) -> bool {
    crate::process_manager::resolve_server_executable(dir).is_some()
        || dir.join("Pal").join("Saved").exists()
        || dir.join("DefaultPalWorldSettings.ini").exists()
        || dir
            .join("steamapps")
            .join("appmanifest_2394010.acf")
            .exists()
}

fn is_filesystem_root(path: &Path) -> bool {
    path.parent().is_none()
}

fn normalized_components(path: &Path) -> Vec<String> {
    path.components()
        .filter_map(|c| match c {
            Component::Prefix(p) => Some(p.as_os_str().to_string_lossy().to_ascii_lowercase()),
            Component::RootDir => Some("/".to_string()),
            Component::Normal(s) => {
                let raw = s.to_string_lossy();
                if cfg!(target_os = "windows") {
                    Some(raw.to_ascii_lowercase())
                } else {
                    Some(raw.into_owned())
                }
            }
            Component::CurDir | Component::ParentDir => None,
        })
        .collect()
}

fn strip_windows_verbatim(path: PathBuf) -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        let s = path.to_string_lossy();
        if let Some(rest) = s.strip_prefix(r"\\?\UNC\") {
            return PathBuf::from(format!(r"\\{rest}"));
        }
        if let Some(rest) = s.strip_prefix(r"\\?\") {
            return PathBuf::from(rest);
        }
    }
    path
}

fn query_disk_free_bytes(path: &Path) -> Option<u64> {
    let mut probe = path;
    while !probe.exists() {
        probe = probe.parent()?;
    }
    let canon = std::fs::canonicalize(probe).unwrap_or_else(|_| probe.to_path_buf());
    let disks = sysinfo::Disks::new_with_refreshed_list();
    disks
        .iter()
        .filter(|d| canon.starts_with(d.mount_point()))
        .max_by_key(|d| d.mount_point().as_os_str().len())
        .map(sysinfo::Disk::available_space)
}

#[cfg(test)]
mod tests {
    use super::*;
    use psm_core::models::{RconConfig, RestApiConfig, ServerPorts, ServerStatus};

    fn dummy_server(id: i64, name: &str, path: PathBuf) -> Server {
        Server {
            id,
            name: name.into(),
            description: String::new(),
            install_path: path,
            save_path: String::new(),
            status: ServerStatus::Stopped,
            ports: ServerPorts {
                game_port: 8211,
                query_port: 27015,
                rcon_port: 25575,
                rest_api_port: 8212,
            },
            rcon_config: RconConfig {
                enabled: false,
                password: String::new(),
            },
            rest_api_config: RestApiConfig {
                enabled: false,
                port: 8212,
            },
            max_players: 32,
            admin_password: String::new(),
            server_password: None,
            is_public: false,
            preset: "Balanced".into(),
            startup_args: None,
            crossplay_platforms: String::new(),
            auto_start: false,
            auto_restart_schedule: None,
            created_at: String::new(),
            last_started: None,
            config_json: "{}".into(),
            branch: "public".into(),
            host: "127.0.0.1".into(),
            is_remote: false,
            auto_restart: false,
            run_as_admin: false,
            optimize_ram: false,
        }
    }

    #[test]
    fn sanitizes_reserved_invalid_unicode_and_trailing_names() {
        assert_eq!(sanitize_directory_name("CON"), "CON_Server");
        assert_eq!(sanitize_directory_name("com1.txt"), "com1.txt_Server");
        assert_eq!(
            sanitize_directory_name("My:Cool/Server?*  .."),
            "MyCoolServer"
        );
        assert_eq!(sanitize_directory_name("   "), "PalworldServer");
        assert_eq!(sanitize_directory_name("தமிழ் சர்வர்"), "தமிழ்_சர்வர்");
    }

    #[test]
    fn component_overlap_rejects_prefix_false_positives() {
        assert!(!paths_overlap(
            Path::new(r"C:\Servers\Alpha"),
            Path::new(r"C:\Servers\Alpha2")
        ));
        assert!(paths_overlap(
            Path::new(r"C:\Servers\Alpha"),
            Path::new(r"C:\Servers\Alpha\Sub")
        ));
    }

    #[test]
    fn assesses_absent_empty_nonempty_file_and_overlap_without_modifying_disk() {
        let tmp = tempfile::tempdir().unwrap();
        let existing_reg = tmp.path().join("Registered");
        std::fs::create_dir_all(&existing_reg).unwrap();
        let servers = vec![dummy_server(1, "Primary", existing_reg.clone())];

        let absent = tmp.path().join("New Palworld データ");
        let a1 = assess_directory(&absent.to_string_lossy(), &servers);
        assert_eq!(a1.status, DirectoryStatus::AbsentReady);
        assert!(a1.is_valid_for_new_server());
        assert!(!absent.exists(), "validation must never create directories");

        let empty = tmp.path().join("EmptyDir");
        std::fs::create_dir_all(&empty).unwrap();
        assert_eq!(
            assess_directory(&empty.to_string_lossy(), &servers).status,
            DirectoryStatus::EmptyReady
        );

        let unrelated = tmp.path().join("Unrelated");
        std::fs::create_dir_all(&unrelated).unwrap();
        std::fs::write(unrelated.join("notes.txt"), "keep").unwrap();
        assert_eq!(
            assess_directory(&unrelated.to_string_lossy(), &servers).status,
            DirectoryStatus::NonEmptyUnrelated
        );

        let file = tmp.path().join("file.txt");
        std::fs::write(&file, "x").unwrap();
        assert_eq!(
            assess_directory(&file.to_string_lossy(), &servers).status,
            DirectoryStatus::IsFile
        );

        let sub = existing_reg.join("child");
        assert_eq!(
            assess_directory(&sub.to_string_lossy(), &servers).status,
            DirectoryStatus::OverlapsRegistered
        );

        let missing_parent = tmp.path().join("no_such_parent").join("srv");
        assert_eq!(
            assess_directory(&missing_parent.to_string_lossy(), &servers).status,
            DirectoryStatus::MissingParent
        );
    }
}
