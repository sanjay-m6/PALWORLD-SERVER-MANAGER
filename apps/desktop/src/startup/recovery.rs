//! Startup error classification, user-friendly recovery copy, and sanitized diagnostics.

use std::path::PathBuf;

use psm_core::redact::redact_sensitive_text;

use crate::startup::copy::{self, StartupLocale};
use crate::startup::stage::StartupStage;

/// Honest classification of startup failures for recovery presentation and safe-mode eligibility.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartupErrorKind {
    DatabaseLocked,
    DatabaseCorrupt,
    DatabaseUnsupportedSchema,
    DatabaseInterruptedMigration,
    PermissionDenied,
    FilesystemInvalid,
    DiskSpaceFull,
    RequiredResourceMissing,
    #[allow(dead_code)]
    OptionalResourceFailed,
    ServiceInitFailed,
    RendererFailed,
    Unexpected,
}

impl StartupErrorKind {
    /// Whether this error represents a failure that the user can reasonably retry in-place.
    pub const fn is_recoverable(self) -> bool {
        matches!(
            self,
            StartupErrorKind::DatabaseLocked
                | StartupErrorKind::PermissionDenied
                | StartupErrorKind::FilesystemInvalid
                | StartupErrorKind::DiskSpaceFull
                | StartupErrorKind::ServiceInitFailed
                | StartupErrorKind::OptionalResourceFailed
                | StartupErrorKind::Unexpected
        )
    }

    /// Safe mode MUST never silently bypass database corruption, lock, or unsupported schema.
    pub const fn allows_safe_mode_continue(self) -> bool {
        matches!(
            self,
            StartupErrorKind::ServiceInitFailed | StartupErrorKind::OptionalResourceFailed
        )
    }

    /// Short machine identifier used in sanitized diagnostics.
    pub const fn code(self) -> &'static str {
        match self {
            StartupErrorKind::DatabaseLocked => "DB_LOCKED",
            StartupErrorKind::DatabaseCorrupt => "DB_CORRUPT",
            StartupErrorKind::DatabaseUnsupportedSchema => "DB_SCHEMA_UNSUPPORTED",
            StartupErrorKind::DatabaseInterruptedMigration => "DB_MIGRATION_FAILED",
            StartupErrorKind::PermissionDenied => "PERMISSION_DENIED",
            StartupErrorKind::FilesystemInvalid => "FILESYSTEM_INVALID",
            StartupErrorKind::DiskSpaceFull => "DISK_FULL",
            StartupErrorKind::RequiredResourceMissing => "REQUIRED_RESOURCE_MISSING",
            StartupErrorKind::OptionalResourceFailed => "OPTIONAL_RESOURCE_FAILED",
            StartupErrorKind::ServiceInitFailed => "SERVICE_INIT_FAILED",
            StartupErrorKind::RendererFailed => "RENDERER_FAILED",
            StartupErrorKind::Unexpected => "UNEXPECTED_STARTUP_ERROR",
        }
    }

    /// Classifies raw stage errors conservatively without ever discarding user data.
    pub fn classify(stage: StartupStage, raw_message: &str) -> Self {
        let lower = raw_message.to_ascii_lowercase();
        if lower.contains("permission denied")
            || lower.contains("access is denied")
            || lower.contains("readonly")
            || lower.contains("read-only")
            || lower.contains("os error 13")
            || lower.contains("os error 5")
        {
            return StartupErrorKind::PermissionDenied;
        }
        if lower.contains("no space left")
            || lower.contains("disk is full")
            || lower.contains("database or disk is full")
            || lower.contains("enospc")
        {
            return StartupErrorKind::DiskSpaceFull;
        }
        if lower.contains("database is locked")
            || lower.contains("database is busy")
            || lower.contains("sqlite_busy")
            || lower.contains("sqlite_locked")
        {
            return StartupErrorKind::DatabaseLocked;
        }
        if lower.contains("not a database")
            || lower.contains("malformed")
            || lower.contains("corrupt")
            || lower.contains("file is encrypted")
        {
            return StartupErrorKind::DatabaseCorrupt;
        }
        if lower.contains("unsupported schema") || lower.contains("newer schema") {
            return StartupErrorKind::DatabaseUnsupportedSchema;
        }
        if stage == StartupStage::ApplyingMigrations
            || lower.contains("migration failed")
            || lower.contains("alter table")
        {
            return StartupErrorKind::DatabaseInterruptedMigration;
        }
        match stage {
            StartupStage::ResolvingPaths => StartupErrorKind::FilesystemInvalid,
            StartupStage::OpeningDatabase => {
                if lower.contains("directory") || lower.contains("path") {
                    StartupErrorKind::FilesystemInvalid
                } else {
                    StartupErrorKind::DatabaseCorrupt
                }
            }
            StartupStage::InitializingServices => StartupErrorKind::ServiceInitFailed,
            StartupStage::InitializingRenderer => StartupErrorKind::RendererFailed,
            StartupStage::LoadingResources => StartupErrorKind::RequiredResourceMissing,
            _ => StartupErrorKind::Unexpected,
        }
    }
}

