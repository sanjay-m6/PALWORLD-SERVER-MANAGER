//! Validated window geometry, presentation state, decoration policy, and close policy.

pub const DEFAULT_MAIN_WIDTH: f32 = 1400.0;
pub const DEFAULT_MAIN_HEIGHT: f32 = 900.0;
pub const MIN_MAIN_WIDTH: f32 = 1024.0;
pub const MIN_MAIN_HEIGHT: f32 = 640.0;

/// Minimum visible overlap (logical px) required when restoring a saved window position.
const MIN_VISIBLE_MARGIN: f32 = 96.0;
/// Maximum plausible saved window dimension before treating stored settings as corrupt.
const MAX_PLAUSIBLE_DIMENSION: f32 = 16_384.0;

/// High-level presentation state of the main application window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WindowPresentationState {
    #[default]
    Normal,
    Maximized,
    Minimized,
    HiddenToTray,
}

/// Deliberate window decoration strategy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecorationPolicy {
    CustomFrameless,
    NativeDecorations,
}

impl DecorationPolicy {
    pub const fn uses_native_decorations(self) -> bool {
        matches!(self, DecorationPolicy::NativeDecorations)
    }

    pub const fn label(self) -> &'static str {
        match self {
            DecorationPolicy::CustomFrameless => "Custom frameless",
            DecorationPolicy::NativeDecorations => "Native decorations (fallback)",
        }
    }
}

/// User-configurable policy when clicking the window close button or pressing Alt+F4.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ClosePolicy {
    #[default]
    ExitManager,
    HideToTray,
}

impl ClosePolicy {
    pub fn from_bool(close_to_tray: bool) -> Self {
        if close_to_tray {
            ClosePolicy::HideToTray
        } else {
            ClosePolicy::ExitManager
        }
    }

    pub const fn as_bool(self) -> bool {
        matches!(self, ClosePolicy::HideToTray)
    }

    pub const fn label(self) -> &'static str {
        match self {
            ClosePolicy::ExitManager => "Exit manager",
            ClosePolicy::HideToTray => "Hide to system tray",
        }
    }
}

/// Rectangle describing an accessible monitor work area or virtual desktop bounds (logical px).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScreenBounds {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl ScreenBounds {
    pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub fn is_valid(&self) -> bool {
        self.x.is_finite()
            && self.y.is_finite()
            && self.width.is_finite()
            && self.height.is_finite()
            && self.width >= 320.0
            && self.height >= 240.0
    }

    pub fn right(&self) -> f32 {
        self.x + self.width
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.height
    }
}

/// Persisted normal window geometry (never stores splash, minimized, or hidden dimensions).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SavedWindowGeometry {
    pub width: f32,
    pub height: f32,
    pub x: Option<f32>,
    pub y: Option<f32>,
    pub maximized: bool,
}

impl Default for SavedWindowGeometry {
    fn default() -> Self {
        Self {
            width: DEFAULT_MAIN_WIDTH,
            height: DEFAULT_MAIN_HEIGHT,
            x: None,
            y: None,
            maximized: false,
        }
    }
}

impl SavedWindowGeometry {
    /// Parses persisted string settings conservatively, rejecting non-finite, splash,
    /// negative, or absurdly large values.
    pub fn parse(
        width_raw: Option<&str>,
        height_raw: Option<&str>,
        x_raw: Option<&str>,
        y_raw: Option<&str>,
        maximized_raw: Option<&str>,
    ) -> Self {
        let width = parse_dimension(width_raw, MIN_MAIN_WIDTH, DEFAULT_MAIN_WIDTH);
        let height = parse_dimension(height_raw, MIN_MAIN_HEIGHT, DEFAULT_MAIN_HEIGHT);
        let x = parse_coord(x_raw);
        let y = parse_coord(y_raw);
        let (x, y) = match (x, y) {
            (Some(px), Some(py)) => (Some(px), Some(py)),
            _ => (None, None),
        };
        let maximized = maximized_raw
            .map(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "true" | "1"))
            .unwrap_or(false);
        Self {
            width,
            height,
            x,
            y,
            maximized,
        }
    }

    /// Updates normal geometry only when the window is in a normal visible state and
    /// exceeds minimum main-window dimensions (protecting against splash/minimized corruption).
    pub fn record_normal_size(&mut self, width: f32, height: f32, state: WindowPresentationState) {
        if state != WindowPresentationState::Normal {
            return;
        }
        if is_valid_main_dimension(width, MIN_MAIN_WIDTH)
            && is_valid_main_dimension(height, MIN_MAIN_HEIGHT)
        {
            self.width = width.round();
            self.height = height.round();
        }
    }

    /// Updates normal window position only when visible and not minimized/maximized/hidden.
    pub fn record_normal_position(&mut self, x: f32, y: f32, state: WindowPresentationState) {
        if state != WindowPresentationState::Normal {
            return;
        }
        if x.is_finite() && y.is_finite() && x.abs() < 32_768.0 && y.abs() < 32_768.0 {
            self.x = Some(x.round());
            self.y = Some(y.round());
        }
    }
}

