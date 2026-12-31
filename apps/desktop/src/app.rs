//! Iced application wiring, bundled font registration, startup splash handoff,
//! Phase 4 production shell integration, native system tray, and graceful shutdown.

use std::time::Instant;

use iced::widget::image;
use iced::{clipboard, window, Element, Point, Size, Subscription, Task, Theme};
use psm_platform::desktop_integration::{primary_work_area, virtual_screen_bounds};
use psm_platform::tray::{resolve_close_decision, CloseDecision, SystemTray, TrayStatus};
use psm_platform::window_state::{validate_and_clamp_geometry, WindowPresentationState};
use psm_theme::AppearanceMode;
use psm_ui::assets::{bundled_fonts, cached_blurred_backdrop, cached_splash_artwork};

use crate::message::Message;
use crate::shell::{persistence, update, ShellMessage};
use crate::startup::coordinator::{run_attempt_stream, StartupEvent, StartupRequest};
use crate::startup::transition;
use crate::startup::{
    CancelHandle, LaunchOptions, SplashAnimations, StartupMachine, StartupState, WindowPhase,
};
use crate::state::{AppState, DatabaseStatus, InitPhase};
use crate::subscriptions::{subscriptions, SubscriptionInput, TrayEventHandle};
use crate::views;

pub fn run(
    options: LaunchOptions,
    window_settings: window::Settings,
    process_start: Instant,
    single_instance_elapsed: std::time::Duration,
) -> iced::Result {
    let mut app = iced::application(
        move || PalworldApp::boot(options.clone(), process_start, single_instance_elapsed),
        PalworldApp::update,
        PalworldApp::view,
    )
    .title(PalworldApp::title)
    .theme(PalworldApp::theme)
    .subscription(PalworldApp::subscription)
    .window(window_settings);

    // Register local Inter v4.1 and JetBrains Mono v2.304 fonts once before frame 1.
    for font_bytes in bundled_fonts() {
        app = app.font(font_bytes);
    }
    app.run()
}

struct PalworldApp {
    state: AppState,
    startup: StartupMachine,
    startup_anim: SplashAnimations,
    cancel_handle: CancelHandle,
    splash_artwork: Option<image::Handle>,
    window_id: Option<window::Id>,
    monitor_size: Option<Size>,
    compact_splash: bool,
    is_slow_now: bool,
    deferred_services_launched: bool,
    tray_initialized: bool,
    tray: Option<SystemTray>,
    tray_handle: Option<TrayEventHandle>,
    pending_close_window: Option<window::Id>,
}

impl PalworldApp {
    fn boot(
        options: LaunchOptions,
        process_start: Instant,
        single_instance_elapsed: std::time::Duration,
    ) -> (Self, Task<Message>) {
        let now = Instant::now();
        let state = AppState::new(options.safe_mode);
        let mut startup = StartupMachine::new(options.safe_mode, process_start);
        startup
            .timings
            .record_single_instance(single_instance_elapsed);

        let pref = state.theme.motion_preference();
        let startup_anim = SplashAnimations::start_entrance(now, pref);
        let cancel_handle = CancelHandle::new();

        let req = StartupRequest {
            attempt_id: startup.active_attempt_id(),
            events: state.events.clone(),
            safe_mode: options.safe_mode,
            cancel: cancel_handle.clone(),
            root_override: None,
        };
        let init_task = Task::run(run_attempt_stream(req), Message::StartupEvent);
        let window_task = window::latest().map(Message::WindowIdentified);

        let mut tasks = vec![init_task, window_task];
        // Decode only pal2.jpeg off-thread during splash; main backdrop waits until handoff.
        if !options.safe_mode {
            tasks.push(Task::perform(
                async {
                    tokio::task::spawn_blocking(cached_splash_artwork)
                        .await
                        .ok()
                        .flatten()
                },
                Message::SplashArtworkReady,
            ));
        }

        let app = Self {
            state,
            startup,
            startup_anim,
            cancel_handle,
            splash_artwork: None,
            window_id: None,
            monitor_size: None,
            compact_splash: options.compact_splash,
            is_slow_now: false,
            deferred_services_launched: false,
            tray_initialized: false,
            tray: None,
            tray_handle: None,
            pending_close_window: None,
        };

        (app, Task::batch(tasks))
    }

