//! Safe native SteamCMD argument construction (zero shell string concatenation).
//!
//! Official Palworld Dedicated Server Steam App ID: `2394010` (`+login anonymous`).

use std::ffi::OsString;
use std::path::Path;

pub const PALWORLD_SERVER_APP_ID: &str = "2394010";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SteamCmdOperation {
    /// Fresh server installation (`validate` included for completeness).
    FreshInstall,
    /// Ordinary server update (omits `validate` so custom/modded files aren't blindly replaced).
    Update,
    /// Explicit user-confirmed validation and repair (`validate` appended).
    ValidateRepair,
}

impl SteamCmdOperation {
    pub const fn includes_validate(self) -> bool {
        matches!(
            self,
            SteamCmdOperation::FreshInstall | SteamCmdOperation::ValidateRepair
        )
    }

    pub const fn label(self) -> &'static str {
        match self {
            SteamCmdOperation::FreshInstall => "Install Server",
            SteamCmdOperation::Update => "Update Server",
            SteamCmdOperation::ValidateRepair => "Validate & Repair",
        }
    }
}

/// Validates a Steam deployment branch key without mutating custom keys into `"public"`.
pub fn validate_branch(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok("public".to_string());
    }
    if trimmed.len() > 64 {
        return Err("Branch key exceeds 64 characters.".to_string());
    }
    if trimmed.starts_with('-') || trimmed.starts_with('+') {
        return Err("Branch key cannot start with '-' or '+'.".to_string());
    }
    if !trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
    {
        return Err(
            "Branch key contains invalid characters. Use letters, digits, '.', '_', or '-'."
                .to_string(),
        );
    }
    Ok(trimmed.to_string())
}

/// Builds separate native `OsString` arguments suitable for `tokio::process::Command::args`.
/// Handles spaces and Unicode paths cleanly without inserting manual quote characters.
pub fn build_steamcmd_args(
    install_dir: &Path,
    op: SteamCmdOperation,
    branch: &str,
) -> Result<Vec<OsString>, String> {
    let raw_dir = install_dir.as_os_str();
    if raw_dir.is_empty() {
        return Err("Installation directory is empty.".to_string());
    }
    let dir_str = install_dir.to_string_lossy();
    if dir_str.contains('\0') {
        return Err("Installation directory contains an embedded NUL character.".to_string());
    }
    if dir_str.contains('"') {
        return Err("Installation directory must not contain quote characters.".to_string());
    }
    if install_dir.parent().is_none() {
        return Err("Cannot pass a filesystem root as installation directory.".to_string());
    }

    let safe_branch = validate_branch(branch)?;

    let mut args: Vec<OsString> = vec![
        OsString::from("+force_install_dir"),
        install_dir.as_os_str().to_os_string(),
        OsString::from("+login"),
        OsString::from("anonymous"),
        OsString::from("+app_update"),
        OsString::from(PALWORLD_SERVER_APP_ID),
    ];

    if !safe_branch.eq_ignore_ascii_case("public") {
        args.push(OsString::from("-beta"));
        args.push(OsString::from(safe_branch));
    }

    if op.includes_validate() {
        args.push(OsString::from("validate"));
    }

    args.push(OsString::from("+quit"));
    Ok(args)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs_distinct_args_preserving_spaces_and_branch() {
        let dir = Path::new(r"D:\Palworld Servers\Server One");

        let fresh = build_steamcmd_args(dir, SteamCmdOperation::FreshInstall, "public").unwrap();
        assert_eq!(fresh[0], "+force_install_dir");
        assert_eq!(fresh[1], dir.as_os_str());
        assert!(fresh.iter().any(|a| a == "2394010"));
        assert!(fresh.iter().any(|a| a == "validate"));
        assert!(!fresh.iter().any(|a| a == "-beta"));
        assert_eq!(fresh.last().unwrap(), "+quit");

        let upd = build_steamcmd_args(dir, SteamCmdOperation::Update, "staging_v2").unwrap();
        assert!(upd
            .windows(2)
            .any(|w| w[0] == "-beta" && w[1] == "staging_v2"));
        assert!(
            !upd.iter().any(|a| a == "validate"),
            "ordinary updates must not pass validate automatically"
        );

        let repair = build_steamcmd_args(dir, SteamCmdOperation::ValidateRepair, "public").unwrap();
        assert!(repair.iter().any(|a| a == "validate"));
    }

    #[test]
    fn rejects_command_like_branch_and_quoted_paths() {
        assert!(validate_branch("+quit").is_err());
        assert!(validate_branch("-force").is_err());
        assert!(validate_branch("bad branch").is_err());
        assert!(validate_branch("ok_branch-1.2").is_ok());

        assert!(build_steamcmd_args(
            Path::new(r#"D:\Bad"Path"#),
            SteamCmdOperation::FreshInstall,
            "public",
        )
        .is_err());
        assert!(
            build_steamcmd_args(Path::new(r"C:\"), SteamCmdOperation::FreshInstall, "public",)
                .is_err()
        );
    }
}
