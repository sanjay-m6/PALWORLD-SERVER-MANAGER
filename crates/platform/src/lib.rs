//! Operating-system integration behind framework-independent Rust interfaces.

pub mod dialogs;
pub mod notifications;
pub mod opener;
pub mod paths;
pub mod single_instance;
pub mod startup;
pub mod tray;
pub mod ui_alerts;
pub mod updater;

pub use paths::{AppPaths, APP_IDENTIFIER, DATABASE_FILENAME};
pub use single_instance::InstanceGuard;
