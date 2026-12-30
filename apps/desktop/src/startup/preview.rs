//! Isolated feature-gated startup splash preview (`--features startup-preview -- --startup-preview`).
//!
//! Strictly isolated from production SQLite, `ServiceHub`, SteamCMD, server processes,
//! Discord, and user settings. Any artificial delays exist ONLY inside this preview runner.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use iced::widget::image;
use iced::{clipboard, window, Element, Size, Subscription, Task};
use psm_theme::{AppearanceMode, MotionPreference, ThemeConfig};
use psm_ui::assets::{bundled_fonts, cached_blurred_backdrop, cached_splash_artwork};

use crate::startup::animation::{SplashAnimations, SplashVisualFrame};
use crate::startup::copy::{self, StartupLocale};
use crate::startup::first_launch::LaunchContext;
use crate::startup::recovery::{StartupErrorKind, StartupFailure};
use crate::startup::stage::StartupStage;
use crate::startup::transition;
use crate::state::{AppState, InitPhase};
use crate::views;

/// All supported preview scenarios (isolated synthetic fixtures only).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PreviewScenario {
    #[default]
    Normal,
    Fast,
    Slow,
    FirstLaunch,
    ExistingInstall,
    ExistingNoServers,
    DatabaseLocked,
    DatabaseCorrupt,
    PermissionDenied,
    MissingArtwork,
    DelayedArtwork,
    ServiceFailure,
    HighContrast,
    ReducedMotion,
    ReducedTransparency,
    LargeText,
    SafeMode,
    RetrySuccess,
    Cancel,
    Compact,
}

impl PreviewScenario {
    pub fn from_name(name: &str) -> Self {
        match name.trim().to_ascii_lowercase().as_str() {
            "fast" | "very-fast" => Self::Fast,
            "slow" => Self::Slow,
            "first-launch" => Self::FirstLaunch,
            "existing" | "existing-install" => Self::ExistingInstall,
            "existing-no-servers" | "zero-servers" => Self::ExistingNoServers,
            "database-locked" | "db-locked" => Self::DatabaseLocked,
            "database-corrupt" | "db-corrupt" => Self::DatabaseCorrupt,
            "permission-denied" => Self::PermissionDenied,
            "missing-artwork" => Self::MissingArtwork,
            "delayed-artwork" => Self::DelayedArtwork,
            "service-failure" => Self::ServiceFailure,
            "high-contrast" => Self::HighContrast,
            "reduced-motion" => Self::ReducedMotion,
            "reduced-transparency" => Self::ReducedTransparency,
            "large-text" => Self::LargeText,
            "safe-mode" => Self::SafeMode,
            "retry-success" | "retry" => Self::RetrySuccess,
            "cancel" | "cancellation" => Self::Cancel,
            "compact" => Self::Compact,
            _ => Self::Normal,
        }
    }
}

#[derive(Debug, Clone)]
pub struct PreviewOptions {
    pub scenario: PreviewScenario,
    pub locale: StartupLocale,
    pub capture_dir: Option<PathBuf>,
}

impl PreviewOptions {
    pub fn from_args(args: &[String]) -> Self {
        let scenario = args
            .iter()
            .position(|a| a == "--scenario")
            .and_then(|i| args.get(i + 1))
            .map(|s| PreviewScenario::from_name(s))
            .unwrap_or_default();
        let locale = args
            .iter()
            .position(|a| a == "--locale")
            .and_then(|i| args.get(i + 1))
            .map(|s| StartupLocale::from_code(s))
            .unwrap_or(StartupLocale::En);
        let capture_dir = args
            .iter()
            .position(|a| a == "--capture-screenshots")
            .and_then(|i| args.get(i + 1))
            .map(PathBuf::from);
        Self {
            scenario,
            locale,
            capture_dir,
        }
    }
}

#[derive(Debug, Clone)]
pub enum PreviewMsg {
    WindowId(Option<window::Id>),
    ArtworkReady(Option<image::Handle>),
    BackdropReady(Option<image::Handle>),
    AdvanceStage(usize),
    AnimTick(Instant),
    Retry,
    ToggleDetails,
    CopyDiagnostics,
    DiagnosticsCopied,
    Exit,
    CaptureStep,
    CaptureFrame(window::Screenshot),
}

