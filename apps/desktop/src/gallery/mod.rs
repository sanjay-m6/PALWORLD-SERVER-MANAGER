//! Feature-gated interactive component gallery (`--features ui-gallery -- --ui-gallery`).
//!
//! Strictly isolated from `ServiceHub`, SQLite, SteamCMD, Discord, and production data.

mod controls;
mod fixtures;
mod sections_data;
mod sections_feedback;
mod sections_inputs;
mod sections_system;
mod sections_tokens;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use iced::widget::{column, container, image, row, scrollable, stack, text, Space};
use iced::{
    window, Alignment, Background, ContentFit, Element, Length, Padding, Size, Subscription, Task,
    Theme,
};
use psm_theme::component_styles::notification::FeedbackTone;
use psm_theme::typography::inter;
use psm_theme::{spacing, AppearanceMode, Density, MaterialVariant, MotionDurations, ThemeConfig};
use psm_ui::animation::{AnimationRegistry, Easing};
use psm_ui::assets::{bundled_fonts, cached_blurred_backdrop, icon_sized, Icon};
use psm_ui::components::data::{SortDir, TableRowData};
use psm_ui::components::navigation::sidebar_item;
use psm_ui::components::overlays::{confirmation_dialog, modal_overlay, ToastQueue};
use psm_ui::components::selection::{next_highlight, TriState};
use psm_ui::responsive::Breakpoint;

use crate::state::{AppState, InitPhase};
use crate::views;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GallerySection {
    Overview,
    ColorPalette,
    Typography,
    IconLibrary,
    GlassMaterials,
    Buttons,
    Inputs,
    SelectionControls,
    Dropdowns,
    Cards,
    StatusIndicators,
    DataTables,
    Charts,
    ProgressIndicators,
    Navigation,
    Dialogs,
    Notifications,
    LoadingStates,
    EmptyAndErrors,
    AnimationPlayground,
    ResponsiveLayout,
    AccessibilityPreview,
    FoundationPreview,
}

impl GallerySection {
    pub const SIDEBAR: &'static [GallerySection] = &[
        GallerySection::Overview,
        GallerySection::ColorPalette,
        GallerySection::Typography,
        GallerySection::IconLibrary,
        GallerySection::GlassMaterials,
        GallerySection::Buttons,
        GallerySection::Inputs,
        GallerySection::SelectionControls,
        GallerySection::Dropdowns,
        GallerySection::Cards,
        GallerySection::StatusIndicators,
        GallerySection::DataTables,
        GallerySection::Charts,
        GallerySection::ProgressIndicators,
        GallerySection::Navigation,
        GallerySection::Dialogs,
        GallerySection::Notifications,
        GallerySection::LoadingStates,
        GallerySection::EmptyAndErrors,
        GallerySection::AnimationPlayground,
        GallerySection::ResponsiveLayout,
        GallerySection::AccessibilityPreview,
    ];

    pub fn label(self) -> &'static str {
        match self {
            GallerySection::Overview => "01 Overview",
            GallerySection::ColorPalette => "02 Color Palette",
            GallerySection::Typography => "03 Typography",
            GallerySection::IconLibrary => "04 Icon Library",
            GallerySection::GlassMaterials => "05 Glass Materials",
            GallerySection::Buttons => "06 Buttons",
            GallerySection::Inputs => "07 Text Inputs",
            GallerySection::SelectionControls => "08 Selection",
            GallerySection::Dropdowns => "09 Dropdowns",
            GallerySection::Cards => "10 Cards",
            GallerySection::StatusIndicators => "11 Statuses",
            GallerySection::DataTables => "12 Data Tables",
            GallerySection::Charts => "13 Charts",
            GallerySection::ProgressIndicators => "14 Progress",
            GallerySection::Navigation => "15 Navigation",
            GallerySection::Dialogs => "16 Dialogs",
            GallerySection::Notifications => "17 Notifications",
            GallerySection::LoadingStates => "18 Loading",
            GallerySection::EmptyAndErrors => "19 Empty / Error",
            GallerySection::AnimationPlayground => "20 Animations",
            GallerySection::ResponsiveLayout => "21 Responsive",
            GallerySection::AccessibilityPreview => "22 Accessibility",
            GallerySection::FoundationPreview => "Foundation Preview",
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            GallerySection::Overview => Icon::LayoutDashboard,
            GallerySection::ColorPalette => Icon::Palette,
            GallerySection::Typography => Icon::FileText,
            GallerySection::IconLibrary => Icon::Sparkles,
            GallerySection::GlassMaterials => Icon::Layers,
            GallerySection::Buttons => Icon::Play,
            GallerySection::Inputs => Icon::Pencil,
            GallerySection::SelectionControls => Icon::SlidersHorizontal,
            GallerySection::Dropdowns => Icon::ChevronDown,
            GallerySection::Cards => Icon::Server,
            GallerySection::StatusIndicators => Icon::Activity,
            GallerySection::DataTables => Icon::Database,
            GallerySection::Charts => Icon::ChartLine,
            GallerySection::ProgressIndicators => Icon::Gauge,
            GallerySection::Navigation => Icon::PanelLeft,
            GallerySection::Dialogs => Icon::Square,
            GallerySection::Notifications => Icon::Bell,
            GallerySection::LoadingStates => Icon::LoaderCircle,
            GallerySection::EmptyAndErrors => Icon::AlertTriangle,
            GallerySection::AnimationPlayground => Icon::RotateCw,
            GallerySection::ResponsiveLayout => Icon::Maximize,
            GallerySection::AccessibilityPreview => Icon::Contrast,
            GallerySection::FoundationPreview => Icon::ShieldCheck,
        }
    }
}

