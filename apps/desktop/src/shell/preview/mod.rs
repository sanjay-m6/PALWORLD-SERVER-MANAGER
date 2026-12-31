//! Isolated Phase 4 shell preview (`--features shell-preview -- --shell-preview`).
//!
//! Uses synthetic in-memory fixtures ONLY. Never opens `palworld_manager.db`, never
//! constructs `ServiceHub`, never spawns servers, and never modifies user preferences.

pub mod specs;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use iced::widget::image;
use iced::{window, Element, Size, Subscription, Task};
use psm_platform::tray::TrayStatus;
use psm_platform::PlatformCapabilities;
use psm_theme::AppearanceMode;
use psm_ui::assets::{bundled_fonts, cached_blurred_backdrop};

use crate::message::Message;
use crate::navigation::Route;
use crate::shell::notifications::{NotificationCategory, NotificationSeverity};
use crate::shell::preview::specs::{
    capture_specs, presentation_for, sample_servers, CaptureSpec, NotificationsFixture,
    ServersFixture, ShellPreviewScenario,
};
use crate::shell::{update, BackgroundPolicy, OverlayKind, ShellMessage, ShellState};
use crate::startup::LaunchContext;
use crate::state::{AppState, DatabaseStatus, InitPhase};
use crate::views;

#[derive(Debug, Clone)]
pub struct ShellPreviewOptions {
    pub scenario: ShellPreviewScenario,
    pub capture_dir: Option<PathBuf>,
}

impl ShellPreviewOptions {
    pub fn from_args(args: &[String]) -> Self {
        let scenario = args
            .iter()
            .position(|a| a == "--scenario")
            .and_then(|i| args.get(i + 1))
            .map(|s| ShellPreviewScenario::from_name(s))
            .unwrap_or_default();
        let capture_dir = args
            .iter()
            .position(|a| a == "--capture-screenshots")
            .and_then(|i| args.get(i + 1))
            .map(PathBuf::from);
        Self {
            scenario,
            capture_dir,
        }
    }
}

pub fn run(opts: ShellPreviewOptions, icon: Option<window::Icon>) -> iced::Result {
    let settings = window::Settings {
        size: Size::new(1400.0, 900.0),
        min_size: Some(Size::new(1024.0, 640.0)),
        position: window::Position::Centered,
        decorations: false,
        resizable: true,
        exit_on_close_request: false,
        icon,
        ..window::Settings::default()
    };

    let mut app = iced::application(
        move || ShellPreviewApp::boot(opts.clone()),
        ShellPreviewApp::update,
        ShellPreviewApp::view,
    )
    .title(|_: &ShellPreviewApp| "Palworld Server Manager — Shell Preview".to_string())
    .theme(|a: &ShellPreviewApp| a.state.theme.iced_theme())
    .subscription(ShellPreviewApp::subscription)
    .window(settings);

    for font_bytes in bundled_fonts() {
        app = app.font(font_bytes);
    }
    app.run()
}

#[derive(Debug, Clone)]
enum PreviewMsg {
    WindowId(Option<window::Id>),
    BackdropReady(Option<image::Handle>),
    App(Box<Message>),
    CaptureStep,
    CaptureFrame(window::Screenshot),
}

struct ShellPreviewApp {
    opts: ShellPreviewOptions,
    state: AppState,
    window_id: Option<window::Id>,
    backdrop_cache: Option<image::Handle>,
    backdrop_loaded: bool,
    captures: Vec<CaptureSpec>,
    capture_idx: usize,
}

impl ShellPreviewApp {
    fn boot(opts: ShellPreviewOptions) -> (Self, Task<PreviewMsg>) {
        let mut state = build_isolated_state(opts.scenario);
        state.shell.capabilities = PlatformCapabilities::detect();
        let captures = if opts.capture_dir.is_some() {
            capture_specs()
        } else {
            Vec::new()
        };

        let tasks = vec![
            window::latest().map(PreviewMsg::WindowId),
            Task::perform(
                async {
                    tokio::task::spawn_blocking(cached_blurred_backdrop)
                        .await
                        .ok()
                        .flatten()
                },
                PreviewMsg::BackdropReady,
            ),
        ];

        (
            Self {
                opts,
                state,
                window_id: None,
                backdrop_cache: None,
                backdrop_loaded: false,
                captures,
                capture_idx: 0,
            },
            Task::batch(tasks),
        )
    }