struct CaptureSpec {
    filename: &'static str,
    mode: AppearanceMode,
    high_contrast: bool,
    reduced_motion: bool,
    reduced_transparency: bool,
    safe_mode: bool,
    text_scale: f32,
    compact: bool,
    show_artwork: bool,
    show_foundation: bool,
    status_text: &'static str,
    progress_target: Option<f32>,
    frame: SplashVisualFrame,
    failure: Option<(StartupErrorKind, StartupStage, &'static str)>,
    details_expanded: bool,
    width: f32,
    height: f32,
}

fn capture_specs() -> Vec<CaptureSpec> {
    let base_frame = SplashVisualFrame::default();
    vec![
        CaptureSpec {
            filename: "01-startup-initial.png",
            mode: AppearanceMode::DarkGlass,
            high_contrast: false,
            reduced_motion: false,
            reduced_transparency: false,
            safe_mode: false,
            text_scale: 1.0,
            compact: false,
            show_artwork: false,
            show_foundation: false,
            status_text: copy::stage_message(StartupLocale::En, StartupStage::Preparing),
            progress_target: None,
            frame: SplashVisualFrame {
                window_opacity: 0.90,
                logo_opacity: 0.65,
                logo_scale: 0.96,
                title_opacity: 0.45,
                title_offset_y: 4.0,
                subtitle_opacity: 0.25,
                status_opacity: 0.85,
                progress_fraction: 0.0,
                indeterminate_phase: 0.14,
                exit_opacity: 1.0,
                main_entry_opacity: 1.0,
            },
            failure: None,
            details_expanded: false,
            width: transition::SPLASH_WIDTH,
            height: transition::SPLASH_HEIGHT,
        },
        CaptureSpec {
            filename: "02-startup-branding.png",
            mode: AppearanceMode::DarkGlass,
            high_contrast: false,
            reduced_motion: false,
            reduced_transparency: false,
            safe_mode: false,
            text_scale: 1.0,
            compact: false,
            show_artwork: true,
            show_foundation: false,
            status_text: copy::stage_message(StartupLocale::En, StartupStage::Preparing),
            progress_target: None,
            frame: SplashVisualFrame {
                indeterminate_phase: 0.30,
                ..base_frame
            },
            failure: None,
            details_expanded: false,
            width: transition::SPLASH_WIDTH,
            height: transition::SPLASH_HEIGHT,
        },
        CaptureSpec {
            filename: "03-startup-loading.png",
            mode: AppearanceMode::DarkGlass,
            high_contrast: false,
            reduced_motion: false,
            reduced_transparency: false,
            safe_mode: false,
            text_scale: 1.0,
            compact: false,
            show_artwork: true,
            show_foundation: false,
            status_text: copy::stage_message(StartupLocale::En, StartupStage::LoadingResources),
            progress_target: None,
            frame: SplashVisualFrame {
                indeterminate_phase: 0.52,
                ..base_frame
            },
            failure: None,
            details_expanded: false,
            width: transition::SPLASH_WIDTH,
            height: transition::SPLASH_HEIGHT,
        },
        CaptureSpec {
            filename: "04-startup-database.png",
            mode: AppearanceMode::DarkGlass,
            high_contrast: false,
            reduced_motion: false,
            reduced_transparency: false,
            safe_mode: false,
            text_scale: 1.0,
            compact: false,
            show_artwork: true,
            show_foundation: false,
            status_text: copy::stage_message(StartupLocale::En, StartupStage::OpeningDatabase),
            progress_target: Some(0.45),
            frame: SplashVisualFrame {
                progress_fraction: 0.45,
                ..base_frame
            },
            failure: None,
            details_expanded: false,
            width: transition::SPLASH_WIDTH,
            height: transition::SPLASH_HEIGHT,
        },
        CaptureSpec {
            filename: "05-startup-services.png",
            mode: AppearanceMode::DarkGlass,
            high_contrast: false,
            reduced_motion: false,
            reduced_transparency: false,
            safe_mode: false,
            text_scale: 1.0,
            compact: false,
            show_artwork: true,
            show_foundation: false,
            status_text: copy::stage_message(StartupLocale::En, StartupStage::InitializingServices),
            progress_target: Some(0.74),
            frame: SplashVisualFrame {
                progress_fraction: 0.74,
                ..base_frame
            },
            failure: None,
            details_expanded: false,
            width: transition::SPLASH_WIDTH,
            height: transition::SPLASH_HEIGHT,
        },
        CaptureSpec {
            filename: "06-startup-ready.png",
            mode: AppearanceMode::DarkGlass,
            high_contrast: false,
            reduced_motion: false,
            reduced_transparency: false,
            safe_mode: false,
            text_scale: 1.0,
            compact: false,
            show_artwork: true,
            show_foundation: false,
            status_text: copy::stage_message(StartupLocale::En, StartupStage::Ready),
            progress_target: Some(1.0),
            frame: SplashVisualFrame {
                progress_fraction: 1.0,
                ..base_frame
            },
            failure: None,
            details_expanded: false,
            width: transition::SPLASH_WIDTH,
            height: transition::SPLASH_HEIGHT,
        },
        CaptureSpec {
            filename: "07-startup-opaque-fallback.png",
            mode: AppearanceMode::DarkOpaqueFallback,
            high_contrast: false,
            reduced_motion: false,
            reduced_transparency: true,
            safe_mode: false,
            text_scale: 1.0,
            compact: false,
            show_artwork: false,
            show_foundation: false,
            status_text: copy::stage_message(StartupLocale::En, StartupStage::OpeningDatabase),
            progress_target: Some(0.42),
            frame: SplashVisualFrame {
                progress_fraction: 0.42,
                ..base_frame
            },
            failure: None,
            details_expanded: false,
            width: transition::SPLASH_WIDTH,
            height: transition::SPLASH_HEIGHT,
        },
        CaptureSpec {
            filename: "08-startup-high-contrast.png",
            mode: AppearanceMode::HighContrast,
            high_contrast: true,
            reduced_motion: false,
            reduced_transparency: true,
            safe_mode: false,
            text_scale: 1.0,
            compact: false,
            show_artwork: false,
            show_foundation: false,
            status_text: copy::stage_message(StartupLocale::En, StartupStage::OpeningDatabase),
            progress_target: Some(0.55),
            frame: SplashVisualFrame {
                progress_fraction: 0.55,
                ..base_frame
            },
            failure: None,
            details_expanded: false,
            width: transition::SPLASH_WIDTH,
            height: transition::SPLASH_HEIGHT,
        },
        CaptureSpec {
            filename: "09-startup-reduced-motion.png",
            mode: AppearanceMode::DarkGlass,
            high_contrast: false,
            reduced_motion: true,
            reduced_transparency: false,
            safe_mode: false,
            text_scale: 1.0,
            compact: false,
            show_artwork: true,
            show_foundation: false,
            status_text: copy::stage_message(StartupLocale::En, StartupStage::LoadingPreferences),
            progress_target: None,
            frame: base_frame,
            failure: None,
            details_expanded: false,
            width: transition::SPLASH_WIDTH,
            height: transition::SPLASH_HEIGHT,
        },
        CaptureSpec {
            filename: "10-startup-database-error.png",
            mode: AppearanceMode::DarkGlass,
            high_contrast: false,
            reduced_motion: false,
            reduced_transparency: false,
            safe_mode: false,
            text_scale: 1.0,
            compact: false,
            show_artwork: false,
            show_foundation: false,
            status_text: "",
            progress_target: None,
            frame: base_frame,
            failure: Some((
                StartupErrorKind::DatabaseLocked,
                StartupStage::OpeningDatabase,
                "Failed to enable WAL mode on '/preview/palworld_manager.db': database is locked",
            )),
            details_expanded: true,
            width: transition::SPLASH_WIDTH,
            height: transition::SPLASH_ERROR_EXPANDED_HEIGHT,
        },
        CaptureSpec {
            filename: "11-startup-retry.png",
            mode: AppearanceMode::DarkGlass,
            high_contrast: false,
            reduced_motion: false,
            reduced_transparency: false,
            safe_mode: false,
            text_scale: 1.0,
            compact: false,
            show_artwork: true,
            show_foundation: false,
            status_text: "Retrying local database connection...",
            progress_target: Some(0.40),
            frame: SplashVisualFrame {
                progress_fraction: 0.40,
                ..base_frame
            },
            failure: None,
            details_expanded: false,
            width: transition::SPLASH_WIDTH,
            height: transition::SPLASH_HEIGHT,
        },
        CaptureSpec {
            filename: "12-startup-safe-mode.png",
            mode: AppearanceMode::DarkOpaqueFallback,
            high_contrast: false,
            reduced_motion: false,
            reduced_transparency: false,
            safe_mode: true,
            text_scale: 1.0,
            compact: false,
            show_artwork: false,
            show_foundation: false,
            status_text: copy::stage_message(StartupLocale::En, StartupStage::InitializingServices),
            progress_target: Some(0.70),
            frame: SplashVisualFrame {
                progress_fraction: 0.70,
                ..base_frame
            },
            failure: None,
            details_expanded: false,
            width: transition::SPLASH_WIDTH,
            height: transition::SPLASH_HEIGHT,
        },
        CaptureSpec {
            filename: "13-startup-large-text.png",
            mode: AppearanceMode::DarkGlass,
            high_contrast: false,
            reduced_motion: false,
            reduced_transparency: false,
            safe_mode: false,
            text_scale: 1.35,
            compact: false,
            show_artwork: true,
            show_foundation: false,
            status_text: copy::stage_message(StartupLocale::De, StartupStage::InitializingServices),
            progress_target: Some(0.66),
            frame: SplashVisualFrame {
                progress_fraction: 0.66,
                ..base_frame
            },
            failure: None,
            details_expanded: false,
            width: 628.0,
            height: 389.0,
        },
        CaptureSpec {
            filename: "14-startup-compact.png",
            mode: AppearanceMode::DarkGlass,
            high_contrast: false,
            reduced_motion: false,
            reduced_transparency: false,
            safe_mode: false,
            text_scale: 1.0,
            compact: true,
            show_artwork: true,
            show_foundation: false,
            status_text: copy::stage_message(
                StartupLocale::En,
                StartupStage::LoadingServerInventory,
            ),
            progress_target: Some(0.80),
            frame: SplashVisualFrame {
                progress_fraction: 0.80,
                ..base_frame
            },
            failure: None,
            details_expanded: false,
            width: transition::SPLASH_COMPACT_WIDTH,
            height: transition::SPLASH_COMPACT_HEIGHT,
        },
        CaptureSpec {
            filename: "15-main-window-handoff.png",
            mode: AppearanceMode::DarkGlass,
            high_contrast: false,
            reduced_motion: false,
            reduced_transparency: false,
            safe_mode: false,
            text_scale: 1.0,
            compact: false,
            show_artwork: false,
            show_foundation: true,
            status_text: "",
            progress_target: Some(1.0),
            frame: base_frame,
            failure: None,
            details_expanded: false,
            width: transition::MAIN_DEFAULT_WIDTH,
            height: transition::MAIN_DEFAULT_HEIGHT,
        },
    ]
}

struct PreviewApp {
    opts: PreviewOptions,
    theme: ThemeConfig,
    artwork: Option<image::Handle>,
    foundation: AppState,
    window_id: Option<window::Id>,
    status_text: String,
    progress_target: Option<f32>,
    is_slow: bool,
    compact: bool,
    show_foundation: bool,
    failure: Option<StartupFailure>,
    details_expanded: bool,
    diagnostics_copied: bool,
    anim: SplashAnimations,
    frame_override: Option<SplashVisualFrame>,
    decorations_restored: bool,
    captures: Vec<CaptureSpec>,
    capture_index: usize,
}

pub fn run(opts: PreviewOptions, icon: Option<window::Icon>) -> iced::Result {
    let compact = opts.scenario == PreviewScenario::Compact;
    let scale = if opts.scenario == PreviewScenario::LargeText {
        1.35
    } else {
        1.0
    };
    let size = transition::splash_window_size(None, scale, compact);
    let settings = transition::splash_window_settings(icon, size, false);

    let mut app = iced::application(
        move || PreviewApp::boot(opts.clone()),
        PreviewApp::update,
        PreviewApp::view,
    )
    .title(|_: &PreviewApp| "Palworld Server Manager — Startup Preview (Isolated)".to_string())
    .theme(|s: &PreviewApp| s.theme.iced_theme())
    .subscription(PreviewApp::subscription)
    .window(settings);

    for font_bytes in bundled_fonts() {
        app = app.font(font_bytes);
    }
    app.run()
}

impl PreviewApp {
    fn boot(opts: PreviewOptions) -> (Self, Task<PreviewMsg>) {
        let now = Instant::now();
        let sc = opts.scenario;
        let safe_mode = sc == PreviewScenario::SafeMode;
        let high_contrast = sc == PreviewScenario::HighContrast;
        let reduced_motion = sc == PreviewScenario::ReducedMotion;
        let reduced_transparency = sc == PreviewScenario::ReducedTransparency;
        let compact = sc == PreviewScenario::Compact;
        let text_scale = if sc == PreviewScenario::LargeText {
            1.35
        } else {
            1.0
        };

        let mode = if high_contrast {
            AppearanceMode::HighContrast
        } else if safe_mode || reduced_transparency {
            AppearanceMode::DarkOpaqueFallback
        } else {
            AppearanceMode::DarkGlass
        };
        let mut theme = ThemeConfig {
            mode,
            safe_mode,
            ..ThemeConfig::default()
        };
        theme.a11y.high_contrast = high_contrast;
        theme.a11y.reduced_motion = reduced_motion;
        theme.a11y.reduced_transparency = reduced_transparency;
        theme.a11y.text_scale = text_scale;

        let mut foundation = AppState::new(safe_mode);
        foundation.theme = theme;
        foundation.init_phase = InitPhase::Initializing;
        foundation.launch_context = LaunchContext::DevelopmentPreview;

        let failure = match sc {
            PreviewScenario::DatabaseLocked => Some(StartupFailure::new(
                StartupErrorKind::DatabaseLocked,
                StartupStage::OpeningDatabase,
                "Failed to enable WAL mode: database is locked",
                None,
                None,
                opts.locale,
            )),
            PreviewScenario::DatabaseCorrupt => Some(StartupFailure::new(
                StartupErrorKind::DatabaseCorrupt,
                StartupStage::OpeningDatabase,
                "file is not a database",
                None,
                None,
                opts.locale,
            )),
            PreviewScenario::PermissionDenied => Some(StartupFailure::new(
                StartupErrorKind::PermissionDenied,
                StartupStage::ResolvingPaths,
                "Permission denied (os error 13)",
                None,
                None,
                opts.locale,
            )),
            PreviewScenario::ServiceFailure => Some(StartupFailure::new(
                StartupErrorKind::ServiceInitFailed,
                StartupStage::InitializingServices,
                "Simulated isolated service failure (no production resources touched)",
                None,
                None,
                opts.locale,
            )),
            _ => None,
        };

        let pref = if reduced_motion {
            MotionPreference::Reduced
        } else {
            MotionPreference::Full
        };
        let anim = SplashAnimations::start_entrance(now, pref);
        let captures = if opts.capture_dir.is_some() {
            capture_specs()
        } else {
            Vec::new()
        };
        let is_capture = opts.capture_dir.is_some();

        let mut tasks = vec![window::latest().map(PreviewMsg::WindowId)];
        let skip_art = matches!(
            sc,
            PreviewScenario::MissingArtwork
                | PreviewScenario::SafeMode
                | PreviewScenario::HighContrast
        );
        if !skip_art {
            let delay_ms = if sc == PreviewScenario::DelayedArtwork {
                900
            } else {
                0
            };
            tasks.push(Task::perform(
                async move {
                    if delay_ms > 0 {
                        tokio::time::sleep(Duration::from_millis(delay_ms)).await;
                    }
                    tokio::task::spawn_blocking(cached_splash_artwork)
                        .await
                        .ok()
                        .flatten()
                },
                PreviewMsg::ArtworkReady,
            ));
        }

        if is_capture {
            tasks.push(Task::perform(
                async {
                    tokio::task::spawn_blocking(cached_blurred_backdrop)
                        .await
                        .ok()
                        .flatten()
                },
                PreviewMsg::BackdropReady,
            ));
            tasks.push(Task::perform(
                async { tokio::time::sleep(Duration::from_millis(900)).await },
                |_| PreviewMsg::CaptureStep,
            ));
        } else if failure.is_none() {
            let step_ms = match sc {
                PreviewScenario::Fast => 120,
                PreviewScenario::Slow => 950,
                _ => 420,
            };
            tasks.push(Task::perform(
                async move {
                    tokio::time::sleep(Duration::from_millis(step_ms)).await;
                    1usize
                },
                PreviewMsg::AdvanceStage,
            ));
        }

        let state = Self {
            opts: opts.clone(),
            theme,
            artwork: None,
            foundation,
            window_id: None,
            status_text: copy::stage_message(opts.locale, StartupStage::Preparing).to_string(),
            progress_target: None,
            is_slow: sc == PreviewScenario::Slow,
            compact,
            show_foundation: false,
            failure,
            details_expanded: false,
            diagnostics_copied: false,
            anim,
            frame_override: None,
            decorations_restored: false,
            captures,
            capture_index: 0,
        };
        (state, Task::batch(tasks))
    }