#[derive(Debug, Clone)]
pub enum GalleryMsg {
    SelectSection(GallerySection),
    SetAppearance(AppearanceMode),
    ToggleDensity,
    ToggleReducedMotion,
    ToggleReducedTransparency,
    SetTextScale(f32),
    SetAnimationSpeed(f32),
    BackdropReady(Option<image::Handle>),
    ButtonClicked(&'static str),
    ToggleDemoLoadingButton,
    InputNameChanged(String),
    InputPasswordChanged(String),
    TogglePasswordReveal,
    InputSearchChanged(String),
    InputPortChanged(String),
    InputNumberChanged(String),
    StepNumber(i64),
    InputPathChanged(String),
    InputActionChanged(String),
    ToggleCheckbox(bool),
    CycleTriState,
    SetRadio(usize),
    ToggleSwitch,
    SetSegment(usize),
    SetSlider(f32),
    SetStepper(i32),
    ToggleDropdown,
    SelectDropdown(usize),
    SearchDropdown(String),
    ToggleMultiSelect(usize, bool),
    SelectCard(usize),
    ToggleExpandCard,
    SortTable(usize),
    SelectTableRow(usize),
    SetTablePage(usize),
    SetDemoTab(usize),
    OpenModal(bool),
    CloseModal,
    ToggleDrawer,
    PushToast(FeedbackTone),
    DismissToast(u64),
    ToggleShimmer,
    ReplayAnimation,
    ReverseAnimation,
    AnimTick(Instant),
    WindowResized(Size),
    CaptureStep,
    CaptureFrame(window::Screenshot),
    CloseRequested(window::Id),
}

pub struct GalleryState {
    pub section: GallerySection,
    pub theme: ThemeConfig,
    pub backdrop: Option<image::Handle>,
    pub viewport: Size,
    pub last_action: &'static str,
    pub demo_loading_btn: bool,
    pub input_name: String,
    pub input_password: String,
    pub password_revealed: bool,
    pub input_search: String,
    pub input_port: String,
    pub input_max_players: String,
    pub input_path: String,
    pub input_action: String,
    pub chk_auto_update: bool,
    pub tri_state: TriState,
    pub radio_choice: usize,
    pub toggle_on: bool,
    pub segment_idx: usize,
    pub slider_val: f32,
    pub stepper_val: i32,
    pub dropdown_options: Vec<String>,
    pub dropdown_open: bool,
    pub dropdown_selected: Option<usize>,
    pub dropdown_search: String,
    pub dropdown_highlight: Option<usize>,
    pub multi_selected: Vec<bool>,
    pub selected_card: usize,
    pub card_expanded: bool,
    pub table_rows: Vec<TableRowData>,
    pub table_selected: Option<usize>,
    pub table_sort: Option<(usize, SortDir)>,
    pub table_page: usize,
    pub progress_val: f32,
    pub demo_tab: usize,
    pub modal_open: bool,
    pub modal_destructive: bool,
    pub drawer_open: bool,
    pub toasts: ToastQueue,
    pub shimmer_running: bool,
    pub anim: AnimationRegistry,
    pub synthetic_foundation: AppState,
    capture_dir: Option<PathBuf>,
    capture_index: usize,
}

struct CaptureShot {
    filename: &'static str,
    mode: AppearanceMode,
    section: GallerySection,
    width: f32,
    height: f32,
    dropdown_open: bool,
    modal_open: bool,
    modal_destructive: bool,
}

const CAPTURE_SHOTS: &[CaptureShot] = &[
    CaptureShot {
        filename: "01-dark-glass-overview.png",
        mode: AppearanceMode::DarkGlass,
        section: GallerySection::Overview,
        width: 1400.0,
        height: 900.0,
        dropdown_open: false,
        modal_open: false,
        modal_destructive: false,
    },
    CaptureShot {
        filename: "02-light-glass-overview.png",
        mode: AppearanceMode::LightGlass,
        section: GallerySection::Overview,
        width: 1400.0,
        height: 900.0,
        dropdown_open: false,
        modal_open: false,
        modal_destructive: false,
    },
    CaptureShot {
        filename: "03-opaque-fallback.png",
        mode: AppearanceMode::DarkOpaqueFallback,
        section: GallerySection::GlassMaterials,
        width: 1400.0,
        height: 900.0,
        dropdown_open: false,
        modal_open: false,
        modal_destructive: false,
    },
    CaptureShot {
        filename: "04-typography.png",
        mode: AppearanceMode::DarkGlass,
        section: GallerySection::Typography,
        width: 1400.0,
        height: 900.0,
        dropdown_open: false,
        modal_open: false,
        modal_destructive: false,
    },
    CaptureShot {
        filename: "05-icon-library.png",
        mode: AppearanceMode::DarkGlass,
        section: GallerySection::IconLibrary,
        width: 1400.0,
        height: 900.0,
        dropdown_open: false,
        modal_open: false,
        modal_destructive: false,
    },
    CaptureShot {
        filename: "06-buttons.png",
        mode: AppearanceMode::DarkGlass,
        section: GallerySection::Buttons,
        width: 1400.0,
        height: 900.0,
        dropdown_open: false,
        modal_open: false,
        modal_destructive: false,
    },
    CaptureShot {
        filename: "07-inputs.png",
        mode: AppearanceMode::DarkGlass,
        section: GallerySection::Inputs,
        width: 1400.0,
        height: 900.0,
        dropdown_open: false,
        modal_open: false,
        modal_destructive: false,
    },
    CaptureShot {
        filename: "08-dropdowns.png",
        mode: AppearanceMode::DarkGlass,
        section: GallerySection::Dropdowns,
        width: 1400.0,
        height: 900.0,
        dropdown_open: true,
        modal_open: false,
        modal_destructive: false,
    },
    CaptureShot {
        filename: "09-cards.png",
        mode: AppearanceMode::DarkGlass,
        section: GallerySection::Cards,
        width: 1400.0,
        height: 900.0,
        dropdown_open: false,
        modal_open: false,
        modal_destructive: false,
    },
    CaptureShot {
        filename: "10-data-tables.png",
        mode: AppearanceMode::DarkGlass,
        section: GallerySection::DataTables,
        width: 1400.0,
        height: 900.0,
        dropdown_open: false,
        modal_open: false,
        modal_destructive: false,
    },
    CaptureShot {
        filename: "11-charts.png",
        mode: AppearanceMode::DarkGlass,
        section: GallerySection::Charts,
        width: 1400.0,
        height: 900.0,
        dropdown_open: false,
        modal_open: false,
        modal_destructive: false,
    },
    CaptureShot {
        filename: "12-modals.png",
        mode: AppearanceMode::DarkGlass,
        section: GallerySection::Dialogs,
        width: 1400.0,
        height: 900.0,
        dropdown_open: false,
        modal_open: true,
        modal_destructive: true,
    },
    CaptureShot {
        filename: "13-notifications.png",
        mode: AppearanceMode::DarkGlass,
        section: GallerySection::Notifications,
        width: 1400.0,
        height: 900.0,
        dropdown_open: false,
        modal_open: false,
        modal_destructive: false,
    },
    CaptureShot {
        filename: "14-animation-playground.png",
        mode: AppearanceMode::DarkGlass,
        section: GallerySection::AnimationPlayground,
        width: 1400.0,
        height: 900.0,
        dropdown_open: false,
        modal_open: false,
        modal_destructive: false,
    },
    CaptureShot {
        filename: "15-compact-layout.png",
        mode: AppearanceMode::DarkGlass,
        section: GallerySection::ResponsiveLayout,
        width: 1024.0,
        height: 640.0,
        dropdown_open: false,
        modal_open: false,
        modal_destructive: false,
    },
    CaptureShot {
        filename: "16-high-contrast.png",
        mode: AppearanceMode::HighContrast,
        section: GallerySection::AccessibilityPreview,
        width: 1400.0,
        height: 900.0,
        dropdown_open: false,
        modal_open: false,
        modal_destructive: false,
    },
    CaptureShot {
        filename: "17-foundation-screen.png",
        mode: AppearanceMode::DarkGlass,
        section: GallerySection::FoundationPreview,
        width: 1400.0,
        height: 900.0,
        dropdown_open: false,
        modal_open: false,
        modal_destructive: false,
    },
];

pub fn run(window_settings: window::Settings, capture_dir: Option<PathBuf>) -> iced::Result {
    let mut app = iced::application(
        move || GalleryState::boot(capture_dir.clone()),
        GalleryState::update,
        GalleryState::view,
    )
    .title(|_: &GalleryState| "Palworld Server Manager — Component Gallery (Phase 2)".to_string())
    .theme(GalleryState::iced_theme)
    .subscription(GalleryState::subscription)
    .window(window_settings);

    for font_bytes in bundled_fonts() {
        app = app.font(font_bytes);
    }
    app.run()
}

impl GalleryState {
    fn boot(capture_dir: Option<PathBuf>) -> (Self, Task<GalleryMsg>) {
        let mut toasts = ToastQueue::default();
        toasts.push(
            FeedbackTone::Success,
            "Design System Loaded",
            "Inter, JetBrains Mono, and 83 Lucide SVGs ready.",
        );
        toasts.push(
            FeedbackTone::Warning,
            "Isolated Gallery Mode",
            "Production DB and services are intentionally disabled.",
        );
        toasts.push(
            FeedbackTone::Danger,
            "Sample Persistent Alert",
            "Critical errors remain visible until dismissed.",
        );

        let mut synthetic = AppState::new(false);
        synthetic.init_phase = InitPhase::Initializing;
        synthetic.theme.has_cached_backdrop = false;

        let is_capture = capture_dir.is_some();
        let state = Self {
            section: GallerySection::Overview,
            theme: ThemeConfig::default(),
            backdrop: None,
            viewport: Size::new(1400.0, 900.0),
            last_action: "None",
            demo_loading_btn: false,
            input_name: "Palworld Main".into(),
            input_password: "demo-secret-value".into(),
            password_revealed: false,
            input_search: String::new(),
            input_port: "8211".into(),
            input_max_players: "32".into(),
            input_path: "C:\\Palworld Servers\\Main Cluster".into(),
            input_action: String::new(),
            chk_auto_update: true,
            tri_state: TriState::Indeterminate,
            radio_choice: 0,
            toggle_on: true,
            segment_idx: 0,
            slider_val: 14.0,
            stepper_val: 10,
            dropdown_options: fixtures::DROPDOWN_REGIONS
                .iter()
                .map(|s| (*s).to_string())
                .collect(),
            dropdown_open: false,
            dropdown_selected: Some(0),
            dropdown_search: String::new(),
            dropdown_highlight: Some(0),
            multi_selected: vec![true, false, true, true, false],
            selected_card: 0,
            card_expanded: true,
            table_rows: fixtures::sample_table_rows(),
            table_selected: Some(1),
            table_sort: Some((0, SortDir::Asc)),
            table_page: 0,
            progress_val: 0.68,
            demo_tab: 0,
            modal_open: false,
            modal_destructive: true,
            drawer_open: false,
            toasts,
            shimmer_running: false,
            anim: AnimationRegistry::new(),
            synthetic_foundation: synthetic,
            capture_dir,
            capture_index: 0,
        };

        let backdrop_task = Task::perform(
            async {
                tokio::task::spawn_blocking(cached_blurred_backdrop)
                    .await
                    .ok()
                    .flatten()
            },
            GalleryMsg::BackdropReady,
        );
        let init_task = if is_capture {
            Task::batch([
                backdrop_task,
                Task::perform(
                    async { tokio::time::sleep(Duration::from_millis(1400)).await },
                    |_| GalleryMsg::CaptureStep,
                ),
            ])
        } else {
            backdrop_task
        };
        (state, init_task)
    }

