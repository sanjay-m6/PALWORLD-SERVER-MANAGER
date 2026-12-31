//! Isolated Phase 7 Installation Manager preview
//! (`--features installation-preview -- --installation-preview [--scenario <name>] [--capture-screenshots docs/screenshots/phase-07]`).
//!
//! Uses synthetic in-memory fixtures ONLY. Zero real SteamCMD downloads, zero network calls,
//! zero production database access, zero real server modifications.

pub mod specs;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use iced::widget::image;
use iced::{window, Element, Size, Subscription, Task};
use psm_core::models::{InstallStage, InstallState};
use psm_platform::tray::TrayStatus;
use psm_platform::PlatformCapabilities;
use psm_ui::assets::{bundled_fonts, cached_blurred_backdrop};

use crate::installations::preview::specs::{
    build_fixture, capture_specs, FixtureKind, InstallCaptureSpec, InstallScenario,
};
use crate::message::Message;
use crate::navigation::Route;
use crate::shell::{BackgroundPolicy, ShellMessage, ShellState};
use crate::startup::LaunchContext;
use crate::state::{AppState, DatabaseStatus, InitPhase};
use crate::views;

#[derive(Debug, Clone)]
pub struct InstallationPreviewOptions {
    pub scenario: InstallScenario,
    pub capture_dir: Option<PathBuf>,
}

impl InstallationPreviewOptions {
    pub fn from_args(args: &[String]) -> Self {
        let scenario = args
            .iter()
            .position(|a| a == "--scenario")
            .and_then(|i| args.get(i + 1))
            .map(|s| InstallScenario::from_name(s))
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

pub fn run(opts: InstallationPreviewOptions, icon: Option<window::Icon>) -> iced::Result {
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
        move || InstallationPreviewApp::boot(opts.clone()),
        InstallationPreviewApp::update,
        InstallationPreviewApp::view,
    )
    .title(|_: &InstallationPreviewApp| {
        "Palworld Server Manager — Installation Preview".to_string()
    })
    .theme(|a: &InstallationPreviewApp| a.state.theme.iced_theme())
    .subscription(InstallationPreviewApp::subscription)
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
    QueueScreenshot(usize, window::Id),
    CaptureFrame(window::Screenshot),
}

struct InstallationPreviewApp {
    opts: InstallationPreviewOptions,
    state: AppState,
    window_id: Option<window::Id>,
    backdrop_cache: Option<image::Handle>,
    backdrop_loaded: bool,
    captures: Vec<InstallCaptureSpec>,
    capture_idx: usize,
}

impl InstallationPreviewApp {
    fn boot(opts: InstallationPreviewOptions) -> (Self, Task<PreviewMsg>) {
        let now = Instant::now();
        let kind = match opts.scenario {
            InstallScenario::Overview => FixtureKind::Overview,
            InstallScenario::Downloading => FixtureKind::Downloading,
            InstallScenario::HighVolumeConsole => FixtureKind::ConsoleExpanded,
            InstallScenario::InterruptedRecovery => FixtureKind::InterruptedRecovery,
            InstallScenario::Queue => FixtureKind::Queue,
            InstallScenario::SteamCmdMissing => FixtureKind::SteamCmdMissing,
            InstallScenario::Compact => FixtureKind::Compact,
            InstallScenario::Light => FixtureKind::LightTheme,
            InstallScenario::HighContrast => FixtureKind::HighContrast,
            InstallScenario::SafeMode => FixtureKind::SafeMode,
        };
        let (inst, servers) = build_fixture(kind);
        let mut state = AppState::new(kind == FixtureKind::SafeMode);
        state.launch_context = LaunchContext::DevelopmentPreview;
        state.init_phase = InitPhase::Ready;
        state.db_status = DatabaseStatus {
            connected: true,
            path: Some(PathBuf::from("PREVIEW-ISOLATED (no database opened)")),
            journal_mode: Some("wal".to_string()),
            foreign_keys_enabled: true,
            last_init_ms: Some(16),
        };
        state.servers = servers;
        state.installations = inst;
        state.shell = ShellState::new(kind == FixtureKind::SafeMode, false);
        state.shell.capabilities = PlatformCapabilities::detect();
        state.shell.tray_status = TrayStatus::Available;
        state
            .shell
            .history
            .replace(Route::Installations, &state.servers);
        state
            .shell
            .update_viewport(Size::new(1400.0, 900.0), now, &state.theme);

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
                if self.state.theme.effective_mode().is_glass() {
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
            PreviewMsg::App(inner) => match *inner {
                Message::Shell(shell_msg) => {
                    let (task, outcome) = crate::shell::update::handle_shell_message(
                        &mut self.state,
                        self.window_id,
                        shell_msg,
                        now,
                    );
                    if outcome == crate::shell::update::ShellOutcome::RequestExit {
                        return self.exit_window();
                    }
                    return task.map(|m| PreviewMsg::App(Box::new(m)));
                }
                Message::Installations(inst_msg) => {
                    let (task, _) = crate::installations::update::handle_installations_message(
                        &mut self.state,
                        inst_msg,
                        now,
                    );
                    return task.map(|m| PreviewMsg::App(Box::new(m)));
                }
                Message::Dashboard(dash_msg) => {
                    return crate::dashboard::update::handle_dashboard_message(
                        &mut self.state,
                        dash_msg,
                        now,
                    )
                    .map(|m| PreviewMsg::App(Box::new(m)));
                }
                _ => {}
            },
            PreviewMsg::CaptureStep => return self.prepare_capture(now),
            PreviewMsg::QueueScreenshot(idx, wid) => {
                if idx == self.capture_idx {
                    return Task::perform(
                        async { tokio::time::sleep(Duration::from_millis(550)).await },
                        |_| (),
                    )
                    .then(move |_| window::screenshot(wid))
                    .map(PreviewMsg::CaptureFrame);
                }
            }
            PreviewMsg::CaptureFrame(shot) => return self.save_capture(shot),
        }
        Task::none()
    }

