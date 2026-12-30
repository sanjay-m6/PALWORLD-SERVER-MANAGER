//! Centralized design tokens and theme mapping for Palworld Server Manager.
//!
//! Full animated Liquid Glass component polish belongs to Phase 2.

pub mod appearance;
pub mod tokens;

pub use appearance::{AppearanceMode, Palette};
pub use tokens::{animation_ms, color, opacity, radius, spacing, typography};