    fn title(&self) -> String {
        if self.state.safe_mode {
            "Palworld Server Manager (Safe Mode)".to_string()
        } else {
            "Palworld Server Manager".to_string()
        }
    }

    fn theme(&self) -> Theme {
        self.state.theme.iced_theme()
    }

    fn subscription(&self) -> Subscription<Message> {
        let startup_active =
            self.startup.is_attempt_in_flight() && !self.startup.state.is_cancelling_or_stopping();
        let shell_active = matches!(
            self.startup.window_phase,
            WindowPhase::MainEntering | WindowPhase::MainReady
        ) && !self.startup.state.is_failed();
        let watch_startup_dismiss = !shell_active || self.startup.state.is_failed();
        let dashboard_active = shell_active
            && self.state.shell.history.current() == crate::navigation::Route::Dashboard
            && !matches!(
                self.state.shell.window_presentation,
                WindowPresentationState::HiddenToTray | WindowPresentationState::Minimized
            )
            && self.state.hub.is_some();
        let installations_active = shell_active
            && self.state.shell.history.current() == crate::navigation::Route::Installations
            && !matches!(
                self.state.shell.window_presentation,
                WindowPresentationState::HiddenToTray | WindowPresentationState::Minimized
            )
            && self.state.hub.is_some();

        subscriptions(SubscriptionInput {
            events: self.state.events.clone(),
            startup_anim_sub: self.startup_anim.tick_subscription(),
            shell_anim_sub: self.state.shell.animations.tick_subscription(),
            startup_active,
            shell_active,
            dashboard_active,
            installations_active,
            watch_startup_dismiss,
            needs_toast_timer: shell_active && self.state.shell.needs_toast_timer(),
            needs_persist_timer: shell_active && self.state.shell.needs_persist_timer(),
            needs_dashboard_prefs_timer: shell_active && self.state.dashboard.needs_prefs_timer(),
            tray_handle: self.tray_handle.clone(),
        })
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        let now = Instant::now();
        match message {
            Message::WindowIdentified(id) => {
                self.window_id = id;
                self.startup.timings.mark_first_frame(now);
                if let Some(wid) = id {
                    return Task::batch([
                        window::monitor_size(wid).map(Message::MonitorSizeKnown),
                        window::scale_factor(wid)
                            .map(|s| Message::Shell(ShellMessage::WindowScaleKnown(s))),
                    ]);
                }
                Task::none()
            }
            Message::MonitorSizeKnown(mon) => {
                self.monitor_size = mon;
                if matches!(self.startup.window_phase, WindowPhase::SplashActive)
                    && !self.startup.state.is_failed()
                {
                    if let (Some(wid), Some(m)) = (self.window_id, mon) {
                        let fitted = transition::splash_window_size(
                            Some(m),
                            self.state.theme.a11y.clamped_text_scale(),
                            self.compact_splash,
                        );
                        return Task::batch([
                            window::set_min_size(wid, Some(fitted)),
                            window::set_max_size(wid, Some(fitted)),
                            window::resize(wid, fitted),
                        ]);
                    }
                }
                Task::none()
            }
            Message::SplashArtworkReady(handle) => {
                if !matches!(self.startup.window_phase, WindowPhase::MainReady) {
                    self.splash_artwork = handle;
                }
                Task::none()
            }
            Message::BackdropReady(handle) => {
                self.state.theme.has_cached_backdrop = handle.is_some();
                self.state.backdrop = handle;
                Task::none()
            }
            Message::StartupEvent(event) => self.handle_startup_event(event, now),
            Message::StartupAnimTick(tick) => {
                let pref = self.state.theme.motion_preference();
                self.startup_anim.tick(tick, pref);

                if self.startup.window_phase == WindowPhase::SplashExiting
                    && self.startup_anim.exit_finished()
                {
                    return self.enter_main_window(tick);
                }
                if self.startup.window_phase == WindowPhase::MainEntering
                    && self.startup_anim.main_entry_finished()
                {
                    self.startup.window_phase = WindowPhase::MainReady;
                    self.startup_anim.release_all();
                }
                Task::none()
            }
            Message::SlowCheckTick(tick) => {
                self.is_slow_now =
                    self.startup.is_attempt_in_flight() && self.startup.timings.is_stage_slow(tick);
                Task::none()
            }
            Message::SplashDragRequested => {
                if !matches!(self.startup.window_phase, WindowPhase::MainReady) {
                    if let Some(wid) = self.window_id {
                        return window::drag(wid);
                    }
                }
                Task::none()
            }
            Message::CancelStartup => self.request_cancel_or_close(self.window_id, true),
            Message::RetryInit => self.start_retry(None, now),
            Message::RetryInitSafeMode => self.start_retry(Some(true), now),
            Message::ToggleFailureDetails => {
                self.startup.details_expanded = !self.startup.details_expanded;
                if let Some(wid) = self.window_id {
                    let target = transition::recovery_window_size(
                        self.startup.details_expanded,
                        self.state.theme.a11y.clamped_text_scale(),
                    );
                    return Task::batch([
                        window::set_min_size(wid, Some(target)),
                        window::set_max_size(wid, Some(target)),
                        window::resize(wid, target),
                    ]);
                }
                Task::none()
            }
            Message::CopyDiagnostics => {
                if let Some(failure) = self.startup.state.failure() {
                    let report =
                        failure.format_diagnostics(self.state.app_version, self.state.safe_mode);
                    return clipboard::write(report).map(|()| Message::DiagnosticsCopied);
                }
                Task::none()
            }
            Message::DiagnosticsCopied => {
                self.startup.diagnostics_copied = true;
                Task::none()
            }
            Message::OpenDataFolder => {
                if let Some(dir) = self
                    .startup
                    .state
                    .failure()
                    .and_then(|f| f.data_dir.clone())
                {
                    if let Err(err) = psm_platform::opener::open_folder(&dir) {
                        tracing::warn!(error = %err, "Failed opening data folder");
                    }
                }
                Task::none()
            }
            Message::EventReceived(event) => {
                self.state.push_event_summary(&event);
                Task::none()
            }
            Message::CloseRequested(wid) => {
                let in_shell = matches!(
                    self.startup.window_phase,
                    WindowPhase::MainEntering | WindowPhase::MainReady
                ) && !self.startup.state.is_failed();
                if in_shell {
                    // Never silently abandon active SteamCMD installations on window close.
                    let has_active_inst = self
                        .state
                        .hub
                        .as_ref()
                        .is_some_and(|h| h.installation_manager.has_active_jobs())
                        || self.state.installations.has_active_jobs();
                    if has_active_inst && !self.state.installations.active_exit_modal {
                        self.state.installations.active_exit_modal = true;
                        return Task::none();
                    }
                    let decision = resolve_close_decision(
                        self.state.shell.close_policy,
                        self.state.shell.tray_status.is_available(),
                        false,
                    );
                    if decision == CloseDecision::HideToTray {
                        let (t, _) = update::handle_shell_message(
                            &mut self.state,
                            Some(wid),
                            ShellMessage::WindowClose,
                            now,
                        );
                        return t;
                    }
                }
                self.request_cancel_or_close(Some(wid), true)
            }
            Message::ShutdownComplete(wid) => {
                self.startup.mark_shutting_down();
                self.tray = None;
                self.tray_handle = None;
                window::close(wid)
            }
            Message::Shell(shell_msg) => {
                let (task, outcome) =
                    update::handle_shell_message(&mut self.state, self.window_id, shell_msg, now);
                if outcome == update::ShellOutcome::RequestExit {
                    return self.request_cancel_or_close(self.window_id, true);
                }
                task
            }
            Message::Dashboard(dash_msg) => {
                crate::dashboard::update::handle_dashboard_message(&mut self.state, dash_msg, now)
            }
            Message::Wizard(wiz_msg) => {
                crate::server_wizard::update::handle_wizard_message(&mut self.state, wiz_msg, now)
            }
            Message::Installations(inst_msg) => {
                let (task, outcome) = crate::installations::update::handle_installations_message(
                    &mut self.state,
                    inst_msg,
                    now,
                );
                if outcome == Some(update::ShellOutcome::RequestExit) {
                    return self.request_cancel_or_close(self.window_id, true);
                }
                task
            }
        }
    }