    fn iced_theme(&self) -> Theme {
        self.theme.iced_theme()
    }

    fn subscription(&self) -> Subscription<GalleryMsg> {
        let mut subs = vec![window::events().filter_map(|(id, ev)| match ev {
            window::Event::Resized(sz) => Some(GalleryMsg::WindowResized(sz)),
            window::Event::CloseRequested => Some(GalleryMsg::CloseRequested(id)),
            _ => None,
        })];
        let anim_sub = self.anim.tick_subscription().map(GalleryMsg::AnimTick);
        subs.push(anim_sub);
        Subscription::batch(subs)
    }

    fn scaled_duration(&self, base_ms: u64) -> Duration {
        let speed = self.theme.animation_speed.clamp(0.25, 4.0);
        Duration::from_millis(((base_ms as f32) / speed).round() as u64)
    }

    fn update(&mut self, msg: GalleryMsg) -> Task<GalleryMsg> {
        let now = Instant::now();
        let pref = self.theme.motion_preference();
        match msg {
            GalleryMsg::SelectSection(sec) => {
                self.section = sec;
                self.modal_open = false;
            }
            GalleryMsg::SetAppearance(mode) => {
                self.theme.mode = mode;
                self.synthetic_foundation.theme.mode = mode;
            }
            GalleryMsg::ToggleDensity => {
                self.theme.density = match self.theme.density {
                    Density::Compact => Density::Comfortable,
                    Density::Comfortable => Density::Compact,
                };
            }
            GalleryMsg::ToggleReducedMotion => {
                self.theme.a11y.reduced_motion = !self.theme.a11y.reduced_motion;
                let target = if self.theme.a11y.reduced_motion {
                    1.0
                } else {
                    0.0
                };
                self.anim.animate(
                    "reduced-motion",
                    1.0 - target,
                    target,
                    self.scaled_duration(MotionDurations::TOGGLE_MS),
                    Easing::CubicOut,
                    now,
                    self.theme.motion_preference(),
                );
            }
            GalleryMsg::ToggleReducedTransparency => {
                self.theme.a11y.reduced_transparency = !self.theme.a11y.reduced_transparency;
                let target = if self.theme.a11y.reduced_transparency {
                    1.0
                } else {
                    0.0
                };
                self.anim.animate(
                    "reduced-transp",
                    1.0 - target,
                    target,
                    self.scaled_duration(MotionDurations::TOGGLE_MS),
                    Easing::CubicOut,
                    now,
                    pref,
                );
            }
            GalleryMsg::SetTextScale(s) => self.theme.a11y.text_scale = s,
            GalleryMsg::SetAnimationSpeed(s) => self.theme.animation_speed = s,
            GalleryMsg::BackdropReady(handle) => {
                let ok = handle.is_some();
                self.backdrop = handle;
                self.theme.has_cached_backdrop = ok;
                self.synthetic_foundation.theme.has_cached_backdrop = ok;
            }
            GalleryMsg::ButtonClicked(lbl) => self.last_action = lbl,
            GalleryMsg::ToggleDemoLoadingButton => self.demo_loading_btn = !self.demo_loading_btn,
            GalleryMsg::InputNameChanged(v) => self.input_name = v,
            GalleryMsg::InputPasswordChanged(v) => self.input_password = v,
            GalleryMsg::TogglePasswordReveal => self.password_revealed = !self.password_revealed,
            GalleryMsg::InputSearchChanged(v) => self.input_search = v,
            GalleryMsg::InputPortChanged(v) => self.input_port = v,
            GalleryMsg::InputNumberChanged(v) => self.input_max_players = v,
            GalleryMsg::StepNumber(delta) => {
                let cur = self.input_max_players.parse::<i64>().unwrap_or(32);
                self.input_max_players = (cur + delta).clamp(1, 64).to_string();
            }
            GalleryMsg::InputPathChanged(v) => self.input_path = v,
            GalleryMsg::InputActionChanged(v) => self.input_action = v,
            GalleryMsg::ToggleCheckbox(v) => self.chk_auto_update = v,
            GalleryMsg::CycleTriState => self.tri_state = self.tri_state.next(),
            GalleryMsg::SetRadio(idx) => self.radio_choice = idx,
            GalleryMsg::ToggleSwitch => {
                let prev = if self.toggle_on { 1.0 } else { 0.0 };
                self.toggle_on = !self.toggle_on;
                let next = if self.toggle_on { 1.0 } else { 0.0 };
                self.anim.animate(
                    "demo-toggle",
                    prev,
                    next,
                    self.scaled_duration(MotionDurations::TOGGLE_MS),
                    Easing::CubicOut,
                    now,
                    pref,
                );
            }
            GalleryMsg::SetSegment(idx) => self.segment_idx = idx,
            GalleryMsg::SetSlider(v) => self.slider_val = v,
            GalleryMsg::SetStepper(v) => self.stepper_val = v,
            GalleryMsg::ToggleDropdown => {
                self.dropdown_open = !self.dropdown_open;
                self.dropdown_highlight =
                    next_highlight(self.dropdown_highlight, self.dropdown_options.len(), true);
            }
            GalleryMsg::SelectDropdown(idx) => {
                self.dropdown_selected = Some(idx);
                self.dropdown_open = false;
            }
            GalleryMsg::SearchDropdown(q) => self.dropdown_search = q,
            GalleryMsg::ToggleMultiSelect(idx, val) => {
                if let Some(slot) = self.multi_selected.get_mut(idx) {
                    *slot = val;
                }
            }
            GalleryMsg::SelectCard(idx) => self.selected_card = idx,
            GalleryMsg::ToggleExpandCard => self.card_expanded = !self.card_expanded,
            GalleryMsg::SortTable(col) => {
                let dir = match self.table_sort {
                    Some((c, SortDir::Asc)) if c == col => SortDir::Desc,
                    _ => SortDir::Asc,
                };
                self.table_sort = Some((col, dir));
                self.table_rows.sort_by(|a, b| {
                    let av = a.cells.get(col).map(String::as_str).unwrap_or("");
                    let bv = b.cells.get(col).map(String::as_str).unwrap_or("");
                    match dir {
                        SortDir::Asc => av.cmp(bv),
                        SortDir::Desc => bv.cmp(av),
                    }
                });
            }
            GalleryMsg::SelectTableRow(id) => self.table_selected = Some(id),
            GalleryMsg::SetTablePage(p) => self.table_page = p,
            GalleryMsg::SetDemoTab(t) => self.demo_tab = t,
            GalleryMsg::OpenModal(destructive) => {
                self.modal_destructive = destructive;
                self.modal_open = true;
            }
            GalleryMsg::CloseModal => self.modal_open = false,
            GalleryMsg::ToggleDrawer => self.drawer_open = !self.drawer_open,
            GalleryMsg::PushToast(tone) => {
                self.toasts.push(
                    tone,
                    format!("{tone:?} Demo"),
                    "Interactive gallery notification preview.",
                );
            }
            GalleryMsg::DismissToast(id) => self.toasts.dismiss(id),
            GalleryMsg::ToggleShimmer => {
                self.shimmer_running = !self.shimmer_running;
                if self.shimmer_running {
                    self.anim.animate(
                        "shimmer",
                        0.0,
                        1.0,
                        self.scaled_duration(1200),
                        Easing::Linear,
                        now,
                        pref,
                    );
                } else {
                    self.anim.remove("shimmer");
                }
            }
            GalleryMsg::ReplayAnimation => {
                self.anim.animate(
                    "playground",
                    0.0,
                    1.0,
                    self.scaled_duration(600),
                    Easing::CubicOut,
                    now,
                    pref,
                );
            }
            GalleryMsg::ReverseAnimation => {
                let cur = self.anim.value("playground", 0.62);
                let target = if cur > 0.5 { 0.0 } else { 1.0 };
                self.anim.animate(
                    "playground",
                    cur,
                    target,
                    self.scaled_duration(600),
                    Easing::CubicInOut,
                    now,
                    pref,
                );
            }
            GalleryMsg::AnimTick(t) => {
                let active = self.anim.tick(t);
                if self.shimmer_running && !active {
                    self.anim.animate(
                        "shimmer",
                        0.0,
                        1.0,
                        self.scaled_duration(1200),
                        Easing::Linear,
                        t,
                        pref,
                    );
                }
            }
            GalleryMsg::WindowResized(sz) => self.viewport = sz,
            GalleryMsg::CaptureStep => return self.prepare_next_capture(),
            GalleryMsg::CaptureFrame(shot) => return self.save_capture_and_advance(shot),
            GalleryMsg::CloseRequested(id) => return window::close(id),
        }
        Task::none()
    }