/// Validated restoration target guaranteed to fit inside an accessible monitor work area.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RestoredGeometry {
    pub width: f32,
    pub height: f32,
    pub x: f32,
    pub y: f32,
    pub maximized: bool,
    pub recovered_offscreen: bool,
}

/// Clamps saved geometry to the available primary work area and virtual desktop bounds.
///
/// If saved coordinates fall off-screen (e.g. after disconnecting a secondary monitor
/// or changing display scaling), falls back cleanly to a centered position on `primary_work_area`.
pub fn validate_and_clamp_geometry(
    saved: SavedWindowGeometry,
    primary_work_area: Option<ScreenBounds>,
    virtual_bounds: Option<ScreenBounds>,
) -> RestoredGeometry {
    let primary = primary_work_area.filter(ScreenBounds::is_valid);
    let virtual_desktop = virtual_bounds.filter(ScreenBounds::is_valid).or(primary);

    let mut width = if is_valid_main_dimension(saved.width, MIN_MAIN_WIDTH) {
        saved.width.round()
    } else {
        DEFAULT_MAIN_WIDTH
    };
    let mut height = if is_valid_main_dimension(saved.height, MIN_MAIN_HEIGHT) {
        saved.height.round()
    } else {
        DEFAULT_MAIN_HEIGHT
    };

    if let Some(work) = primary {
        let max_w = work.width.max(MIN_MAIN_WIDTH.min(work.width));
        let max_h = work.height.max(MIN_MAIN_HEIGHT.min(work.height));
        width = width.min(max_w).round();
        height = height.min(max_h).round();
    }

    let centered_for_primary = |w: f32, h: f32| -> (f32, f32) {
        if let Some(work) = primary {
            let cx = work.x + ((work.width - w) * 0.5).max(0.0);
            let cy = work.y + ((work.height - h) * 0.5).max(0.0);
            (cx.round(), cy.round())
        } else {
            (0.0, 0.0)
        }
    };

    let (x, y, recovered_offscreen) = match (saved.x, saved.y, virtual_desktop) {
        (Some(sx), Some(sy), Some(vdesk)) => {
            let margin_x = MIN_VISIBLE_MARGIN.min(width * 0.5);
            let margin_y = 44.0_f32.min(height * 0.5);
            let visible_horizontally =
                sx + width >= vdesk.x + margin_x && sx <= vdesk.right() - margin_x;
            let visible_vertically = sy >= vdesk.y - 8.0 && sy + margin_y <= vdesk.bottom();
            if visible_horizontally && visible_vertically {
                // Keep the top edge accessible so the custom title bar is always draggable.
                let clamped_y = sy
                    .max(vdesk.y)
                    .min((vdesk.bottom() - margin_y).max(vdesk.y));
                let clamped_x = sx
                    .max(vdesk.x - width + margin_x)
                    .min(vdesk.right() - margin_x);
                (clamped_x.round(), clamped_y.round(), false)
            } else {
                let (cx, cy) = centered_for_primary(width, height);
                (cx, cy, true)
            }
        }
        (Some(sx), Some(sy), None) => (sx.round(), sy.round(), false),
        _ => {
            let (cx, cy) = centered_for_primary(width, height);
            (cx, cy, false)
        }
    };

    RestoredGeometry {
        width,
        height,
        x,
        y,
        maximized: saved.maximized,
        recovered_offscreen,
    }
}