    fn handle_startup_event(&mut self, event: StartupEvent, now: Instant) -> Task<Message> {
        let pref = self.state.theme.motion_preference();
        match event {
            StartupEvent::Progress(prog) => {
                let status_changed = self.startup.apply_progress(prog, now);
                if status_changed {
                    self.is_slow_now = false;
                    self.startup_anim.on_status_changed(now, pref);
                    self.startup_anim.set_progress_target(
                        self.startup.progress.target_fraction(),
                        now,
                        pref,
                    );
                }
                Task::none()
            }
            StartupEvent::PreferencesLoaded {
                attempt_id,
                preferences,
            } => {
                if attempt_id != self.startup.active_attempt_id()
                    || self.startup.state.is_cancelling_or_stopping()
                {
                    return Task::none();
                }
                self.startup.set_locale(preferences.locale);
                if !self.state.safe_mode {
                    if let Some(mode) = preferences.preferred_mode {
                        self.state.theme.mode = mode;
                        self.state.theme.a11y.high_contrast = mode == AppearanceMode::HighContrast;
                    }
                    self.state.theme.a11y.reduced_motion = preferences.reduced_motion;
                }
                self.state.shell.apply_preferences(
                    &preferences.shell,
                    &self.state.servers,
                    self.state.safe_mode,
                );
                let valid_ids: Vec<i64> = self.state.servers.iter().map(|s| s.id).collect();
                self.state
                    .dashboard
                    .apply_preferences(preferences.dashboard, &valid_ids);
                Task::none()
            }
            StartupEvent::Ready {
                attempt_id,
                payload,
            } => {
                if !self
                    .startup
                    .mark_ready(attempt_id, payload.launch_context, now)
                {
                    let hub = payload.hub;
                    tokio::spawn(async move {
                        hub.shutdown().await;
                    });
                    return Task::none();
                }

                self.is_slow_now = false;
                self.state.launch_context = payload.launch_context;
                self.state.db_status = DatabaseStatus {
                    connected: true,
                    path: Some(payload.db_info.path),
                    journal_mode: Some(payload.db_info.journal_mode),
                    foreign_keys_enabled: payload.db_info.foreign_keys_enabled,
                    last_init_ms: Some(payload.init_elapsed_ms),
                };
                self.state.servers = payload.servers;
                self.state
                    .dashboard
                    .prune_removed_servers(&self.state.servers);
                self.state
                    .shell
                    .history
                    .reconcile_servers(&self.state.servers);
                self.state.selected_route = self.state.shell.history.current();
                self.state.hub = Some(payload.hub);
                self.state.init_phase = InitPhase::Ready;

                let pref_now = self.state.theme.motion_preference();
                self.startup_anim
                    .set_progress_target(Some(1.0), now, pref_now);

                if self.startup_anim.begin_exit(now, pref_now) && !self.state.safe_mode {
                    self.startup.window_phase = WindowPhase::SplashExiting;
                    Task::none()
                } else {
                    self.enter_main_window(now)
                }
            }
            StartupEvent::Failed {
                attempt_id,
                failure,
            } => {
                if !self.startup.mark_failed(attempt_id, failure.clone()) {
                    return Task::none();
                }
                self.is_slow_now = false;
                self.startup_anim.release_all();
                self.state.hub = None;
                self.state.db_status.connected = false;
                self.state.init_phase = InitPhase::Failed(failure.sanitized_details.clone());
                if let Some(wid) = self.window_id {
                    let target = transition::recovery_window_size(
                        self.startup.details_expanded,
                        self.state.theme.a11y.clamped_text_scale(),
                    );
                    return Task::batch([
                        window::set_min_size(wid, Some(target)),
                        window::set_max_size(wid, Some(target)),
                        window::resize(wid, target),
                    ]);
                }
                Task::none()
            }
            StartupEvent::Cancelled { attempt_id } => {
                tracing::info!(attempt_id, "Startup attempt cancelled cleanly");
                if self.startup.state == StartupState::Cancelling {
                    self.startup.mark_shutting_down();
                    self.tray = None;
                    self.tray_handle = None;
                    if let Some(wid) = self.pending_close_window.take().or(self.window_id) {
                        return window::close(wid);
                    }
                }
                Task::none()
            }
        }
    }

