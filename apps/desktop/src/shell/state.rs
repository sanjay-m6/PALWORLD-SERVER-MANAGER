//! Centralized typed state for the Phase 4 production application shell.

use std::time::{Duration, Instant};

use iced::widget::Id;
use iced::{Size, Subscription};
use psm_core::models::Server;
use psm_platform::tray::TrayStatus;
use psm_platform::{
    ClosePolicy, PlatformCapabilities, SavedWindowGeometry, WindowPresentationState,
};
use psm_theme::{MotionDurations, MotionPreference, ThemeConfig};
use psm_ui::animation::{AnimationRegistry, Easing};
use psm_ui::components::overlays::ToastQueue;
use psm_ui::responsive::Breakpoint;

use crate::navigation::Route;
use crate::shell::metrics;
use crate::shell::notifications::NotificationCenter;
use crate::shell::persistence::{PersistenceDebouncer, ShellPreferences};
use crate::shell::routing::NavigationHistory;
use crate::shell::search::{search_commands, SearchResult};
use crate::shell::window_commands::WindowDecorationTracker;

const ANIM_SIDEBAR_WIDTH: &str = "shell.sidebar.width";
const ANIM_SIDEBAR_LABELS: &str = "shell.sidebar.labels";
const ANIM_ROUTE_OPACITY: &str = "shell.route.opacity";
const ANIM_PALETTE: &str = "shell.overlay.palette";
const ANIM_DRAWER: &str = "shell.overlay.drawer";

/// Application background rendering policy (wired to future Phase 17 settings).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BackgroundPolicy {
    Artwork,
    #[default]
    SubtleArtwork,
    Solid,
    SafeFallback,
}

impl BackgroundPolicy {
    pub const ALL: &'static [BackgroundPolicy] = &[
        BackgroundPolicy::Artwork,
        BackgroundPolicy::SubtleArtwork,
        BackgroundPolicy::Solid,
        BackgroundPolicy::SafeFallback,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            BackgroundPolicy::Artwork => "Artwork",
            BackgroundPolicy::SubtleArtwork => "Subtle artwork",
            BackgroundPolicy::Solid => "Solid surface",
            BackgroundPolicy::SafeFallback => "Safe fallback",
        }
    }

    pub const fn storage_key(self) -> &'static str {
        match self {
            BackgroundPolicy::Artwork => "artwork",
            BackgroundPolicy::SubtleArtwork => "subtle_artwork",
            BackgroundPolicy::Solid => "solid",
            BackgroundPolicy::SafeFallback => "safe_fallback",
        }
    }

    pub fn from_storage_key(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "artwork" => BackgroundPolicy::Artwork,
            "solid" => BackgroundPolicy::Solid,
            "safe_fallback" => BackgroundPolicy::SafeFallback,
            _ => BackgroundPolicy::SubtleArtwork,
        }
    }

    /// Returns the dark/light scrim alpha applied above the cached pre-blurred backdrop.
    pub const fn scrim_alpha(self, is_dark: bool) -> Option<f32> {
        match self {
            BackgroundPolicy::Artwork => Some(if is_dark { 0.62 } else { 0.72 }),
            BackgroundPolicy::SubtleArtwork => Some(if is_dark { 0.78 } else { 0.84 }),
            BackgroundPolicy::Solid | BackgroundPolicy::SafeFallback => None,
        }
    }
}

/// Active shell overlay layer (at most one primary modal/menu overlay at a time).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OverlayKind {
    #[default]
    None,
    CommandPalette,
    NotificationCenter,
    ToolbarOverflow,
    BackgroundMenu,
}

/// Sidebar preference isolated from automatic responsive collapse.
#[derive(Debug, Clone, Default)]
pub struct SidebarState {
    pub user_collapsed: bool,
    compact_override_expanded: bool,
}

impl SidebarState {
    pub fn effective_collapsed(&self, bp: Breakpoint) -> bool {
        if bp == Breakpoint::Compact {
            !self.compact_override_expanded
        } else {
            self.user_collapsed
        }
    }