fn is_valid_main_dimension(value: f32, min: f32) -> bool {
    value.is_finite() && value >= min && value <= MAX_PLAUSIBLE_DIMENSION
}

fn parse_dimension(raw: Option<&str>, min: f32, default: f32) -> f32 {
    raw.and_then(|s| s.trim().parse::<f32>().ok())
        .filter(|&v| is_valid_main_dimension(v, min))
        .map(f32::round)
        .unwrap_or(default)
}

fn parse_coord(raw: Option<&str>) -> Option<f32> {
    raw.and_then(|s| s.trim().parse::<f32>().ok())
        .filter(|v| v.is_finite() && v.abs() < 32_768.0)
        .map(f32::round)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_corrupted_and_splash_dimensions_safely() {
        let g = SavedWindowGeometry::parse(
            Some("600"),
            Some("340"),
            Some("NaN"),
            Some("10"),
            Some("yes"),
        );
        assert_eq!(g.width, DEFAULT_MAIN_WIDTH);
        assert_eq!(g.height, DEFAULT_MAIN_HEIGHT);
        assert_eq!(g.x, None);
        assert_eq!(g.y, None);
        assert!(!g.maximized);

        let valid = SavedWindowGeometry::parse(
            Some("1600"),
            Some("960"),
            Some("120"),
            Some("80"),
            Some("true"),
        );
        assert_eq!(valid.width, 1600.0);
        assert_eq!(valid.height, 960.0);
        assert_eq!(valid.x, Some(120.0));
        assert_eq!(valid.y, Some(80.0));
        assert!(valid.maximized);
    }

    #[test]
    fn ignores_minimized_and_maximized_geometry_updates() {
        let mut g = SavedWindowGeometry::default();
        g.record_normal_size(200.0, 100.0, WindowPresentationState::Minimized);
        g.record_normal_size(1920.0, 1080.0, WindowPresentationState::Maximized);
        g.record_normal_position(-32000.0, -32000.0, WindowPresentationState::Minimized);
        assert_eq!(g.width, DEFAULT_MAIN_WIDTH);
        assert_eq!(g.height, DEFAULT_MAIN_HEIGHT);
        assert_eq!(g.x, None);
    }

    #[test]
    fn recovers_offscreen_geometry_after_monitor_removal() {
        let saved = SavedWindowGeometry {
            width: 1400.0,
            height: 900.0,
            x: Some(3200.0), // disconnected second monitor
            y: Some(120.0),
            maximized: false,
        };
        let primary = Some(ScreenBounds::new(0.0, 0.0, 1920.0, 1032.0));
        let restored = validate_and_clamp_geometry(saved, primary, primary);
        assert!(restored.recovered_offscreen);
        assert_eq!(restored.x, 260.0);
        assert_eq!(restored.y, 66.0);
    }

    #[test]
    fn preserves_valid_secondary_monitor_position_within_virtual_desktop() {
        let saved = SavedWindowGeometry {
            width: 1280.0,
            height: 760.0,
            x: Some(2000.0),
            y: Some(100.0),
            maximized: false,
        };
        let primary = Some(ScreenBounds::new(0.0, 0.0, 1920.0, 1032.0));
        let virtual_desk = Some(ScreenBounds::new(0.0, 0.0, 3840.0, 1080.0));
        let restored = validate_and_clamp_geometry(saved, primary, virtual_desk);
        assert!(!restored.recovered_offscreen);
        assert_eq!(restored.x, 2000.0);
        assert_eq!(restored.y, 100.0);
    }

    #[test]
    fn clamps_oversized_window_to_small_monitor_work_area() {
        let saved = SavedWindowGeometry {
            width: 2400.0,
            height: 1400.0,
            x: Some(0.0),
            y: Some(0.0),
            maximized: false,
        };
        let work = Some(ScreenBounds::new(0.0, 0.0, 1280.0, 680.0));
        let restored = validate_and_clamp_geometry(saved, work, work);
        assert_eq!(restored.width, 1280.0);
        assert_eq!(restored.height, 680.0);
    }
}