    fn subscription(&self) -> Subscription<PreviewMsg> {
        let anim = self
            .state
            .shell
            .animations
            .tick_subscription()
            .map(|t| PreviewMsg::App(Box::new(Message::Shell(ShellMessage::AnimTick(t)))));
        let win = window::events().map(|(_, ev)| {
            PreviewMsg::App(Box::new(Message::Shell(ShellMessage::WindowEvent(ev))))
        });
        Subscription::batch([anim, win])
    }

    fn update(&mut self, msg: PreviewMsg) -> Task<PreviewMsg> {
        let now = Instant::now();
        match msg {
            PreviewMsg::WindowId(id) => {
                self.window_id = id;
                if self.opts.capture_dir.is_some() && self.backdrop_loaded {
                    return Task::done(PreviewMsg::CaptureStep);
                }
            }
            PreviewMsg::BackdropReady(handle) => {
                self.backdrop_loaded = true;
                self.backdrop_cache = handle.clone();
                if self.state.shell.background_policy != BackgroundPolicy::SafeFallback
                    && self.state.theme.effective_mode().is_glass()
                {
                    self.state.theme.has_cached_backdrop = handle.is_some();
                    self.state.backdrop = handle;
                }
                if self.opts.capture_dir.is_some()
                    && self.window_id.is_some()
                    && self.capture_idx == 0
                {
                    return Task::done(PreviewMsg::CaptureStep);
                }
            }
            PreviewMsg::App(inner) => {
                if let Message::Shell(shell_msg) = *inner {
                    let (task, outcome) = update::handle_shell_message(
                        &mut self.state,
                        self.window_id,
                        shell_msg,
                        now,
                    );
                    if outcome == update::ShellOutcome::RequestExit {
                        return self.exit_window();
                    }
                    return task.map(|m| PreviewMsg::App(Box::new(m)));
                }
            }
            PreviewMsg::CaptureStep => return self.prepare_capture(now),
            PreviewMsg::CaptureFrame(shot) => return self.save_capture(shot),
        }
        Task::none()
    }

    fn prepare_capture(&mut self, now: Instant) -> Task<PreviewMsg> {
        let Some(spec) = self.captures.get(self.capture_idx) else {
            return self.exit_window();
        };

        self.state.safe_mode = spec.safe_mode;
        self.state.theme.mode = spec.mode;
        self.state.theme.safe_mode = spec.safe_mode;
        self.state.theme.a11y.high_contrast = spec.high_contrast;
        self.state.theme.a11y.reduced_motion = spec.reduced_motion;
        self.state.theme.a11y.reduced_transparency = spec.reduced_transparency;
        self.state.theme.a11y.text_scale = spec.text_scale;
        self.state.theme.has_cached_backdrop = spec.show_backdrop && self.backdrop_cache.is_some();
        self.state.backdrop = if spec.show_backdrop {
            self.backdrop_cache.clone()
        } else {
            None
        };

        self.state.db_status = DatabaseStatus {
            connected: spec.db_connected,
            path: Some(PathBuf::from("PREVIEW-ISOLATED (no database opened)")),
            journal_mode: Some("wal".to_string()),
            foreign_keys_enabled: spec.db_connected,
            last_init_ms: Some(28),
        };
        self.state.init_phase = if spec.db_connected {
            InitPhase::Ready
        } else {
            InitPhase::Failed("Preview: simulated disconnected database".to_string())
        };
        self.state.servers = sample_servers(spec.servers_mode);

        let caps = if spec.native_decorations_fallback {
            PlatformCapabilities::native_fallback("Preview: native decoration fallback")
        } else {
            PlatformCapabilities::detect()
        };
        self.state.shell = ShellState::new(spec.safe_mode, spec.native_decorations_fallback);
        self.state.shell.capabilities = caps;
        self.state.shell.background_policy = spec.bg_policy;
        self.state.shell.tray_status = spec.tray_status.clone();
        self.state.shell.window_presentation = presentation_for(spec.maximized);
        self.state.shell.window_focused = spec.focused;
        self.state.shell.sidebar.user_collapsed = spec.sidebar_collapsed;
        self.state.shell.active_job_summary = spec
            .show_active_job
            .then(|| "Background scan active".to_string());
        self.state
            .shell
            .history
            .replace(spec.route, &self.state.servers);
        self.state.shell.update_viewport(
            Size::new(spec.width, spec.height),
            now,
            &self.state.theme,
        );
        let eff_collapsed = self
            .state
            .shell
            .sidebar
            .effective_collapsed(self.state.shell.breakpoint);
        let target_w = self
            .state
            .shell
            .sidebar
            .target_width(self.state.shell.breakpoint);
        self.state.shell.animations =
            crate::shell::state::ShellAnimations::new(target_w, eff_collapsed);

        self.state.shell.active_overlay = spec.overlay;
        self.state.shell.animations.animate_overlay(
            spec.overlay,
            now,
            psm_theme::MotionPreference::Reduced,
            1.0,
        );
        if spec.overlay == OverlayKind::CommandPalette {
            self.state.shell.palette.query = spec.query.to_string();
            self.state.shell.palette.refresh(&self.state.servers);
        }

        populate_notifications(&mut self.state, spec.notifications_mode, spec.show_toast);

        if spec.is_startup_preview_note {
            self.state.shell.notice = Some(crate::shell::state::ShellNotice {
                message: "Single-window handoff preview (isolated synthetic data).".to_string(),
                is_warning: false,
            });
        }

        if let Some(wid) = self.window_id {
            let target = Size::new(spec.width, spec.height);
            return Task::batch([
                window::set_min_size(wid, Some(Size::new(1024.0, 640.0))),
                window::resize(wid, target),
                Task::perform(
                    async { tokio::time::sleep(Duration::from_millis(450)).await },
                    |_| (),
                )
                .then(move |_| window::screenshot(wid))
                .map(PreviewMsg::CaptureFrame),
            ]);
        }
        Task::none()
    }

