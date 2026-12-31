//! Phase 6 Server Creation & Existing Server Import Wizard module.

pub mod message;
#[cfg(feature = "wizard-preview")]
pub mod preview;
pub mod state;
pub mod update;
pub mod validation;

pub use message::WizardMessage;
pub use state::{WizardMode, WizardState, WizardStep};

/// Centralized layout & timing tokens for the Phase 6 wizard.
pub mod config {
    pub const MAX_CONTENT_WIDTH: f32 = 1140.0;
    pub const STEPPER_WIDTH: f32 = 220.0;
    pub const FOOTER_HEIGHT: f32 = 68.0;
    pub const STEP_INDICATOR_SIZE: f32 = 32.0;
    pub const FIELD_GAP: f32 = 16.0;
    pub const SECTION_GAP: f32 = 24.0;
    pub const METHOD_CARD_RADIUS: f32 = 14.0;
    pub const MAX_SERVER_NAME_LEN: usize = 80;
    pub const MAX_DESCRIPTION_LEN: usize = 256;
}
