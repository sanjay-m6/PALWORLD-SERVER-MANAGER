//! Native folder opening and safe external HTTP(S) URL launching.

use std::path::Path;

use psm_core::error::{AppError, AppResult};
use psm_core::validation::validate_external_url;

/// Opens a local folder or file path in the OS file explorer.
pub fn open_folder(path: &Path) -> AppResult<()> {
    if !path.exists() {
        return Err(AppError::Filesystem(format!(
            "Path does not exist: {}",
            path.display()
        )));
    }
    open::that_detached(path)
        .map_err(|e| AppError::Platform(format!("Failed to open '{}': {}", path.display(), e)))
}

/// Opens an external URL after validating it uses `http://` or `https://`.
pub fn open_external_url(url: &str) -> AppResult<()> {
    let validated = validate_external_url(url)?;
    open::that_detached(validated)
        .map_err(|e| AppError::Platform(format!("Failed to open URL '{}': {}", validated, e)))
}
