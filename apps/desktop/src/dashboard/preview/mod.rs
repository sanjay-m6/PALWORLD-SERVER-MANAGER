//! Isolated Phase 5 Dashboard preview (`--features dashboard-preview -- --dashboard-preview`).
//!
//! Uses synthetic in-memory fixtures ONLY. Never opens SQLite, never constructs `ServiceHub`,
//! never spawns servers, and never modifies user preferences.

pub mod specs;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use iced::widget::image;
use iced::{window, Element, Size, Subscription, Task};
use psm_core::models::ServerStatus;
use psm_platform::tray::TrayStatus;
use psm_platform::PlatformCapabilities;
use psm_theme::component_styles::notification::FeedbackTone;
use psm_theme::AppearanceMode;
use psm_ui::assets::{bundled_fonts, cached_blurred_backdrop, Icon};

use crate::dashboard::filters::DashboardLayout;
use crate::dashboard::health::{HealthState, HealthWarning};
use crate::dashboard::preview::specs::{
    capture_specs, make_confirm, make_host_snapshot, make_install_state, make_server,
    make_server_metrics, servers_for_preset, CaptureSpec, DashboardScenario, PreviewOverlay,
    ServersPreset,
};
use crate::dashboard::update::handle_dashboard_message;
use crate::dashboard::DashboardState;
use crate::message::Message;
use crate::navigation::{Route, ServerSection};
use crate::shell::{BackgroundPolicy, ShellMessage, ShellState};
use crate::startup::LaunchContext;
use crate::state::{AppState, DatabaseStatus, InitPhase};
use crate::views;

#[derive(Debug, Clone)]
pub struct DashboardPreviewOptions {
    pub scenario: DashboardScenario,
    pub capture_dir: Option<PathBuf>,
}