    pub fn target_width(&self, bp: Breakpoint) -> f32 {
        if self.effective_collapsed(bp) {
            metrics::SIDEBAR_COLLAPSED_WIDTH
        } else if bp == Breakpoint::Standard {
            metrics::SIDEBAR_COMPACT_EXPANDED_WIDTH
        } else {
            metrics::SIDEBAR_EXPANDED_WIDTH
        }
    }

    /// Toggles sidebar state. On `Compact` viewports, toggles a temporary override without
    /// mutating the user's saved expanded/collapsed preference.
    /// Returns `true` if the persisted `user_collapsed` preference changed.
    pub fn toggle(&mut self, bp: Breakpoint) -> bool {
        if bp == Breakpoint::Compact {
            self.compact_override_expanded = !self.compact_override_expanded;
            false
        } else {
            self.user_collapsed = !self.user_collapsed;
            true
        }
    }

    pub fn on_breakpoint_changed(&mut self, next: Breakpoint) {
        if next != Breakpoint::Compact {
            self.compact_override_expanded = false;
        }
    }
}

/// In-memory command palette state.
#[derive(Debug, Clone)]
pub struct CommandPaletteState {
    pub query: String,
    pub results: Vec<SearchResult>,
    pub selected_index: usize,
    pub input_id: Id,
}

impl Default for CommandPaletteState {
    fn default() -> Self {
        Self {
            query: String::new(),
            results: Vec::new(),
            selected_index: 0,
            input_id: Id::new("psm-command-palette-input"),
        }
    }
}

impl CommandPaletteState {
    pub fn refresh(&mut self, servers: &[Server]) {
        self.results = search_commands(&self.query, servers, 24);
        if self.results.is_empty() {
            self.selected_index = 0;
        } else if self.selected_index >= self.results.len() {
            self.selected_index = self.results.len() - 1;
        }
    }

    pub fn move_up(&mut self) {
        if !self.results.is_empty() {
            self.selected_index = if self.selected_index == 0 {
                self.results.len() - 1
            } else {
                self.selected_index - 1
            };
        }
    }

    pub fn move_down(&mut self) {
        if !self.results.is_empty() {
            self.selected_index = (self.selected_index + 1) % self.results.len();
        }
    }

    pub fn move_home(&mut self) {
        self.selected_index = 0;
    }

    pub fn move_end(&mut self) {
        if !self.results.is_empty() {
            self.selected_index = self.results.len() - 1;
        }
    }
}

/// Non-intrusive inline shell notice (e.g. server fallback, tray unavailable, unsaved guard).
#[derive(Debug, Clone)]
pub struct ShellNotice {
    pub message: String,
    pub is_warning: bool,
}

/// Demand-driven animations for the shell built exclusively on `psm_ui::animation::AnimationRegistry`.
#[derive(Debug)]
pub struct ShellAnimations {
    registry: AnimationRegistry,
    sidebar_width_rest: f32,
    sidebar_labels_rest: f32,
    drawer_rest: f32,
    palette_rest: f32,
}

impl Default for ShellAnimations {
    fn default() -> Self {
        Self::new(metrics::SIDEBAR_EXPANDED_WIDTH, false)
    }
}

impl ShellAnimations {
    pub fn new(initial_sidebar_width: f32, collapsed: bool) -> Self {
        Self {
            registry: AnimationRegistry::new(),
            sidebar_width_rest: initial_sidebar_width,
            sidebar_labels_rest: if collapsed { 0.0 } else { 1.0 },
            drawer_rest: 0.0,
            palette_rest: 0.0,
        }
    }

    pub fn animate_sidebar(
        &mut self,
        target_width: f32,
        collapsed: bool,
        now: Instant,
        pref: MotionPreference,
        speed: f32,
    ) {
        let dur_ms = if collapsed {
            MotionDurations::SIDEBAR_COLLAPSE_MS
        } else {
            MotionDurations::SIDEBAR_EXPAND_MS
        };
        let dur = MotionDurations::resolve(dur_ms, pref, speed);
        let cur_w = self.sidebar_width();
        self.registry.animate(
            ANIM_SIDEBAR_WIDTH,
            cur_w,
            target_width,
            dur,
            Easing::CubicOut,
            now,
            pref,
        );
        self.sidebar_width_rest = target_width;

        let target_lbl = if collapsed { 0.0 } else { 1.0 };
        let lbl_dur = MotionDurations::resolve(if collapsed { 110 } else { 180 }, pref, speed);
        let cur_lbl = self.sidebar_label_opacity();
        self.registry.animate(
            ANIM_SIDEBAR_LABELS,
            cur_lbl,
            target_lbl,
            lbl_dur,
            Easing::CubicOut,
            now,
            pref,
        );
        self.sidebar_labels_rest = target_lbl;
    }