    fn prepare_next_capture(&mut self) -> Task<GalleryMsg> {
        let Some(shot) = CAPTURE_SHOTS.get(self.capture_index) else {
            return window::latest().and_then(window::close);
        };
        self.theme.mode = shot.mode;
        self.theme.a11y.high_contrast = shot.mode == AppearanceMode::HighContrast;
        self.synthetic_foundation.theme.mode = shot.mode;
        self.section = shot.section;
        self.dropdown_open = shot.dropdown_open;
        self.modal_open = shot.modal_open;
        self.modal_destructive = shot.modal_destructive;

        let target_size = Size::new(shot.width, shot.height);
        self.viewport = target_size;

        window::latest().and_then(move |id| {
            Task::batch([
                window::resize(id, target_size),
                Task::perform(
                    async { tokio::time::sleep(Duration::from_millis(320)).await },
                    |_| (),
                )
                .then(move |_| window::screenshot(id))
                .map(GalleryMsg::CaptureFrame),
            ])
        })
    }

    fn save_capture_and_advance(&mut self, shot: window::Screenshot) -> Task<GalleryMsg> {
        if let (Some(dir), Some(spec)) = (&self.capture_dir, CAPTURE_SHOTS.get(self.capture_index))
        {
            let _ = std::fs::create_dir_all(dir);
            let out_path = dir.join(spec.filename);
            if let Err(err) = ::image::save_buffer(
                &out_path,
                &shot.rgba,
                shot.size.width,
                shot.size.height,
                ::image::ColorType::Rgba8,
            ) {
                tracing::error!(path = %out_path.display(), error = %err, "Failed to save screenshot");
            } else {
                tracing::info!(
                    path = %out_path.display(),
                    w = shot.size.width,
                    h = shot.size.height,
                    "Saved gallery screenshot"
                );
            }
        }
        self.capture_index += 1;
        if self.capture_index >= CAPTURE_SHOTS.len() {
            return window::latest().and_then(window::close);
        }
        self.prepare_next_capture()
    }

