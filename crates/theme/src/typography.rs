//! Typography roles, font families, and line-height tokens.
//!
//! Inter supports Latin (`en`, `es`, `de`, `it`) and Cyrillic (`ru`).
//! Simplified Chinese (`zh`) and Tamil (`ta`) rely on OS fallback fonts
//! (`Microsoft YaHei` / `Nirmala UI` on Windows, `Noto` on Linux).

use iced::font::{Family, Stretch, Style, Weight};
use iced::Font;

pub const UI_FONT_FAMILY: &str = "Inter";
pub const MONO_FONT_FAMILY: &str = "JetBrains Mono";

// Backwards-compatible Phase 1 size constants.
pub const TITLE_XL: f32 = 26.0;
pub const TITLE_LG: f32 = 20.0;
pub const TITLE_MD: f32 = 16.0;
pub const BODY: f32 = 14.0;
pub const CAPTION: f32 = 12.0;
pub const MICRO: f32 = 11.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypographyRole {
    DisplayLarge,
    Display,
    PageTitle,
    SectionTitle,
    CardTitle,
    BodyLarge,
    Body,
    BodySmall,
    Label,
    Button,
    Caption,
    Monospace,
    Console,
    Metric,
    Badge,
}

#[derive(Debug, Clone, Copy)]
pub struct FontSpec {
    pub size: f32,
    pub weight: Weight,
    pub line_height: f32,
    pub monospace: bool,
}

impl TypographyRole {
    pub const ALL: &'static [TypographyRole] = &[
        TypographyRole::DisplayLarge,
        TypographyRole::Display,
        TypographyRole::PageTitle,
        TypographyRole::SectionTitle,
        TypographyRole::CardTitle,
        TypographyRole::BodyLarge,
        TypographyRole::Body,
        TypographyRole::BodySmall,
        TypographyRole::Label,
        TypographyRole::Button,
        TypographyRole::Caption,
        TypographyRole::Monospace,
        TypographyRole::Console,
        TypographyRole::Metric,
        TypographyRole::Badge,
    ];

    pub fn spec(self) -> FontSpec {
        match self {
            TypographyRole::DisplayLarge => FontSpec {
                size: 36.0,
                weight: Weight::Bold,
                line_height: 1.2,
                monospace: false,
            },
            TypographyRole::Display => FontSpec {
                size: 32.0,
                weight: Weight::Bold,
                line_height: 1.22,
                monospace: false,
            },
            // Uses Weight::Semibold (600) because iced_core::font::Weight has no 650 step.
            TypographyRole::PageTitle => FontSpec {
                size: 26.0,
                weight: Weight::Semibold,
                line_height: 1.28,
                monospace: false,
            },
            TypographyRole::SectionTitle => FontSpec {
                size: 20.0,
                weight: Weight::Semibold,
                line_height: 1.32,
                monospace: false,
            },
            TypographyRole::CardTitle => FontSpec {
                size: 16.0,
                weight: Weight::Semibold,
                line_height: 1.38,
                monospace: false,
            },
            TypographyRole::BodyLarge => FontSpec {
                size: 16.0,
                weight: Weight::Normal,
                line_height: 1.5,
                monospace: false,
            },
            TypographyRole::Body => FontSpec {
                size: 14.0,
                weight: Weight::Normal,
                line_height: 1.45,
                monospace: false,
            },
            TypographyRole::BodySmall => FontSpec {
                size: 13.0,
                weight: Weight::Normal,
                line_height: 1.42,
                monospace: false,
            },
            TypographyRole::Label => FontSpec {
                size: 13.0,
                weight: Weight::Medium,
                line_height: 1.38,
                monospace: false,
            },
            TypographyRole::Button => FontSpec {
                size: 14.0,
                weight: Weight::Medium,
                line_height: 1.2,
                monospace: false,
            },
            TypographyRole::Caption => FontSpec {
                size: 12.0,
                weight: Weight::Normal,
                line_height: 1.35,
                monospace: false,
            },
            TypographyRole::Monospace => FontSpec {
                size: 13.0,
                weight: Weight::Normal,
                line_height: 1.45,
                monospace: true,
            },
            TypographyRole::Console => FontSpec {
                size: 13.0,
                weight: Weight::Normal,
                line_height: 1.5,
                monospace: true,
            },
            TypographyRole::Metric => FontSpec {
                size: 28.0,
                weight: Weight::Semibold,
                line_height: 1.15,
                monospace: false,
            },
            TypographyRole::Badge => FontSpec {
                size: 11.0,
                weight: Weight::Medium,
                line_height: 1.2,
                monospace: false,
            },
        }
    }

    pub fn font(self) -> Font {
        let s = self.spec();
        Font {
            family: Family::Name(if s.monospace {
                MONO_FONT_FAMILY
            } else {
                UI_FONT_FAMILY
            }),
            weight: s.weight,
            stretch: Stretch::Normal,
            style: Style::Normal,
        }
    }
}

pub fn inter(weight: Weight) -> Font {
    Font {
        family: Family::Name(UI_FONT_FAMILY),
        weight,
        stretch: Stretch::Normal,
        style: Style::Normal,
    }
}

pub fn jetbrains_mono(weight: Weight) -> Font {
    Font {
        family: Family::Name(MONO_FONT_FAMILY),
        weight,
        stretch: Stretch::Normal,
        style: Style::Normal,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typography_roles_have_positive_sizes_and_supported_weights() {
        for role in TypographyRole::ALL {
            let s = role.spec();
            assert!(s.size >= 11.0);
            assert!(s.line_height >= 1.1);
            assert!(matches!(
                s.weight,
                Weight::Normal | Weight::Medium | Weight::Semibold | Weight::Bold
            ));
        }
        assert!(TypographyRole::Console.spec().monospace);
        assert_eq!(TypographyRole::PageTitle.spec().weight, Weight::Semibold);
    }
}
