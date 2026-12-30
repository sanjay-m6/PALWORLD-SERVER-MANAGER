//! Structured domain error hierarchy for Palworld Server Manager.

use thiserror::Error;

/// Unified application error covering all native backend and shell domains.
#[derive(Debug, Error)]
pub enum AppError {
    #[error("Database error: {0}")]
    Database(String),

    #[error("Filesystem error: {0}")]
    Filesystem(String),

    #[error("Configuration error: {0}")]
    Configuration(String),

    #[error("Network error: {0}")]
    Network(String),

    #[error("Installation error: {0}")]
    Installation(String),

    #[error("Server process error: {0}")]
    ServerProcess(String),

    #[error("Backup error: {0}")]
    Backup(String),

    #[error("Scheduler error: {0}")]
    Scheduler(String),

    #[error("Discord error: {0}")]
    Discord(String),

    #[error("RCON error: {0}")]
    Rcon(String),

    #[error("Platform error: {0}")]
    Platform(String),

    #[error("Rendering error: {0}")]
    Rendering(String),

    #[error("Initialization error: {0}")]
    Initialization(String),

    #[error("Operation cancelled")]
    Cancelled,
}

pub type AppResult<T> = Result<T, AppError>;

impl From<std::io::Error> for AppError {
    fn from(err: std::io::Error) -> Self {
        Self::Filesystem(err.to_string())
    }
}

impl From<serde_json::Error> for AppError {
    fn from(err: serde_json::Error) -> Self {
        Self::Configuration(err.to_string())
    }
}