    fn subscription(&self) -> Subscription<PreviewMsg> {
        if self.frame_override.is_none() {
            self.anim.tick_subscription().map(PreviewMsg::AnimTick)
        } else {
            Subscription::none()
        }
    }

    fn update(&mut self, msg: PreviewMsg) -> Task<PreviewMsg> {
        let now = Instant::now();
        let pref = self.theme.motion_preference();
        match msg {
            PreviewMsg::WindowId(id) => {
                self.window_id = id;
                if let (Some(wid), true) = (id, self.failure.is_some()) {
                    let target = transition::recovery_window_size(
                        self.details_expanded,
                        self.theme.a11y.clamped_text_scale(),
                    );
                    return Task::batch([
                        window::set_min_size(wid, Some(target)),
                        window::set_max_size(wid, Some(target)),
                        window::resize(wid, target),
                    ]);
                }
            }
            PreviewMsg::ArtworkReady(h) => self.artwork = h,
            PreviewMsg::BackdropReady(h) => {
                self.foundation.theme.has_cached_backdrop = h.is_some();
                self.foundation.backdrop = h;
            }
            PreviewMsg::AnimTick(t) => self.anim.tick(t, pref),
            PreviewMsg::AdvanceStage(step) => {
                if self.failure.is_some() || self.opts.capture_dir.is_some() {
                    return Task::none();
                }
                let stage = match step {
                    1 => StartupStage::LoadingResources,
                    2 => StartupStage::OpeningDatabase,
                    3 => StartupStage::LoadingPreferences,
                    4 => StartupStage::InitializingServices,
                    5 => StartupStage::LoadingServerInventory,
                    _ => StartupStage::Ready,
                };
                self.status_text = copy::stage_message(self.opts.locale, stage).to_string();
                let target = if stage == StartupStage::LoadingResources {
                    None
                } else {
                    Some(stage.index() as f32 / StartupStage::TOTAL_WORK_STAGES as f32)
                };
                self.progress_target = target;
                self.anim.on_status_changed(now, pref);
                self.anim.set_progress_target(target, now, pref);

                if step >= 6 {
                    if self.opts.scenario == PreviewScenario::Cancel {
                        return self.exit_window();
                    }
                    self.show_foundation = true;
                    self.anim.release_all();
                    if let Some(wid) = self.window_id {
                        let sz = transition::main_window_size(None);
                        let mut batch = vec![
                            window::set_max_size(wid, None),
                            window::set_min_size(
                                wid,
                                Some(Size::new(
                                    transition::MAIN_MIN_WIDTH,
                                    transition::MAIN_MIN_HEIGHT,
                                )),
                            ),
                            window::set_resizable(wid, true),
                            window::resize(wid, sz),
                        ];
                        if !self.decorations_restored {
                            batch.push(window::toggle_decorations(wid));
                            self.decorations_restored = true;
                        }
                        return Task::batch(batch);
                    }
                } else {
                    let delay_ms = match self.opts.scenario {
                        PreviewScenario::Fast => 120,
                        PreviewScenario::Slow => 1100,
                        _ => 420,
                    };
                    return Task::perform(
                        async move {
                            tokio::time::sleep(Duration::from_millis(delay_ms)).await;
                            step + 1
                        },
                        PreviewMsg::AdvanceStage,
                    );
                }
            }
            PreviewMsg::Retry => {
                self.failure = None;
                self.diagnostics_copied = false;
                self.details_expanded = false;
                self.status_text =
                    copy::stage_message(self.opts.locale, StartupStage::OpeningDatabase)
                        .to_string();
                self.progress_target = Some(0.4);
                self.anim = SplashAnimations::start_entrance(now, pref);
                self.anim.set_progress_target(Some(0.4), now, pref);
                let mut tasks = vec![Task::perform(
                    async {
                        tokio::time::sleep(Duration::from_millis(450)).await;
                        4usize
                    },
                    PreviewMsg::AdvanceStage,
                )];
                if let Some(wid) = self.window_id {
                    let sz = transition::splash_window_size(
                        None,
                        self.theme.a11y.clamped_text_scale(),
                        self.compact,
                    );
                    tasks.push(window::set_min_size(wid, Some(sz)));
                    tasks.push(window::set_max_size(wid, Some(sz)));
                    tasks.push(window::resize(wid, sz));
                }
                return Task::batch(tasks);
            }
            PreviewMsg::ToggleDetails => {
                self.details_expanded = !self.details_expanded;
                if let Some(wid) = self.window_id {
                    let sz = transition::recovery_window_size(
                        self.details_expanded,
                        self.theme.a11y.clamped_text_scale(),
                    );
                    return Task::batch([
                        window::set_min_size(wid, Some(sz)),
                        window::set_max_size(wid, Some(sz)),
                        window::resize(wid, sz),
                    ]);
                }
            }
            PreviewMsg::CopyDiagnostics => {
                if let Some(ref f) = self.failure {
                    let report =
                        f.format_diagnostics(env!("CARGO_PKG_VERSION"), self.theme.safe_mode);
                    return clipboard::write(report).map(|()| PreviewMsg::DiagnosticsCopied);
                }
            }
            PreviewMsg::DiagnosticsCopied => self.diagnostics_copied = true,
            PreviewMsg::Exit => return self.exit_window(),
            PreviewMsg::CaptureStep => return self.prepare_capture(),
            PreviewMsg::CaptureFrame(shot) => return self.save_capture(shot),
        }
        Task::none()
    }