    fn enter_main_window(&mut self, now: Instant) -> Task<Message> {
        let pref = self.state.theme.motion_preference();
        // Release splash-only artwork immediately after handoff.
        self.splash_artwork = None;
        self.startup.timings.mark_main_handoff(now);

        if !self.state.safe_mode && self.startup_anim.begin_main_entry(now, pref) {
            self.startup.window_phase = WindowPhase::MainEntering;
        } else {
            self.startup.window_phase = WindowPhase::MainReady;
            self.startup_anim.release_all();
        }

        // Initialize native system tray once on the main thread (skip in safe mode).
        if !self.tray_initialized {
            self.tray_initialized = true;
            if self.state.safe_mode {
                self.state.shell.tray_status = TrayStatus::DisabledSafeMode;
            } else {
                match crate::load_tray_icon_rgba() {
                    Some((rgba, w, h)) => {
                        match SystemTray::build_with_events("Palworld Server Manager", rgba, w, h) {
                            Ok((tray, rx)) => {
                                self.tray = Some(tray);
                                self.tray_handle = Some(TrayEventHandle::new(1, rx));
                                self.state.shell.tray_status = TrayStatus::Available;
                                tracing::info!("Native system tray initialized");
                            }
                            Err(err) => {
                                tracing::warn!(error = %err, "System tray unavailable; falling back to normal close behavior");
                                self.state.shell.tray_status =
                                    TrayStatus::Unavailable(err.to_string());
                            }
                        }
                    }
                    None => {
                        self.state.shell.tray_status =
                            TrayStatus::Unavailable("App icon decode failed".to_string());
                    }
                }
            }
        }

        let mut tasks = Vec::new();
        if let Some(wid) = self.window_id {
            let scale = self.state.shell.scale_factor;
            let work_area = primary_work_area(scale).or_else(|| {
                self.monitor_size.map(|m| {
                    psm_platform::window_state::ScreenBounds::new(0.0, 0.0, m.width, m.height)
                })
            });
            let virtual_bounds = virtual_screen_bounds(scale).or(work_area);

            let saved = if self.state.safe_mode {
                // Safe mode ignores potentially problematic saved geometry without deleting it.
                psm_platform::SavedWindowGeometry::default()
            } else {
                self.state.shell.saved_geometry
            };
            let restored = validate_and_clamp_geometry(saved, work_area, virtual_bounds);
            let target = Size::new(restored.width, restored.height);
            let pos = Point::new(restored.x, restored.y);
            self.state.shell.window_presentation = if restored.maximized {
                WindowPresentationState::Maximized
            } else {
                WindowPresentationState::Normal
            };
            self.state
                .shell
                .update_viewport(target, now, &self.state.theme);

            // Apply deliberate decoration policy (custom frameless or native fallback; never blind toggle).
            tasks.push(self.state.shell.decorations.apply_shell_policy(wid));
            tasks.push(crate::shell::window_commands::apply_geometry(
                wid,
                target,
                pos,
                restored.maximized,
            ));
            tasks.push(window::gain_focus(wid));
        }

        // Launch deferred background services once after main-window handoff.
        if !self.deferred_services_launched {
            if let Some(hub) = self.state.hub.clone() {
                self.deferred_services_launched = true;
                tokio::spawn(async move {
                    hub.start_deferred_services().await;
                });
            }
        }

        // Lazily compute main-window blurred backdrop only after handoff (never blocks splash).
        if !self.state.safe_mode && self.state.backdrop.is_none() {
            tasks.push(Task::perform(
                async {
                    tokio::task::spawn_blocking(cached_blurred_backdrop)
                        .await
                        .ok()
                        .flatten()
                },
                Message::BackdropReady,
            ));
        }

        // Kick off initial real monitoring sample once on the Dashboard.
        if self.state.shell.history.current() == crate::navigation::Route::Dashboard {
            tasks.push(crate::dashboard::update::schedule_immediate_refresh(
                &mut self.state,
                false,
                now,
            ));
        }

        Task::batch(tasks)
    }

