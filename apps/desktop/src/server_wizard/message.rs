//! Typed messages for the Phase 6 Server Creation & Existing Server Import Wizard.

use std::path::PathBuf;

use psm_core::models::{Server, ServerPorts};
use psm_services::directory_validation::DirectoryAssessment;
use psm_services::server_import::ImportedConfiguration;
use psm_services::server_registration::{PortAssessment, RemoteTestStatus};

use crate::navigation::Route;
use crate::server_wizard::state::{GameplayPreset, WizardMode, WizardStep};

#[derive(Debug, Clone)]
pub enum WizardMessage {
    // Mode & step navigation
    SelectMode(WizardMode),
    ConfirmMethodSwitch,
    CancelMethodSwitch,
    Back,
    Continue,
    JumpToStep(WizardStep),
    RequestCancel(Route),
    ConfirmDiscard,
    CancelDiscard,

    // Identity
    DisplayNameChanged(String),
    DescriptionChanged(String),
    SelectArtwork(Option<u8>),

    // Directory / Existing installation selection
    InstallPathChanged(String),
    ClearInstallPath,
    BrowseFolder,
    FolderPicked(Option<PathBuf>),
    ValidateDirectory,
    DirectoryValidated {
        attempt_id: u64,
        result: DirectoryAssessment,
    },
    DetectInstallation,
    InstallationDetected {
        attempt_id: u64,
        result: ImportedConfiguration,
    },
    OpenExistingServer(i64),

    // Branch
    BranchChanged(String),

    // Network & Ports
    HostChanged(String),
    GamePortChanged(String),
    QueryPortChanged(String),
    RconEnabledToggled(bool),
    RconPortChanged(String),
    RestApiEnabledToggled(bool),
    RestApiPortChanged(String),
    ValidatePorts,
    PortsValidated {
        attempt_id: u64,
        result: PortAssessment,
    },
    AutoAllocatePorts,
    PortsAllocated(Option<ServerPorts>),
    ApplyPortSuggestion {
        role: &'static str,
        port: u16,
    },

    // Gameplay preset
    SelectPreset(GameplayPreset),
    ConfirmPresetOverwrite,
    CancelPresetOverwrite,
    CustomExpRateChanged(String),
    CustomCaptureRateChanged(String),
    CustomGatherRateChanged(String),
    CustomDifficultyChanged(String),
    MaxPlayersChanged(String),

    // Security & Startup
    AdminPasswordChanged(String),
    ToggleAdminPasswordReveal,
    ServerPasswordChanged(String),
    ToggleServerPasswordReveal,
    PublicToggled(bool),
    AutoStartToggled(bool),
    AutoRestartToggled(bool),
    RunAsAdminToggled(bool),
    OptimizeRamToggled(bool),

    // Remote testing
    TestRemoteConnection,
    CancelRemoteTest,
    RemoteConnectionTested {
        attempt_id: u64,
        status: RemoteTestStatus,
    },

    // Transactional registration & post-commit sync
    SubmitRegistration,
    RegistrationFinished(Result<Server, String>),
    InventorySynced {
        #[allow(dead_code)]
        server_id: i64,
        result: Result<Vec<Server>, String>,
    },
    RetryInventorySync,

    // Completion actions
    FinishToDashboard,
    FinishToServer(i64),
}