    fn save_capture(&mut self, shot: window::Screenshot) -> Task<PreviewMsg> {
        if let (Some(dir), Some(spec)) =
            (&self.opts.capture_dir, self.captures.get(self.capture_idx))
        {
            let _ = std::fs::create_dir_all(dir);
            let out = dir.join(spec.filename);
            if let Some(img) =
                ::image::RgbaImage::from_raw(shot.size.width, shot.size.height, shot.rgba.to_vec())
            {
                if let Err(err) = img.save(&out) {
                    tracing::error!(path = %out.display(), error = %err, "Failed saving screenshot");
                } else {
                    tracing::info!(path = %out.display(), "Saved Phase 4 preview screenshot");
                }
            }
        }
        self.capture_idx += 1;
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
        views::shell::view(&self.state).map(|m| PreviewMsg::App(Box::new(m)))
    }
}

fn build_isolated_state(scenario: ShellPreviewScenario) -> AppState {
    let safe_mode = scenario == ShellPreviewScenario::SafeMode;
    let mut state = AppState::new(safe_mode);
    state.launch_context = LaunchContext::DevelopmentPreview;
    state.init_phase = if scenario == ShellPreviewScenario::DisconnectedDb {
        InitPhase::Failed("Preview: database unavailable".to_string())
    } else {
        InitPhase::Ready
    };
    state.db_status = DatabaseStatus {
        connected: scenario != ShellPreviewScenario::DisconnectedDb,
        path: Some(PathBuf::from("PREVIEW-ISOLATED (no database opened)")),
        journal_mode: Some("wal".to_string()),
        foreign_keys_enabled: scenario != ShellPreviewScenario::DisconnectedDb,
        last_init_ms: Some(28),
    };
    state.servers = sample_servers(match scenario {
        ShellPreviewScenario::EmptyInventory => ServersFixture::Empty,
        ShellPreviewScenario::LongServerNames => ServersFixture::LongNames,
        _ => ServersFixture::Sample,
    });
    state.shell.tray_status = if safe_mode {
        TrayStatus::DisabledSafeMode
    } else if scenario == ShellPreviewScenario::TrayUnavailable {
        TrayStatus::Unavailable("Preview: tray unavailable".to_string())
    } else {
        TrayStatus::Available
    };

    match scenario {
        ShellPreviewScenario::CollapsedSidebar => state.shell.sidebar.user_collapsed = true,
        ShellPreviewScenario::CompactLayout => {
            state
                .shell
                .update_viewport(Size::new(1024.0, 640.0), Instant::now(), &state.theme);
        }
        ShellPreviewScenario::WideLayout => {
            state
                .shell
                .update_viewport(Size::new(1600.0, 900.0), Instant::now(), &state.theme);
        }
        ShellPreviewScenario::CommandPalette => {
            state.shell.active_overlay = OverlayKind::CommandPalette;
            state.shell.palette.refresh(&state.servers);
        }
        ShellPreviewScenario::SearchResults => {
            state.shell.active_overlay = OverlayKind::CommandPalette;
            state.shell.palette.query = "ser".to_string();
            state.shell.palette.refresh(&state.servers);
        }
        ShellPreviewScenario::EmptySearchResults => {
            state.shell.active_overlay = OverlayKind::CommandPalette;
            state.shell.palette.query = "zzzznotfound".to_string();
            state.shell.palette.refresh(&state.servers);
        }
        ShellPreviewScenario::NotificationCenter => {
            state.shell.active_overlay = OverlayKind::NotificationCenter;
            populate_notifications(&mut state, NotificationsFixture::Mixed, false);
        }
        ShellPreviewScenario::CriticalNotification => {
            state.shell.active_overlay = OverlayKind::NotificationCenter;
            populate_notifications(&mut state, NotificationsFixture::Critical, false);
        }
        ShellPreviewScenario::HighContrast => {
            state.theme.mode = AppearanceMode::HighContrast;
            state.theme.a11y.high_contrast = true;
        }
        ShellPreviewScenario::LightTheme => {
            state.theme.mode = AppearanceMode::LightGlass;
        }
        ShellPreviewScenario::OpaqueFallback => {
            state.theme.mode = AppearanceMode::DarkOpaqueFallback;
            state.theme.a11y.reduced_transparency = true;
            state.shell.background_policy = BackgroundPolicy::SafeFallback;
        }
        ShellPreviewScenario::LargeText => state.theme.a11y.text_scale = 1.3,
        ShellPreviewScenario::ReducedMotion => state.theme.a11y.reduced_motion = true,
        ShellPreviewScenario::MissingArtwork => {
            state.shell.background_policy = BackgroundPolicy::Solid;
        }
        ShellPreviewScenario::UnsupportedFrameless => {
            state.shell.capabilities = PlatformCapabilities::native_fallback("Preview fallback");
        }
        _ => {}
    }

    let eff = state
        .shell
        .sidebar
        .effective_collapsed(state.shell.breakpoint);
    let w = state.shell.sidebar.target_width(state.shell.breakpoint);
    state.shell.animations = crate::shell::state::ShellAnimations::new(w, eff);
    state
}