    fn prepare_capture(&mut self) -> Task<PreviewMsg> {
        let Some(spec) = self.captures.get(self.capture_index) else {
            return self.exit_window();
        };

        self.theme.mode = spec.mode;
        self.theme.safe_mode = spec.safe_mode;
        self.theme.a11y.high_contrast = spec.high_contrast;
        self.theme.a11y.reduced_motion = spec.reduced_motion;
        self.theme.a11y.reduced_transparency = spec.reduced_transparency;
        self.theme.a11y.text_scale = spec.text_scale;
        self.foundation.theme.mode = spec.mode;
        self.compact = spec.compact;
        self.show_foundation = spec.show_foundation;
        self.status_text = spec.status_text.to_string();
        self.progress_target = spec.progress_target;
        self.frame_override = Some(spec.frame);
        self.details_expanded = spec.details_expanded;
        self.is_slow = false;
        self.failure = spec.failure.map(|(kind, stage, msg)| {
            StartupFailure::new(kind, stage, msg, None, None, self.opts.locale)
        });

        let show_art = spec.show_artwork;
        let target = Size::new(spec.width, spec.height);
        let want_decorations = spec.show_foundation;

        let art_task = if show_art && self.artwork.is_none() {
            Task::perform(
                async {
                    tokio::task::spawn_blocking(cached_splash_artwork)
                        .await
                        .ok()
                        .flatten()
                },
                PreviewMsg::ArtworkReady,
            )
        } else {
            Task::none()
        };

        let mut tasks = vec![art_task];
        if let Some(wid) = self.window_id {
            tasks.push(window::set_max_size(wid, None));
            tasks.push(window::set_min_size(wid, Some(Size::new(400.0, 260.0))));
            tasks.push(window::set_resizable(wid, want_decorations));
            if want_decorations && !self.decorations_restored {
                tasks.push(window::toggle_decorations(wid));
                self.decorations_restored = true;
            }
            tasks.push(window::resize(wid, target));
            tasks.push(
                Task::perform(
                    async { tokio::time::sleep(Duration::from_millis(600)).await },
                    |_| (),
                )
                .then(move |_| window::screenshot(wid))
                .map(PreviewMsg::CaptureFrame),
            );
        }
        Task::batch(tasks)
    }

