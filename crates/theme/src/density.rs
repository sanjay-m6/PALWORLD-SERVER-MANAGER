//! UI density variants for compact admin tables vs comfortable desktop views.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Density {
    Compact,
    #[default]
    Comfortable,
}

impl Density {
    pub fn label(self) -> &'static str {
        match self {
            Density::Compact => "Compact",
            Density::Comfortable => "Comfortable",
        }
    }

    pub fn row_height(self) -> f32 {
        match self {
            Density::Compact => 32.0,
            Density::Comfortable => 42.0,
        }
    }

    pub fn card_padding(self) -> f32 {
        match self {
            Density::Compact => 12.0,
            Density::Comfortable => 16.0,
        }
    }

    pub fn section_gap(self) -> f32 {
        match self {
            Density::Compact => 16.0,
            Density::Comfortable => 24.0,
        }
    }

    pub fn control_gap(self) -> f32 {
        match self {
            Density::Compact => 6.0,
            Density::Comfortable => 10.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_is_tighter_than_comfortable() {
        assert!(Density::Compact.row_height() < Density::Comfortable.row_height());
        assert!(Density::Compact.card_padding() < Density::Comfortable.card_padding());
        assert!(Density::Compact.section_gap() < Density::Comfortable.section_gap());
    }
}
