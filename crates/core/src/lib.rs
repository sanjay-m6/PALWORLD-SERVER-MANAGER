//! Framework-independent domain models, errors, typed events, validation, and secret redaction.

pub mod error;
pub mod events;
pub mod models;
pub mod redact;
pub mod settings;
pub mod validation;

pub use error::{AppError, AppResult};
pub use events::{AppEvent, EventBus, NotificationLevel, DEFAULT_EVENT_BUS_CAPACITY};