    fn save_capture(&mut self, shot: window::Screenshot) -> Task<PreviewMsg> {
        if let (Some(dir), Some(spec)) = (
            &self.opts.capture_dir,
            self.captures.get(self.capture_index),
        ) {
            let _ = std::fs::create_dir_all(dir);
            let out = dir.join(spec.filename);
            let rgba =
                ::image::RgbaImage::from_raw(shot.size.width, shot.size.height, shot.rgba.to_vec());
            if let Some(img) = rgba {
                if let Err(err) = img.save(&out) {
                    tracing::error!(path = %out.display(), error = %err, "Failed saving screenshot");
                } else {
                    tracing::info!(path = %out.display(), "Saved Phase 3 preview screenshot");
                }
            }
        }
        self.capture_index += 1;
        Task::done(PreviewMsg::CaptureStep)
    }

    fn exit_window(&self) -> Task<PreviewMsg> {
        if let Some(wid) = self.window_id {
            window::close(wid)
        } else {
            iced::exit()
        }
    }

    fn view(&self) -> Element<'_, PreviewMsg> {
        if self.show_foundation {
            // Note: foundation view produces Message; render compact summary via splash-free
            // synthetic foundation adapter using a zero-cost map from Message.
            return views::foundation::view(&self.foundation).map(|_| PreviewMsg::Exit);
        }