    fn start_retry(&mut self, safe_mode_override: Option<bool>, now: Instant) -> Task<Message> {
        let Some(next_attempt) = self.startup.begin_retry(safe_mode_override, now) else {
            return Task::none();
        };
        if safe_mode_override == Some(true) {
            self.state.safe_mode = true;
            self.state.theme.safe_mode = true;
            self.state.theme.mode = AppearanceMode::DarkOpaqueFallback;
            self.state.shell.background_policy = crate::shell::BackgroundPolicy::SafeFallback;
        }
        self.state.begin_retry();
        self.is_slow_now = false;
        self.deferred_services_launched = false;
        self.cancel_handle = CancelHandle::new();

        let pref = self.state.theme.motion_preference();
        self.startup_anim = SplashAnimations::start_entrance(now, pref);

        let req = StartupRequest {
            attempt_id: next_attempt,
            events: self.state.events.clone(),
            safe_mode: self.state.safe_mode,
            cancel: self.cancel_handle.clone(),
            root_override: None,
        };
        let mut tasks = vec![Task::run(run_attempt_stream(req), Message::StartupEvent)];
        if let Some(wid) = self.window_id {
            let splash_sz = transition::splash_window_size(
                self.monitor_size,
                self.state.theme.a11y.clamped_text_scale(),
                self.compact_splash,
            );
            // Ensure splash stays undecorated without double-toggling.
            tasks.push(self.state.shell.decorations.ensure_decorations(wid, false));
            tasks.push(window::set_min_size(wid, Some(splash_sz)));
            tasks.push(window::set_max_size(wid, Some(splash_sz)));
            tasks.push(window::resize(wid, splash_sz));
        }
        Task::batch(tasks)
    }