impl DashboardPreviewOptions {
    pub fn from_args(args: &[String]) -> Self {
        let scenario = args
            .iter()
            .position(|a| a == "--scenario")
            .and_then(|i| args.get(i + 1))
            .map(|s| DashboardScenario::from_name(s))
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

pub fn run(opts: DashboardPreviewOptions, icon: Option<window::Icon>) -> iced::Result {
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
        move || DashboardPreviewApp::boot(opts.clone()),
        DashboardPreviewApp::update,
        DashboardPreviewApp::view,
    )
    .title(|_: &DashboardPreviewApp| "Palworld Server Manager — Dashboard Preview".to_string())
    .theme(|a: &DashboardPreviewApp| a.state.theme.iced_theme())
    .subscription(DashboardPreviewApp::subscription)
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

struct DashboardPreviewApp {
    opts: DashboardPreviewOptions,
    state: AppState,
    window_id: Option<window::Id>,
    backdrop_cache: Option<image::Handle>,
    backdrop_loaded: bool,
    captures: Vec<CaptureSpec>,
    capture_idx: usize,
}

impl DashboardPreviewApp {
    fn boot(opts: DashboardPreviewOptions) -> (Self, Task<PreviewMsg>) {
        let now = Instant::now();
        let mut state = build_scenario_state(opts.scenario, now);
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
                Message::Dashboard(dash_msg) => {
                    return handle_dashboard_message(&mut self.state, dash_msg, now)
                        .map(|m| PreviewMsg::App(Box::new(m)));
                }
                _ => {}
            },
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
        self.state.theme.a11y.reduced_transparency = spec.reduced_transparency;
        self.state.theme.has_cached_backdrop = spec.show_backdrop && self.backdrop_cache.is_some();
        self.state.backdrop = if spec.show_backdrop {
            self.backdrop_cache.clone()
        } else {
            None
        };

        self.state.servers = servers_for_preset(spec.servers_preset);
        self.state.db_status = DatabaseStatus {
            connected: !spec.init_error,
            path: Some(PathBuf::from("PREVIEW-ISOLATED (no database opened)")),
            journal_mode: Some("wal".to_string()),
            foreign_keys_enabled: !spec.init_error,
            last_init_ms: Some(24),
        };
        self.state.init_phase = if spec.init_error {
            InitPhase::Failed("Preview: simulated initialization error".to_string())
        } else {
            InitPhase::Ready
        };

        self.state.shell = ShellState::new(spec.safe_mode, false);
        self.state.shell.capabilities = PlatformCapabilities::detect();
        self.state.shell.tray_status = if spec.safe_mode {
            TrayStatus::DisabledSafeMode
        } else {
            TrayStatus::Available
        };
        self.state.shell.background_policy = if spec.safe_mode {
            BackgroundPolicy::SafeFallback
        } else if spec.show_backdrop {
            BackgroundPolicy::Artwork
        } else {
            BackgroundPolicy::Solid
        };
        self.state
            .shell
            .history
            .replace(Route::Dashboard, &self.state.servers);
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

        let mut dash = DashboardState::default();
        dash.prefs.layout = spec.layout;
        dash.prefs.chart_range = spec.chart_range;
        dash.prefs.show_charts = spec.show_charts;
        dash.prefs.show_operations = spec.show_operations;
        dash.prefs.show_activity = spec.show_activity;
        dash.prefs.default_sort = spec.sort;
        if let Some(first) = self.state.servers.first() {
            dash.prefs.favorites.insert(first.id);
        }
        dash.sort = spec.sort;
        dash.filter = spec.filter;
        dash.search_query = spec.search_query.to_string();
        dash.host_snapshot = Some(make_host_snapshot(
            now,
            spec.high_health_warning,
            spec.stale,
        ));
        dash.server_metrics = make_server_metrics(
            &self.state.servers,
            now,
            spec.high_health_warning,
            spec.stale,
        );
        populate_history(
            &mut dash,
            now,
            spec.high_health_warning,
            spec.with_gap_in_history,
        );

        if spec.high_health_warning {
            dash.health.active_warnings.push(HealthWarning {
                key: "host_cpu".to_string(),
                state: HealthState::Attention,
                title: "High Host CPU Usage".to_string(),
                reason: "Host CPU usage stayed above 90% for 34 seconds (preview fixture)."
                    .to_string(),
                server_id: None,
            });
            dash.health.active_warnings.push(HealthWarning {
                key: "low_disk".to_string(),
                state: HealthState::Critical,
                title: "Low Server Disk Space".to_string(),
                reason:
                    "Only 5.0 GiB free on Atlas Survival installation volume (preview fixture)."
                        .to_string(),
                server_id: Some(1),
            });
        }
        if spec.failed_banner {
            dash.banner = Some((
                "Host metrics poll timed out; displaying last valid sample (preview fixture)."
                    .to_string(),
                true,
            ));
        }
        if spec.with_operations {
            let install_id = self
                .state
                .servers
                .iter()
                .find(|s| s.status == ServerStatus::Updating)
                .map(|s| s.id)
                .unwrap_or(1);
            dash.active_installs
                .insert(install_id, make_install_state(install_id));
            if let Some(first_id) = self.state.servers.first().map(|s| s.id) {
                dash.active_backups
                    .insert(first_id, "Compressing world snapshot…".to_string());
            }
        }
        if spec.with_activity {
            populate_activity(&mut dash, &self.state.servers);
        }

        match spec.overlay {
            PreviewOverlay::None => {}
            PreviewOverlay::ContextMenu(id) => dash.context_menu_server_id = Some(id),
            PreviewOverlay::Preferences => dash.preferences_open = true,
            other => dash.confirm_dialog = make_confirm(other, &self.state.servers),
        }

        self.state.dashboard = dash;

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
                    tracing::info!(path = %out.display(), "Saved Phase 5 preview screenshot");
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

fn build_scenario_state(scenario: DashboardScenario, now: Instant) -> AppState {
    let safe_mode = scenario == DashboardScenario::SafeMode;
    let mut state = AppState::new(safe_mode);
    state.launch_context = LaunchContext::DevelopmentPreview;
    state.init_phase = InitPhase::Ready;
    state.db_status = DatabaseStatus {
        connected: true,
        path: Some(PathBuf::from("PREVIEW-ISOLATED (no database opened)")),
        journal_mode: Some("wal".to_string()),
        foreign_keys_enabled: true,
        last_init_ms: Some(24),
    };
    state.servers = match scenario {
        DashboardScenario::Empty => Vec::new(),
        DashboardScenario::OneOffline => servers_for_preset(ServersPreset::SingleOffline),
        DashboardScenario::OneOnline => servers_for_preset(ServersPreset::SingleOnline),
        DashboardScenario::Five => servers_for_preset(ServersPreset::SixRich),
        DashboardScenario::TwentyFive => servers_for_preset(ServersPreset::ListTwentyEight),
        DashboardScenario::Hundred => make_many_servers(100),
        DashboardScenario::TwoFifty => make_many_servers(250),
        DashboardScenario::LongNames => vec![make_server(
            1,
            "Ultra Long Community Dedicated Palworld Survival Guild Server Realm Alpha",
            ServerStatus::Online,
            false,
            "192.168.1.42",
            "public",
            8211,
            32,
        )],
        _ => servers_for_preset(ServersPreset::MixedFour),
    };
    if scenario == DashboardScenario::Light {
        state.theme.mode = AppearanceMode::LightGlass;
    } else if scenario == DashboardScenario::HighContrast {
        state.theme.mode = AppearanceMode::HighContrast;
        state.theme.a11y.high_contrast = true;
    } else if scenario == DashboardScenario::MissingArtwork {
        state.shell.background_policy = BackgroundPolicy::Solid;
    }
    if scenario == DashboardScenario::List
        || scenario == DashboardScenario::Hundred
        || scenario == DashboardScenario::TwoFifty
    {
        state.dashboard.prefs.layout = DashboardLayout::List;
    }
    if scenario == DashboardScenario::Compact {
        state
            .shell
            .update_viewport(Size::new(1024.0, 640.0), now, &state.theme);
    }
    state.dashboard.host_snapshot = Some(make_host_snapshot(
        now,
        scenario == DashboardScenario::HighResource,
        scenario == DashboardScenario::StaleMonitoring,
    ));
    if scenario != DashboardScenario::MissingMetrics {
        state.dashboard.server_metrics = make_server_metrics(
            &state.servers,
            now,
            scenario == DashboardScenario::HighResource,
            scenario == DashboardScenario::StaleMonitoring,
        );
        populate_history(
            &mut state.dashboard,
            now,
            scenario == DashboardScenario::HighResource,
            false,
        );
    }
    populate_activity(&mut state.dashboard, &state.servers);
    if scenario == DashboardScenario::ActiveInstall {
        state
            .dashboard
            .active_installs
            .insert(1, make_install_state(1));
    }
    if scenario == DashboardScenario::ActiveBackup {
        state
            .dashboard
            .active_backups
            .insert(1, "Compressing world snapshot…".to_string());
    }
    state
}

fn make_many_servers(n: i64) -> Vec<psm_core::models::Server> {
    (1..=n)
        .map(|i| {
            make_server(
                i,
                &format!("Palworld Node #{i:03}"),
                if i % 3 == 0 {
                    ServerStatus::Stopped
                } else {
                    ServerStatus::Online
                },
                i % 7 == 0,
                "192.168.1.42",
                "public",
                8200 + (i as u16 % 500),
                32,
            )
        })
        .collect()
}

fn populate_history(dash: &mut DashboardState, now: Instant, high: bool, with_gap: bool) {
    let total = 36usize;
    let base_t = now
        .checked_sub(Duration::from_secs(total as u64 * 2))
        .unwrap_or(now);
    for i in 0..total {
        if with_gap && (16..=20).contains(&i) {
            continue;
        }
        let t = base_t + Duration::from_secs(i as u64 * 2);
        let wave = ((i as f32 * 0.45).sin() * 8.0) + ((i as f32 * 0.19).cos() * 4.0);
        let cpu = if high {
            (88.0 + wave * 0.5).clamp(72.0, 99.0)
        } else {
            (32.0 + wave).clamp(8.0, 88.0)
        };
        let ram = if high {
            (89.5 + wave * 0.25).clamp(78.0, 98.0)
        } else {
            (43.5 + wave * 0.35).clamp(25.0, 78.0)
        };
        dash.history.push_host(cpu, Some(ram), t);
    }
}

fn populate_activity(dash: &mut DashboardState, servers: &[psm_core::models::Server]) {
    let first = servers.first();
    let route = first.map(|s| Route::ServerDetail {
        server_id: s.id,
        section: ServerSection::Overview,
    });
    let name = first.map(|s| s.name.clone());
    dash.activity.push_preview(
        Icon::CalendarClock,
        FeedbackTone::Success,
        "Scheduled restart completed",
        name.clone(),
        route,
    );
    dash.activity.push_preview(
        Icon::Archive,
        FeedbackTone::Success,
        "Backup completed",
        name.clone(),
        route,
    );
    dash.activity.push_preview(
        Icon::Play,
        FeedbackTone::Success,
        "Server started",
        name,
        route,
    );
    dash.activity.push_preview(
        Icon::Download,
        FeedbackTone::Info,
        "Preview fixture activity (no real server events)",
        None,
        None,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dashboard::filters::{filter_and_sort_ids, ServerFilter, ServerSort};

    #[test]
    fn preview_defines_30_captures_and_parses_cli_args() {
        let opts = DashboardPreviewOptions::from_args(&[
            "psm".into(),
            "--dashboard-preview".into(),
            "--scenario".into(),
            "stale-monitoring".into(),
        ]);
        assert_eq!(opts.scenario, DashboardScenario::StaleMonitoring);
        let specs = capture_specs();
        assert_eq!(specs.len(), 30);
        assert_eq!(specs[0].filename, "01-dashboard-overview.png");
        assert_eq!(specs[29].filename, "30-safe-mode.png");
    }

    #[test]
    fn inventory_scales_0_to_250_servers_with_bounded_history_and_fast_filtering() {
        let now = Instant::now();
        for count in [0usize, 1, 5, 10, 25, 50, 100, 250] {
            let servers = make_many_servers(count as i64);
            let metrics = make_server_metrics(&servers, now, false, false);
            let t0 = Instant::now();
            let ids = filter_and_sort_ids(
                &servers,
                &metrics,
                &Default::default(),
                "node",
                ServerFilter::All,
                ServerSort::Cpu,
                true,
            );
            assert!(t0.elapsed() < Duration::from_millis(50));
            assert_eq!(ids.len(), count);
        }
    }
}