        if let Some(ref failure) = self.failure {
            return views::startup_error::view(
                views::startup_error::RecoveryViewModel {
                    theme: &self.theme,
                    failure,
                    locale: self.opts.locale,
                    app_version: env!("CARGO_PKG_VERSION"),
                    details_expanded: self.details_expanded,
                    diagnostics_copied: self.diagnostics_copied,
                    safe_mode: self.theme.safe_mode,
                    use_rounded_outer: cfg!(target_os = "windows"),
                },
                views::startup_error::RecoveryActions {
                    on_retry: PreviewMsg::Retry,
                    on_copy_diagnostics: PreviewMsg::CopyDiagnostics,
                    on_open_folder: PreviewMsg::Exit,
                    on_continue_safe_mode: PreviewMsg::Retry,
                    on_toggle_details: PreviewMsg::ToggleDetails,
                    on_exit: PreviewMsg::Exit,
                },
            );
        }

        let show_art = if let Some(spec) = self.captures.get(self.capture_index) {
            spec.show_artwork
        } else {
            !matches!(
                self.opts.scenario,
                PreviewScenario::MissingArtwork
                    | PreviewScenario::SafeMode
                    | PreviewScenario::HighContrast
            )
        };

        let frame = self.frame_override.unwrap_or_else(|| self.anim.frame());
        views::splash::view(
            views::splash::SplashViewModel {
                theme: &self.theme,
                artwork: if show_art {
                    self.artwork.as_ref()
                } else {
                    None
                },
                app_version: env!("CARGO_PKG_VERSION"),
                locale: if self.opts.capture_dir.is_some()
                    && self
                        .captures
                        .get(self.capture_index)
                        .is_some_and(|s| s.text_scale > 1.2)
                {
                    StartupLocale::De
                } else {
                    self.opts.locale
                },
                status_message: &self.status_text,
                progress_target: self.progress_target,
                frame,
                safe_mode: self.theme.safe_mode,
                is_preview: self.opts.capture_dir.is_none(),
                is_slow: self.is_slow,
                compact: self.compact,
                use_rounded_outer: cfg!(target_os = "windows"),
            },
            PreviewMsg::Exit,
            None,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_preview_scenarios_and_has_15_required_screenshots() {
        let opts = PreviewOptions::from_args(&[
            "psm".into(),
            "--startup-preview".into(),
            "--scenario".into(),
            "database-locked".into(),
            "--locale".into(),
            "de".into(),
        ]);
        assert_eq!(opts.scenario, PreviewScenario::DatabaseLocked);
        assert_eq!(opts.locale, StartupLocale::De);
        assert_eq!(capture_specs().len(), 15);
    }
}