    fn request_cancel_or_close(
        &mut self,
        window_id: Option<window::Id>,
        explicit_exit: bool,
    ) -> Task<Message> {
        if self.state.shutdown_in_progress || !explicit_exit {
            return Task::none();
        }
        self.state.shutdown_in_progress = true;
        self.pending_close_window = window_id;
        self.cancel_handle.cancel();
        self.startup.begin_cancel();
        self.startup_anim.release_all();
        self.state.shell.animations.snap_all_idle();
        self.splash_artwork = None;
        self.tray = None;
        self.tray_handle = None;

        let flush_prefs = (!self.state.safe_mode
            && matches!(
                self.startup.window_phase,
                WindowPhase::MainEntering | WindowPhase::MainReady
            ))
        .then(|| {
            (
                self.state.shell.snapshot_preferences(),
                self.state.dashboard.prefs.clone(),
            )
        });

        if let Some(hub) = self.state.hub.take() {
            let wid_opt = window_id;
            Task::perform(
                async move {
                    if let Some((shell_prefs, dash_prefs)) = flush_prefs {
                        let db_arc = hub.db.clone();
                        let _ = tokio::task::spawn_blocking(move || {
                            if let Ok(db) = db_arc.lock() {
                                let _ = persistence::save_shell_preferences(&db, &shell_prefs);
                                let _ = dash_prefs.save(&db);
                            }
                        })
                        .await;
                    }
                    hub.shutdown().await;
                    wid_opt
                },
                |w| match w {
                    Some(id) => Message::ShutdownComplete(id),
                    None => Message::CancelStartup,
                },
            )
        } else if let Some(wid) = window_id {
            window::close(wid)
        } else {
            iced::exit()
        }
    }

    fn view(&self) -> Element<'_, Message> {
        if let Some(failure) = self.startup.state.failure() {
            return views::startup_error::view(
                views::startup_error::RecoveryViewModel {
                    theme: &self.state.theme,
                    failure,
                    locale: self.startup.locale,
                    app_version: self.state.app_version,
                    details_expanded: self.startup.details_expanded,
                    diagnostics_copied: self.startup.diagnostics_copied,
                    safe_mode: self.state.safe_mode,
                    use_rounded_outer: cfg!(target_os = "windows"),
                },
                views::startup_error::RecoveryActions {
                    on_retry: Message::RetryInit,
                    on_copy_diagnostics: Message::CopyDiagnostics,
                    on_open_folder: Message::OpenDataFolder,
                    on_continue_safe_mode: Message::RetryInitSafeMode,
                    on_toggle_details: Message::ToggleFailureDetails,
                    on_exit: Message::CancelStartup,
                },
            );
        }

        if matches!(
            self.startup.window_phase,
            WindowPhase::SplashActive | WindowPhase::SplashExiting
        ) {
            return views::splash::view(
                views::splash::SplashViewModel {
                    theme: &self.state.theme,
                    artwork: self.splash_artwork.as_ref(),
                    app_version: self.state.app_version,
                    locale: self.startup.locale,
                    status_message: &self.startup.status_text,
                    progress_target: self.startup.progress.target_fraction(),
                    frame: self.startup_anim.frame(),
                    safe_mode: self.state.safe_mode,
                    is_preview: false,
                    is_slow: self.is_slow_now,
                    compact: self.compact_splash,
                    use_rounded_outer: cfg!(target_os = "windows"),
                },
                Message::CancelStartup,
                Some(Message::SplashDragRequested),
            );
        }

        views::shell::view(&self.state)
    }
}