    pub fn trigger_route_enter(&mut self, now: Instant, pref: MotionPreference, speed: f32) {
        let dur = MotionDurations::resolve(MotionDurations::ROUTE_TRANSITION_MS, pref, speed);
        self.registry.animate(
            ANIM_ROUTE_OPACITY,
            0.78,
            1.0,
            dur,
            Easing::CubicOut,
            now,
            pref,
        );
    }

    pub fn animate_overlay(
        &mut self,
        overlay: OverlayKind,
        now: Instant,
        pref: MotionPreference,
        speed: f32,
    ) {
        let palette_target = if overlay == OverlayKind::CommandPalette {
            1.0
        } else {
            0.0
        };
        let p_ms = if palette_target > 0.5 {
            MotionDurations::PALETTE_OPEN_MS
        } else {
            MotionDurations::PALETTE_CLOSE_MS
        };
        self.registry.animate(
            ANIM_PALETTE,
            self.palette_progress(),
            palette_target,
            MotionDurations::resolve(p_ms, pref, speed),
            Easing::CubicOut,
            now,
            pref,
        );
        self.palette_rest = palette_target;

        let drawer_target = if overlay == OverlayKind::NotificationCenter {
            1.0
        } else {
            0.0
        };
        let d_ms = if drawer_target > 0.5 {
            MotionDurations::DRAWER_OPEN_MS
        } else {
            MotionDurations::DRAWER_CLOSE_MS
        };
        self.registry.animate(
            ANIM_DRAWER,
            self.drawer_progress(),
            drawer_target,
            MotionDurations::resolve(d_ms, pref, speed),
            Easing::CubicOut,
            now,
            pref,
        );
        self.drawer_rest = drawer_target;
    }

    pub fn tick(&mut self, now: Instant) -> bool {
        self.registry.tick(now)
    }

    pub fn set_paused(&mut self, paused: bool) {
        self.registry.set_paused(paused);
    }

    pub fn snap_all_idle(&mut self) {
        self.registry.remove(ANIM_SIDEBAR_WIDTH);
        self.registry.remove(ANIM_SIDEBAR_LABELS);
        self.registry.remove(ANIM_ROUTE_OPACITY);
        self.registry.remove(ANIM_PALETTE);
        self.registry.remove(ANIM_DRAWER);
    }

    pub fn sidebar_width(&self) -> f32 {
        self.registry
            .value(ANIM_SIDEBAR_WIDTH, self.sidebar_width_rest)
    }

    pub fn sidebar_label_opacity(&self) -> f32 {
        self.registry
            .value(ANIM_SIDEBAR_LABELS, self.sidebar_labels_rest)
            .clamp(0.0, 1.0)
    }

    pub fn route_opacity(&self) -> f32 {
        self.registry.value(ANIM_ROUTE_OPACITY, 1.0).clamp(0.0, 1.0)
    }

    pub fn palette_progress(&self) -> f32 {
        self.registry
            .value(ANIM_PALETTE, self.palette_rest)
            .clamp(0.0, 1.0)
    }

