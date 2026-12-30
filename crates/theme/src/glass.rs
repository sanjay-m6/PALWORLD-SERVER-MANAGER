//! Layered glass material specifications and honest capability hierarchy.
//!
//! Iced 0.14.0 does not expose OS Mica/Acrylic backdrop blur on Windows, so this
//! crate reports the exact active capability honestly:
//! - Level 2: cached pre-blurred background image + translucent tinted surfaces
//! - Level 3: translucent tinted surfaces + subtle highlights/shadows
//! - Level 4: solid opaque surfaces (safe mode, reduced transparency, opaque/HC modes)

use iced::{Border, Color, Shadow};

use crate::appearance::{with_alpha, ThemeConfig};
use crate::elevation::Elevation;
use crate::{borders, opacity, radius};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaterialCapability {
    Level2CachedBackdrop,
    Level3TranslucentTint,
    Level4OpaqueFallback,
}

impl MaterialCapability {
    pub fn label(self) -> &'static str {
        match self {
            MaterialCapability::Level2CachedBackdrop => "Level 2 · Cached Pre-Blurred Backdrop",
            MaterialCapability::Level3TranslucentTint => "Level 3 · Translucent Tinted Surfaces",
            MaterialCapability::Level4OpaqueFallback => "Level 4 · Solid Opaque Fallback",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            MaterialCapability::Level2CachedBackdrop => {
                "Downsampled pre-blurred background cached once off the UI thread; zero per-frame GPU blur cost."
            }
            MaterialCapability::Level3TranslucentTint => {
                "Layered alpha-tinted surfaces with subtle borders and highlights (no live OS backdrop blur)."
            }
            MaterialCapability::Level4OpaqueFallback => {
                "Zero-transparency solid surfaces active for safe mode, opaque/high-contrast themes, or reduced transparency."
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaterialVariant {
    WindowBackground,
    SidebarGlass,
    ToolbarGlass,
    ContentSurface,
    ElevatedCard,
    FloatingPanel,
    ModalGlass,
    DropdownGlass,
    TooltipSurface,
    OpaqueSurface,
}

#[derive(Debug, Clone, Copy)]
pub struct GlassSpec {
    pub fill: Color,
    pub highlight: Color,
    pub border: Border,
    pub shadow: Shadow,
    pub capability: MaterialCapability,
}

pub fn resolve_glass(variant: MaterialVariant, cfg: &ThemeConfig) -> GlassSpec {
    let c = cfg.colors();
    let cap = cfg.material_capability();
    let is_opaque = matches!(cap, MaterialCapability::Level4OpaqueFallback);
    let is_dark = c.is_dark();

    let (base, alpha, r, elev) = match variant {
        MaterialVariant::WindowBackground => (c.background, 1.0, 0.0, Elevation::Flat),
        MaterialVariant::SidebarGlass => (
            c.background_secondary,
            opacity::SIDEBAR_GLASS,
            0.0,
            Elevation::Flat,
        ),
        MaterialVariant::ToolbarGlass => (c.surface, opacity::TOOLBAR_GLASS, 0.0, Elevation::Low),
        MaterialVariant::ContentSurface => (
            c.surface,
            opacity::CONTENT_SURFACE,
            radius::LARGE,
            Elevation::Low,
        ),
        MaterialVariant::ElevatedCard => (
            c.surface_elevated,
            opacity::ELEVATED_CARD,
            radius::LARGE,
            Elevation::Medium,
        ),
        MaterialVariant::FloatingPanel => (
            c.surface_elevated,
            opacity::FLOATING_SURFACE,
            radius::EXTRA_LARGE,
            Elevation::Floating,
        ),
        MaterialVariant::ModalGlass => (
            c.surface_elevated,
            opacity::MODAL_GLASS,
            radius::DIALOG,
            Elevation::Modal,
        ),
        MaterialVariant::DropdownGlass => (
            c.surface_elevated,
            opacity::DROPDOWN_GLASS,
            radius::MEDIUM,
            Elevation::Floating,
        ),
        MaterialVariant::TooltipSurface => {
            (c.surface_elevated, 0.97, radius::SMALL, Elevation::Floating)
        }
        MaterialVariant::OpaqueSurface => (c.surface, 1.0, radius::LARGE, Elevation::Low),
    };

    let fill_alpha = if is_opaque || variant == MaterialVariant::OpaqueSurface {
        1.0
    } else {
        alpha
    };

    let highlight = if is_opaque {
        Color::TRANSPARENT
    } else if is_dark {
        with_alpha(Color::WHITE, opacity::HIGHLIGHT_EDGE)
    } else {
        with_alpha(Color::WHITE, 0.65)
    };

    let border_color = if is_opaque {
        c.border_default
    } else {
        with_alpha(c.border_default, if is_dark { 0.44 } else { 0.75 })
    };

    GlassSpec {
        fill: with_alpha(base, fill_alpha),
        highlight,
        border: Border {
            color: border_color,
            width: borders::HAIRLINE,
            radius: r.into(),
        },
        shadow: if is_opaque {
            Shadow::default()
        } else {
            elev.shadow(c.shadow)
        },
        capability: if variant == MaterialVariant::OpaqueSurface {
            MaterialCapability::Level4OpaqueFallback
        } else {
            cap
        },
    }
}