    fn view(&self) -> Element<'_, GalleryMsg> {
        if self.section == GallerySection::FoundationPreview {
            return views::foundation::view(&self.synthetic_foundation)
                .map(|_| GalleryMsg::SelectSection(GallerySection::Overview));
        }

        let cfg = &self.theme;
        let c = cfg.colors();
        let bp = Breakpoint::from_width(self.viewport.width);
        let sidebar_w = if bp == Breakpoint::Compact {
            194.0
        } else {
            216.0
        };

        let mut nav = column![
            row![
                icon_sized(Icon::Layers, 18.0, c.accent),
                text("UI Gallery")
                    .font(inter(iced::font::Weight::Bold))
                    .size(cfg.scaled_font(15.0))
                    .color(c.text_primary),
            ]
            .spacing(spacing::SM)
            .align_y(Alignment::Center),
            Space::new().height(spacing::XS),
        ]
        .spacing(2.0);

        for &sec in GallerySection::SIDEBAR {
            nav = nav.push(sidebar_item(
                cfg,
                sec.icon(),
                sec.label(),
                None,
                self.section == sec,
                false,
                Some(GalleryMsg::SelectSection(sec)),
            ));
        }

        let cfg_side = *cfg;
        let sidebar = container(scrollable(nav).height(Length::Fill))
            .width(Length::Fixed(sidebar_w))
            .height(Length::Fill)
            .padding(Padding::from(spacing::SM))
            .style(move |_| {
                psm_theme::component_styles::surface::material_style(
                    &cfg_side,
                    MaterialVariant::SidebarGlass,
                )
            });

