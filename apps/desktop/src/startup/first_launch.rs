//! Reliable launch context classification distinguishing first launch from existing installs.

/// Classification of the current application launch context.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaunchContext {
    /// Brand-new installation with no prior database file or user records.
    FirstLaunch,
    /// Existing installation containing one or more registered servers.
    ExistingInstallation,
    /// Existing installation (prior database or completed marker) with zero servers.
    ExistingInstallationWithoutServers,
    /// Launched explicitly with `--safe-mode` (or safe-mode continuation).
    SafeMode,
    /// Startup encountered a failure requiring user recovery.
    Recovery,
    /// Isolated development preview (`--features startup-preview` or `--features ui-gallery`).
    #[allow(dead_code)]
    DevelopmentPreview,
}

impl LaunchContext {
    pub const fn as_str(self) -> &'static str {
        match self {
            LaunchContext::FirstLaunch => "first_launch",
            LaunchContext::ExistingInstallation => "existing_installation",
            LaunchContext::ExistingInstallationWithoutServers => "existing_installation_no_servers",
            LaunchContext::SafeMode => "safe_mode",
            LaunchContext::Recovery => "recovery",
            LaunchContext::DevelopmentPreview => "development_preview",
        }
    }

    #[allow(dead_code)]
    pub const fn label(self) -> &'static str {
        match self {
            LaunchContext::FirstLaunch => "First Launch",
            LaunchContext::ExistingInstallation => "Existing Installation",
            LaunchContext::ExistingInstallationWithoutServers => "Existing (0 Servers)",
            LaunchContext::SafeMode => "Safe Mode",
            LaunchContext::Recovery => "Recovery",
            LaunchContext::DevelopmentPreview => "Preview",
        }
    }
}

/// Inputs required to classify a launch honestly without conflating errors with first launch.
#[derive(Debug, Clone, Copy)]
pub struct LaunchClassificationInput {
    pub safe_mode: bool,
    pub db_open_failed: bool,
    pub db_existed_before_open: bool,
    pub has_existing_user_data: bool,
    pub server_count: usize,
    pub first_launch_marker: bool,
}

/// Determines the exact `LaunchContext` from real startup metadata.
///
/// Rules:
/// - A failed database open is ALWAYS `Recovery`, never `FirstLaunch`.
/// - Safe mode is surfaced explicitly as `SafeMode`.
/// - An empty server list alone NEVER implies `FirstLaunch`.
pub fn classify_launch(input: LaunchClassificationInput) -> LaunchContext {
    if input.db_open_failed {
        return LaunchContext::Recovery;
    }
    if input.safe_mode {
        return LaunchContext::SafeMode;
    }
    if input.server_count > 0 {
        return LaunchContext::ExistingInstallation;
    }
    if input.db_existed_before_open || input.has_existing_user_data || input.first_launch_marker {
        return LaunchContext::ExistingInstallationWithoutServers;
    }
    LaunchContext::FirstLaunch
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_fresh_install_as_first_launch() {
        assert_eq!(
            classify_launch(LaunchClassificationInput {
                safe_mode: false,
                db_open_failed: false,
                db_existed_before_open: false,
                has_existing_user_data: false,
                server_count: 0,
                first_launch_marker: false,
            }),
            LaunchContext::FirstLaunch
        );
    }

    #[test]
    fn existing_db_with_zero_servers_is_not_first_launch() {
        assert_eq!(
            classify_launch(LaunchClassificationInput {
                safe_mode: false,
                db_open_failed: false,
                db_existed_before_open: true,
                has_existing_user_data: false,
                server_count: 0,
                first_launch_marker: false,
            }),
            LaunchContext::ExistingInstallationWithoutServers
        );
        assert_eq!(
            classify_launch(LaunchClassificationInput {
                safe_mode: false,
                db_open_failed: false,
                db_existed_before_open: false,
                has_existing_user_data: false,
                server_count: 0,
                first_launch_marker: true,
            }),
            LaunchContext::ExistingInstallationWithoutServers
        );
    }

    #[test]
    fn db_failure_never_classifies_as_first_launch() {
        assert_eq!(
            classify_launch(LaunchClassificationInput {
                safe_mode: false,
                db_open_failed: true,
                db_existed_before_open: false,
                has_existing_user_data: false,
                server_count: 0,
                first_launch_marker: false,
            }),
            LaunchContext::Recovery
        );
    }

    #[test]
    fn safe_mode_and_existing_servers_classify_accurately() {
        assert_eq!(
            classify_launch(LaunchClassificationInput {
                safe_mode: true,
                db_open_failed: false,
                db_existed_before_open: true,
                has_existing_user_data: true,
                server_count: 2,
                first_launch_marker: true,
            }),
            LaunchContext::SafeMode
        );
        assert_eq!(
            classify_launch(LaunchClassificationInput {
                safe_mode: false,
                db_open_failed: false,
                db_existed_before_open: true,
                has_existing_user_data: true,
                server_count: 2,
                first_launch_marker: true,
            }),
            LaunchContext::ExistingInstallation
        );
    }
}
