//! Shared validation helpers for paths, ports, names, and external URLs.

use crate::error::{AppError, AppResult};

/// Ensures an external URL uses an explicit `http` or `https` scheme.
pub fn validate_external_url(url: &str) -> AppResult<&str> {
    let trimmed = url.trim();
    if trimmed.starts_with("https://") || trimmed.starts_with("http://") {
        Ok(trimmed)
    } else {
        Err(AppError::Platform(format!(
            "Refusing to open non-HTTP(S) URL: {}",
            trimmed
        )))
    }
}

/// Validates that a port number is non-zero.
pub fn validate_port(port: u16, label: &str) -> AppResult<u16> {
    if port == 0 {
        return Err(AppError::Configuration(format!(
            "{} must be between 1 and 65535",
            label
        )));
    }
    Ok(port)
}

/// Validates that a server display name is non-empty.
pub fn validate_server_name(name: &str) -> AppResult<&str> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(AppError::Configuration(
            "Server name cannot be empty".to_string(),
        ));
    }
    Ok(trimmed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_http_and_https_only() {
        assert!(validate_external_url("https://github.com/sanjay-m6").is_ok());
        assert!(validate_external_url("http://example.com").is_ok());
        assert!(validate_external_url("file:///etc/passwd").is_err());
        assert!(validate_external_url("javascript:alert(1)").is_err());
    }

    #[test]
    fn rejects_zero_port_and_empty_name() {
        assert!(validate_port(0, "game_port").is_err());
        assert!(validate_port(8211, "game_port").is_ok());
        assert!(validate_server_name("   ").is_err());
        assert!(validate_server_name("My Server").is_ok());
    }
}
