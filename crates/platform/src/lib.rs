//! Operating-system integration behind framework-independent Rust interfaces.

pub mod desktop_integration;
pub mod dialogs;
pub mod notifications;
pub mod opener;
pub mod paths;
pub mod single_instance;
pub mod startup;
pub mod tray;
pub mod ui_alerts;
pub mod updater;
pub mod window_state;

pub use desktop_integration::PlatformCapabilities;
pub use paths::{AppPaths, APP_IDENTIFIER, DATABASE_FILENAME};
pub use single_instance::InstanceGuard;
pub use window_state::{
    ClosePolicy, DecorationPolicy, SavedWindowGeometry, WindowPresentationState,
};