        let body: Element<'_, GalleryMsg> = match self.section {
            GallerySection::Overview => sections_tokens::overview(cfg, bp),
            GallerySection::ColorPalette => sections_tokens::color_palette(cfg, bp),
            GallerySection::Typography => sections_tokens::typography(cfg),
            GallerySection::IconLibrary => sections_tokens::icon_library(cfg, bp),
            GallerySection::GlassMaterials => sections_tokens::glass_materials(cfg, bp),
            GallerySection::Buttons => sections_inputs::buttons(cfg, self),
            GallerySection::Inputs => sections_inputs::inputs(cfg, self, bp),
            GallerySection::SelectionControls => sections_inputs::selection_controls(cfg, self, bp),
            GallerySection::Dropdowns => sections_inputs::dropdowns(cfg, self, bp),
            GallerySection::Cards => sections_data::cards(cfg, self, bp),
            GallerySection::StatusIndicators => sections_data::statuses(cfg),
            GallerySection::DataTables => sections_data::data_tables(cfg, self),
            GallerySection::Charts => sections_data::charts(cfg, bp),
            GallerySection::ProgressIndicators => sections_data::progress(cfg, self),
            GallerySection::Navigation => sections_data::navigation(cfg, self),
            GallerySection::Dialogs => sections_feedback::dialogs(cfg, self),
            GallerySection::Notifications => sections_feedback::notifications(cfg, self),
            GallerySection::LoadingStates => sections_feedback::loading_states(cfg, self),
            GallerySection::EmptyAndErrors => sections_feedback::empty_and_errors(cfg, bp),
            GallerySection::AnimationPlayground => sections_system::animation_playground(cfg, self),
            GallerySection::ResponsiveLayout => sections_system::responsive_layout(
                cfg,
                bp,
                self.viewport.width,
                self.viewport.height,
            ),
            GallerySection::AccessibilityPreview => sections_system::accessibility_preview(cfg),
            GallerySection::FoundationPreview => unreachable!(),
        };