    fn prepare_capture(&mut self, now: Instant) -> Task<PreviewMsg> {
        let Some(spec) = self.captures.get(self.capture_idx) else {
            return self.exit_window();
        };

        let safe = spec.fixture == FixtureKind::SafeMode;
        self.state.safe_mode = safe;
        self.state.theme.safe_mode = safe;
        self.state.theme.mode = spec.mode;
        self.state.theme.a11y.high_contrast = spec.high_contrast;
        self.state.theme.a11y.text_scale = spec.text_scale;
        let show_bg = spec.mode.is_glass() && !spec.high_contrast && !safe;
        self.state.theme.has_cached_backdrop = show_bg && self.backdrop_cache.is_some();
        self.state.backdrop = if show_bg {
            self.backdrop_cache.clone()
        } else {
            None
        };

        let (inst, servers) = build_fixture(spec.fixture);
        self.state.servers = servers;
        self.state.installations = inst;
        self.state.dashboard = crate::dashboard::DashboardState::default();
        self.state.dashboard.prefs.show_charts = false;
        if spec.fixture == FixtureKind::DashboardProgress {
            self.state.dashboard.active_installs.insert(
                1,
                InstallState {
                    server_id: 1,
                    is_installing: true,
                    stage: InstallStage::Downloading,
                    progress: 54.0,
                    status: "Downloading server files…".to_string(),
                    bytes_downloaded: 2_320_000_000,
                    bytes_total: 4_300_000_000,
                    speed_bps: 42_500_000.0,
                    avg_speed_bps: 38_100_000.0,
                    peak_speed_bps: 51_000_000.0,
                    disk_write_speed_bps: 0.0,
                    disk_read_speed_bps: 0.0,
                    eta_seconds: Some(46),
                    cdn_server: String::new(),
                    log: String::new(),
                    elapsed_seconds: 61,
                },
            );
        }

        self.state.shell = ShellState::new(safe, false);
        self.state.shell.capabilities = PlatformCapabilities::detect();
        self.state.shell.tray_status = TrayStatus::Available;
        self.state.shell.background_policy = if show_bg {
            BackgroundPolicy::Artwork
        } else {
            BackgroundPolicy::Solid
        };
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

        if let Some(wid) = self.window_id {
            let target = Size::new(spec.width, spec.height);
            let idx = self.capture_idx;
            return Task::batch([
                window::set_min_size(wid, Some(Size::new(1024.0, 640.0))),
                window::resize(wid, target),
                Task::perform(
                    async move {
                        tokio::time::sleep(Duration::from_millis(200)).await;
                        (idx, wid)
                    },
                    |(i, w)| PreviewMsg::QueueScreenshot(i, w),
                ),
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
                    tracing::info!(path = %out.display(), "Saved Phase 7 preview screenshot");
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installation_preview_defines_all_35_captures() {
        let specs = capture_specs();
        assert_eq!(specs.len(), 35);
        assert_eq!(specs[0].filename, "01-installations-overview.png");
        assert_eq!(specs[34].filename, "35-safe-mode.png");
        assert_eq!(
            InstallationPreviewOptions::from_args(&[
                "psm".into(),
                "--installation-preview".into(),
                "--scenario".into(),
                "interrupted-recovery".into(),
            ])
            .scenario,
            InstallScenario::InterruptedRecovery
        );
    }
}