    pub fn drawer_progress(&self) -> f32 {
        self.registry
            .value(ANIM_DRAWER, self.drawer_rest)
            .clamp(0.0, 1.0)
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn active_count(&self) -> usize {
        self.registry.active_count()
    }

    pub fn tick_subscription(&self) -> Subscription<Instant> {
        self.registry.tick_subscription()
    }
}

/// Complete state owned by the Phase 4 application shell.
pub struct ShellState {
    pub history: NavigationHistory,
    pub sidebar: SidebarState,
    pub window_presentation: WindowPresentationState,
    pub window_focused: bool,
    pub window_size: Size,
    pub scale_factor: f32,
    pub breakpoint: Breakpoint,
    pub saved_geometry: SavedWindowGeometry,
    pub decorations: WindowDecorationTracker,
    pub capabilities: PlatformCapabilities,
    pub close_policy: ClosePolicy,
    pub background_policy: BackgroundPolicy,
    pub tray_status: TrayStatus,
    pub active_overlay: OverlayKind,
    pub palette: CommandPaletteState,
    pub notifications: NotificationCenter,
    pub toasts: ToastQueue,
    pub animations: ShellAnimations,
    pub notice: Option<ShellNotice>,
    pub persistence: PersistenceDebouncer,
    pub active_job_summary: Option<String>,
    pub hidden_paused_animations: bool,
}

impl ShellState {
    pub fn new(safe_mode: bool, initial_native_decorations: bool) -> Self {
        let caps = PlatformCapabilities::detect();
        let initial_size = Size::new(
            psm_platform::window_state::DEFAULT_MAIN_WIDTH,
            psm_platform::window_state::DEFAULT_MAIN_HEIGHT,
        );
        let bp = Breakpoint::from_width(initial_size.width);
        let sidebar = SidebarState::default();
        let target_w = sidebar.target_width(bp);
        Self {
            history: NavigationHistory::new(Route::Dashboard),
            sidebar,
            window_presentation: WindowPresentationState::Normal,
            window_focused: true,
            window_size: initial_size,
            scale_factor: 1.0,
            breakpoint: bp,
            saved_geometry: SavedWindowGeometry::default(),
            decorations: WindowDecorationTracker::new(initial_native_decorations, &caps),
            capabilities: caps,
            close_policy: ClosePolicy::ExitManager,
            background_policy: if safe_mode {
                BackgroundPolicy::SafeFallback
            } else {
                BackgroundPolicy::SubtleArtwork
            },
            tray_status: if safe_mode {
                TrayStatus::DisabledSafeMode
            } else {
                TrayStatus::Unavailable("Initializing system tray".to_string())
            },
            active_overlay: OverlayKind::None,
            palette: CommandPaletteState::default(),
            notifications: NotificationCenter::new(),
            toasts: ToastQueue::default(),
            animations: ShellAnimations::new(target_w, false),
            notice: None,
            persistence: PersistenceDebouncer::default(),
            active_job_summary: None,
            hidden_paused_animations: false,
        }
    }

    pub fn apply_preferences(
        &mut self,
        prefs: &ShellPreferences,
        servers: &[Server],
        safe_mode: bool,
    ) {
        self.saved_geometry = prefs.geometry;
        self.sidebar.user_collapsed = prefs.sidebar_collapsed;
        self.close_policy = prefs.close_policy;
        if !safe_mode {
            self.background_policy = prefs.background_policy;
        }
        if let Some(route) = prefs.last_route {
            self.history.replace(route, servers);
        }
        let collapsed = self.sidebar.effective_collapsed(self.breakpoint);
        let width = self.sidebar.target_width(self.breakpoint);
        self.animations = ShellAnimations::new(width, collapsed);
    }

    pub fn snapshot_preferences(&self) -> ShellPreferences {
        ShellPreferences {
            geometry: self.saved_geometry,
            sidebar_collapsed: self.sidebar.user_collapsed,
            last_route: self
                .history
                .current()
                .storage_key()
                .and_then(Route::from_storage_key),
            close_policy: self.close_policy,
            background_policy: self.background_policy,
        }
    }

    pub fn update_viewport(&mut self, size: Size, now: Instant, theme: &ThemeConfig) {
        let prev_bp = self.breakpoint;
        let next_bp = Breakpoint::from_width(size.width);
        self.window_size = size;
        self.breakpoint = next_bp;
        self.saved_geometry
            .record_normal_size(size.width, size.height, self.window_presentation);
        if next_bp != prev_bp {
            self.sidebar.on_breakpoint_changed(next_bp);
            let collapsed = self.sidebar.effective_collapsed(next_bp);
            let width = self.sidebar.target_width(next_bp);
            self.animations.animate_sidebar(
                width,
                collapsed,
                now,
                theme.motion_preference(),
                theme.animation_speed,
            );
        }
    }

