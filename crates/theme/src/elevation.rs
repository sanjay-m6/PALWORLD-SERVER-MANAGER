//! Elevation levels providing restrained shadows and border cues.

use iced::{Color, Shadow, Vector};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Elevation {
    #[default]
    Flat,
    Low,
    Medium,
    Floating,
    Modal,
}

impl Elevation {
    pub fn shadow(self, base_shadow: Color) -> Shadow {
        let with_a = |a: f32| Color {
            a: (base_shadow.a * a).clamp(0.0, 1.0),
            ..base_shadow
        };
        match self {
            Elevation::Flat => Shadow::default(),
            Elevation::Low => Shadow {
                color: with_a(0.35),
                offset: Vector::new(0.0, 2.0),
                blur_radius: 6.0,
            },
            Elevation::Medium => Shadow {
                color: with_a(0.55),
                offset: Vector::new(0.0, 6.0),
                blur_radius: 16.0,
            },
            Elevation::Floating => Shadow {
                color: with_a(0.75),
                offset: Vector::new(0.0, 10.0),
                blur_radius: 26.0,
            },
            Elevation::Modal => Shadow {
                color: with_a(0.95),
                offset: Vector::new(0.0, 18.0),
                blur_radius: 42.0,
            },
        }
    }
}
