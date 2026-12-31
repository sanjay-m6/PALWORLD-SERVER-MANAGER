//! Modular, independently testable SteamCMD discovery, argument construction,
//! real-time output parsing, and safe archive bootstrap.

pub mod arguments;
pub mod bootstrap;
pub mod detection;
pub mod parser;

pub use arguments::{
    build_steamcmd_args, validate_branch, SteamCmdOperation, PALWORLD_SERVER_APP_ID,
};
pub use bootstrap::{
    install_steamcmd_safe, safe_extract_targz, safe_extract_zip, ArchiveLimits, BootstrapProgress,
};
pub use detection::{
    detect_steamcmd, validate_candidate, SteamCmdDiscovery, SteamCmdSource, SteamCmdStatus,
};
pub use parser::{parse_steamcmd_line, redact_steam_line, ParsedSteamEvent};
