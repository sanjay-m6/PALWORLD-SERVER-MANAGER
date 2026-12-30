//! Reusable Iced components, local font/icon assets, animation engine, accessibility,
//! and responsive layout helpers.
//!
//! Strictly independent of `psm-database`, `psm-services`, and `psm-platform`.

pub mod accessibility;
pub mod animation;
pub mod assets;
pub mod badge;
pub mod button;
pub mod components;
pub mod feedback;
pub mod responsive;
pub mod surface;

pub use assets::{bundled_fonts, cached_blurred_backdrop, icon, icon_sized, Icon, IconSize};
pub use badge::{status_badge, BadgeTone};
pub use button::{nav_button, primary_button, secondary_button};
pub use feedback::{empty_state, error_banner, kv_row, section_title};
pub use surface::{panel_container, sidebar_container, subtle_card};
