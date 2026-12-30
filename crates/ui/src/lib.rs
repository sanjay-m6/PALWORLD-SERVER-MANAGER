//! Minimal reusable Iced components required by the Phase 1 foundation shell.
//!
//! Zero SQL, zero process launches, and zero business logic belong in this crate.

pub mod badge;
pub mod button;
pub mod feedback;
pub mod surface;

pub use badge::{status_badge, BadgeTone};
pub use button::{nav_button, primary_button, secondary_button};
pub use feedback::{empty_state, error_banner, kv_row, section_title};
pub use surface::{panel_container, sidebar_container, subtle_card};