fn populate_notifications(state: &mut AppState, mode: NotificationsFixture, show_toast: bool) {
    match mode {
        NotificationsFixture::None => {}
        NotificationsFixture::Mixed => {
            state.shell.notifications.push(
                NotificationSeverity::Success,
                NotificationCategory::Backup,
                "Backup completed",
                "Snapshot saved for Alpha Survival (preview fixture).",
                Some(Route::Backups),
                Some(1),
                Some("preview-bak".into()),
                false,
            );
            state.shell.notifications.push(
                NotificationSeverity::Info,
                NotificationCategory::Application,
                "Shell preview active",
                "Synthetic data isolated from production SQLite.",
                Some(Route::About),
                None,
                Some("preview-info".into()),
                false,
            );
            state.shell.notifications.push(
                NotificationSeverity::Warning,
                NotificationCategory::Scheduler,
                "Maintenance warning",
                "Scheduled task skipped during preview fixture mode.",
                Some(Route::Scheduler),
                Some(2),
                Some("preview-warn".into()),
                false,
            );
        }
        NotificationsFixture::Critical => {
            state.shell.notifications.push(
                NotificationSeverity::Error,
                NotificationCategory::Server,
                "Crash loop detected",
                "Alpha Survival exited unexpectedly (preview fixture).",
                Some(Route::Servers),
                Some(1),
                Some("preview-crit".into()),
                true,
            );
            state.shell.notifications.push(
                NotificationSeverity::Info,
                NotificationCategory::Backup,
                "Backup completed",
                "Routine snapshot saved (preview fixture).",
                Some(Route::Backups),
                Some(1),
                Some("preview-ok".into()),
                false,
            );
        }
    }

    if show_toast {
        state.shell.toasts.push(
            psm_theme::component_styles::notification::FeedbackTone::Success,
            "Snapshot Saved",
            "Backup archive verified (preview fixture).",
        );
        state.shell.toasts.push(
            psm_theme::component_styles::notification::FeedbackTone::Warning,
            "Tray Unavailable",
            "Window close exits cleanly instead of hiding.",
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_shell_preview_options_and_defines_24_captures() {
        let opts = ShellPreviewOptions::from_args(&[
            "psm".into(),
            "--shell-preview".into(),
            "--scenario".into(),
            "command-palette".into(),
        ]);
        assert_eq!(opts.scenario, ShellPreviewScenario::CommandPalette);
        assert_eq!(capture_specs().len(), 24);
    }
}
