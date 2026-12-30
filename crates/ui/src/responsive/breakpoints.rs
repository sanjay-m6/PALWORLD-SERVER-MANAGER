//! Logical-pixel responsive breakpoints matching the design spec.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Breakpoint {
    /// Below 1100 px (down to minimum 1024 × 640).
    Compact,
    /// 1100 px – 1399 px.
    Standard,
    /// 1400 px – 1799 px (default 1400 × 900).
    Wide,
    /// 1800 px and above (1080p+, 1440p).
    ExtraWide,
}

impl Breakpoint {
    pub fn from_width(logical_width: f32) -> Self {
        if logical_width < 1100.0 {
            Breakpoint::Compact
        } else if logical_width < 1400.0 {
            Breakpoint::Standard
        } else if logical_width < 1800.0 {
            Breakpoint::Wide
        } else {
            Breakpoint::ExtraWide
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Breakpoint::Compact => "Compact (<1100px)",
            Breakpoint::Standard => "Standard (1100–1399px)",
            Breakpoint::Wide => "Wide (1400–1799px)",
            Breakpoint::ExtraWide => "ExtraWide (1800px+)",
        }
    }

    pub fn grid_columns(self) -> usize {
        match self {
            Breakpoint::Compact => 1,
            Breakpoint::Standard => 2,
            Breakpoint::Wide => 3,
            Breakpoint::ExtraWide => 4,
        }
    }

    pub fn page_padding(self) -> f32 {
        match self {
            Breakpoint::Compact => psm_theme::spacing::COMPACT_PAGE_PADDING,
            _ => psm_theme::spacing::PAGE_PADDING,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_expected_breakpoints() {
        assert_eq!(Breakpoint::from_width(1024.0), Breakpoint::Compact);
        assert_eq!(Breakpoint::from_width(1280.0), Breakpoint::Standard);
        assert_eq!(Breakpoint::from_width(1366.0), Breakpoint::Standard);
        assert_eq!(Breakpoint::from_width(1400.0), Breakpoint::Wide);
        assert_eq!(Breakpoint::from_width(1600.0), Breakpoint::Wide);
        assert_eq!(Breakpoint::from_width(1920.0), Breakpoint::ExtraWide);
        assert_eq!(Breakpoint::from_width(2560.0), Breakpoint::ExtraWide);
    }
}