        let rm_t = self.anim.value(
            "reduced-motion",
            if cfg.a11y.reduced_motion { 1.0 } else { 0.0 },
        );
        let rt_t = self.anim.value(
            "reduced-transp",
            if cfg.a11y.reduced_transparency {
                1.0
            } else {
                0.0
            },
        );

        let right_col = column![
            controls::view(cfg, rm_t, rt_t),
            scrollable(
                container(body)
                    .width(Length::Fill)
                    .padding(Padding::from(bp.page_padding()))
            )
            .width(Length::Fill)
            .height(Length::Fill),
        ]
        .width(Length::Fill)
        .height(Length::Fill);

        let fg_layout = row![sidebar, right_col]
            .width(Length::Fill)
            .height(Length::Fill);

        let base_layer: Element<'_, GalleryMsg> =
            if cfg.effective_mode().is_glass() && !cfg.a11y.reduced_transparency {
                if let Some(ref handle) = self.backdrop {
                    let tint = iced::Color {
                        a: if c.is_dark() { 0.72 } else { 0.78 },
                        ..c.background
                    };
                    stack![
                        image(handle.clone())
                            .width(Length::Fill)
                            .height(Length::Fill)
                            .content_fit(ContentFit::Cover),
                        container(Space::new())
                            .width(Length::Fill)
                            .height(Length::Fill)
                            .style(move |_| container::Style {
                                background: Some(Background::Color(tint)),
                                ..container::Style::default()
                            }),
                        fg_layout,
                    ]
                    .into()
                } else {
                    container(fg_layout)
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .style(move |_| container::Style {
                            background: Some(Background::Color(c.background)),
                            ..container::Style::default()
                        })
                        .into()
                }
            } else {
                container(fg_layout)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .style(move |_| container::Style {
                        background: Some(Background::Color(c.background)),
                        ..container::Style::default()
                    })
                    .into()
            };

        if self.modal_open {
            let dialog = confirmation_dialog(
                cfg,
                if self.modal_destructive {
                    "Delete Demo Server?"
                } else {
                    "Apply Configuration Changes?"
                },
                if self.modal_destructive {
                    "This destructive confirmation preview explains consequences clearly before allowing action. Zero real files are modified in the gallery."
                } else {
                    "Confirms a standard modal workflow with safe Cancel and primary actions."
                },
                self.modal_destructive,
                if self.modal_destructive {
                    "Delete (Demo)"
                } else {
                    "Apply (Demo)"
                },
                GalleryMsg::CloseModal,
                GalleryMsg::CloseModal,
            );
            modal_overlay(cfg, base_layer, dialog, 460.0, Some(GalleryMsg::CloseModal))
        } else {
            base_layer
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gallery_has_22_sidebar_sections_and_17_capture_shots() {
        assert_eq!(GallerySection::SIDEBAR.len(), 22);
        assert_eq!(CAPTURE_SHOTS.len(), 17);
        for &sec in GallerySection::SIDEBAR {
            let _ = sec.icon().handle();
            assert!(!sec.label().is_empty());
        }
    }
}