    pub fn effective_background_policy(&self, theme: &ThemeConfig) -> BackgroundPolicy {
        if theme.safe_mode
            || theme.a11y.reduced_transparency
            || theme.a11y.high_contrast
            || !theme.effective_mode().is_glass()
        {
            BackgroundPolicy::SafeFallback
        } else {
            self.background_policy
        }
    }

    /// True when the global search trigger sits in the custom title bar instead of the toolbar.
    pub fn search_in_title_bar(&self, text_scale: f32) -> bool {
        self.decorations.uses_custom_title_bar()
            && self.window_size.width >= 1180.0
            && text_scale < 1.2
    }

    /// Returns whether a background toast expiration timer is currently needed (zero idle polling).
    pub fn needs_toast_timer(&self) -> bool {
        self.toasts.items().iter().any(|t| !t.persistent)
            && self.window_presentation != WindowPresentationState::HiddenToTray
    }

    pub fn needs_persist_timer(&self) -> bool {
        self.persistence.is_dirty()
    }

    pub fn toast_tick_interval() -> Duration {
        Duration::from_millis(500)
    }

    pub fn active_overlay_open(&self) -> bool {
        self.active_overlay != OverlayKind::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_auto_collapse_preserves_user_preference() {
        let mut s = SidebarState::default();
        assert!(!s.user_collapsed);
        assert!(s.effective_collapsed(Breakpoint::Compact));
        assert!(!s.effective_collapsed(Breakpoint::Wide));

        // Toggling in Compact must NOT flip persisted user_collapsed.
        assert!(!s.toggle(Breakpoint::Compact));
        assert!(!s.user_collapsed);
        assert!(!s.effective_collapsed(Breakpoint::Compact));

        s.on_breakpoint_changed(Breakpoint::Wide);
        assert!(!s.effective_collapsed(Breakpoint::Wide));

        // Toggling in Wide DOES persist user_collapsed.
        assert!(s.toggle(Breakpoint::Wide));
        assert!(s.user_collapsed);
        assert!(s.effective_collapsed(Breakpoint::Wide));
    }

    #[test]
    fn shell_animations_clean_up_to_zero_idle_and_respect_reduced_motion() {
        let t0 = Instant::now();
        let mut anim = ShellAnimations::new(232.0, false);
        assert_eq!(anim.active_count(), 0);

        anim.animate_sidebar(64.0, true, t0, MotionPreference::Full, 1.0);
        assert!(anim.active_count() > 0);
        let still_running = anim.tick(t0 + Duration::from_millis(400));
        assert!(!still_running);
        assert_eq!(anim.active_count(), 0);
        assert_eq!(anim.sidebar_width(), 64.0);

        // Interrupted animation continues smoothly.
        anim.animate_sidebar(232.0, false, t0, MotionPreference::Full, 1.0);
        anim.tick(t0 + Duration::from_millis(120));
        let mid = anim.sidebar_width();
        assert!(mid > 64.0 && mid < 232.0, "mid={mid}");

        // Reduced motion snaps instantaneously.
        anim.animate_sidebar(
            64.0,
            true,
            t0 + Duration::from_millis(120),
            MotionPreference::Reduced,
            1.0,
        );
        assert_eq!(anim.active_count(), 0);
        assert_eq!(anim.sidebar_width(), 64.0);
    }

    #[test]
    fn never_duplicates_search_in_title_bar_and_toolbar() {
        let mut s = ShellState::new(false, false);
        s.window_size = Size::new(1400.0, 900.0);
        // When native decorations are forced, search falls back cleanly to toolbar.
        if s.decorations.uses_custom_title_bar() {
            assert!(s.search_in_title_bar(1.0));
            assert!(!s.search_in_title_bar(1.3));
            s.window_size = Size::new(1024.0, 640.0);
            assert!(!s.search_in_title_bar(1.0));
        }
    }
}