/// Complete sanitized failure record delivered to the startup recovery screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartupFailure {
    pub kind: StartupErrorKind,
    pub stage: StartupStage,
    pub title: String,
    pub description: String,
    pub sanitized_details: String,
    pub data_dir: Option<PathBuf>,
    pub db_path: Option<PathBuf>,
    pub can_retry: bool,
    pub can_open_data_folder: bool,
    pub can_continue_safe_mode: bool,
}

impl StartupFailure {
    /// Constructs a classified failure with secret-redacted diagnostic details.
    pub fn new(
        kind: StartupErrorKind,
        stage: StartupStage,
        raw_error: &str,
        data_dir: Option<PathBuf>,
        db_path: Option<PathBuf>,
        locale: StartupLocale,
    ) -> Self {
        let copy = copy::strings(locale);
        let (title, description) = match kind {
            StartupErrorKind::DatabaseLocked => (copy.err_db_locked_title, copy.err_db_locked_desc),
            StartupErrorKind::DatabaseCorrupt => {
                (copy.err_db_corrupt_title, copy.err_db_corrupt_desc)
            }
            StartupErrorKind::DatabaseUnsupportedSchema => {
                (copy.err_db_schema_title, copy.err_db_schema_desc)
            }
            StartupErrorKind::DatabaseInterruptedMigration => {
                (copy.err_db_migration_title, copy.err_db_migration_desc)
            }
            StartupErrorKind::PermissionDenied => {
                (copy.err_permission_title, copy.err_permission_desc)
            }
            StartupErrorKind::FilesystemInvalid => {
                (copy.err_filesystem_title, copy.err_filesystem_desc)
            }
            StartupErrorKind::DiskSpaceFull => (copy.err_disk_full_title, copy.err_disk_full_desc),
            StartupErrorKind::RequiredResourceMissing => {
                (copy.err_resource_title, copy.err_resource_desc)
            }
            StartupErrorKind::ServiceInitFailed => (copy.err_service_title, copy.err_service_desc),
            StartupErrorKind::RendererFailed => (copy.err_renderer_title, copy.err_renderer_desc),
            StartupErrorKind::OptionalResourceFailed | StartupErrorKind::Unexpected => {
                (copy.err_generic_title, copy.err_generic_desc)
            }
        };

        let sanitized = redact_sensitive_text(raw_error);
        let can_open_data_folder = data_dir.as_ref().is_some_and(|p| p.exists());

        Self {
            kind,
            stage,
            title: title.to_string(),
            description: description.to_string(),
            sanitized_details: sanitized,
            data_dir,
            db_path,
            can_retry: !matches!(
                kind,
                StartupErrorKind::DatabaseUnsupportedSchema | StartupErrorKind::RendererFailed
            ),
            can_open_data_folder,
            can_continue_safe_mode: kind.allows_safe_mode_continue(),
        }
    }

    /// Formats a sanitized plain-text diagnostic report suitable for clipboard export.
    pub fn format_diagnostics(&self, app_version: &str, safe_mode: bool) -> String {
        let data_dir = self
            .data_dir
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "<unresolved>".to_string());
        let db_path = self
            .db_path
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "<unresolved>".to_string());

        format!(
            "Palworld Server Manager v{app_version}\n\
             Code: {}\n\
             Stage: {}\n\
             Safe Mode: {safe_mode}\n\
             OS: {}\n\
             Data Dir: {data_dir}\n\
             Database Path: {db_path}\n\
             Details: {}",
            self.kind.code(),
            self.stage.as_str(),
            std::env::consts::OS,
            self.sanitized_details
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_common_database_and_fs_failures() {
        assert_eq!(
            StartupErrorKind::classify(StartupStage::OpeningDatabase, "database is locked"),
            StartupErrorKind::DatabaseLocked
        );
        assert_eq!(
            StartupErrorKind::classify(StartupStage::OpeningDatabase, "file is not a database"),
            StartupErrorKind::DatabaseCorrupt
        );
        assert_eq!(
            StartupErrorKind::classify(
                StartupStage::ResolvingPaths,
                "Permission denied (os error 13)"
            ),
            StartupErrorKind::PermissionDenied
        );
        assert_eq!(
            StartupErrorKind::classify(
                StartupStage::ApplyingMigrations,
                "Base schema migration failed: syntax error"
            ),
            StartupErrorKind::DatabaseInterruptedMigration
        );
    }

    #[test]
    fn safe_mode_continue_is_blocked_for_corrupt_or_locked_db() {
        assert!(!StartupErrorKind::DatabaseCorrupt.allows_safe_mode_continue());
        assert!(!StartupErrorKind::DatabaseLocked.allows_safe_mode_continue());
        assert!(!StartupErrorKind::DatabaseUnsupportedSchema.allows_safe_mode_continue());
        assert!(StartupErrorKind::ServiceInitFailed.allows_safe_mode_continue());
    }

    #[test]
    fn diagnostics_redact_secrets() {
        let failure = StartupFailure::new(
            StartupErrorKind::ServiceInitFailed,
            StartupStage::InitializingServices,
            "Failed with token=SuperSecret123 Authorization: Bearer abcXYZ",
            None,
            None,
            StartupLocale::En,
        );
        let report = failure.format_diagnostics("2.0.0-alpha.1", false);
        assert!(!report.contains("SuperSecret123"));
        assert!(!report.contains("abcXYZ"));
        assert!(report.contains("<redacted>"));
        assert!(report.contains("SERVICE_INIT_FAILED"));
    }
}
