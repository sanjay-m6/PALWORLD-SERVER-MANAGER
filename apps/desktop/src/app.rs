//! Iced application wiring, bundled font registration, lifecycle handling, and graceful shutdown.

use iced::{window, Element, Subscription, Task, Theme};
use psm_ui::assets::{bundled_fonts, cached_blurred_backdrop};

use crate::bootstrap::initialize_backend;
use crate::message::Message;
use crate::state::{AppState, DatabaseStatus, InitPhase};
use crate::subscriptions::subscriptions;
use crate::views;

pub fn run(safe_mode: bool, window_settings: window::Settings) -> iced::Result {
    let mut app = iced::application(
        move || PalworldApp::boot(safe_mode),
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
}

impl PalworldApp {
    fn boot(safe_mode: bool) -> (Self, Task<Message>) {
        let state = AppState::new(safe_mode);
        let events = state.events.clone();
        let init_task = Task::perform(
            initialize_backend(events, safe_mode),
            Message::InitCompleted,
        );
        let task = if safe_mode {
            init_task
        } else {
            let backdrop_task = Task::perform(
                async {
                    tokio::task::spawn_blocking(cached_blurred_backdrop)
                        .await
                        .ok()
                        .flatten()
                },
                Message::BackdropReady,
            );
            Task::batch([init_task, backdrop_task])
        };
        (Self { state }, task)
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
        subscriptions(self.state.events.clone())
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::InitCompleted(Ok(ok)) => {
                self.state.db_status = DatabaseStatus {
                    connected: true,
                    path: Some(ok.db_info.path),
                    journal_mode: Some(ok.db_info.journal_mode),
                    foreign_keys_enabled: ok.db_info.foreign_keys_enabled,
                    last_init_ms: Some(ok.init_elapsed_ms),
                };
                self.state.servers = ok.servers;
                self.state.hub = Some(ok.hub);
                self.state.init_phase = InitPhase::Ready;
                Task::none()
            }
            Message::InitCompleted(Err(err)) => {
                tracing::error!(error = %err, "Backend initialization failed");
                self.state.hub = None;
                self.state.db_status.connected = false;
                self.state.init_phase = InitPhase::Failed(err);
                Task::none()
            }
            Message::BackdropReady(handle) => {
                self.state.theme.has_cached_backdrop = handle.is_some();
                self.state.backdrop = handle;
                Task::none()
            }
            Message::RetryInit => {
                self.state.begin_retry();
                let events = self.state.events.clone();
                let safe_mode = self.state.safe_mode;
                Task::perform(
                    initialize_backend(events, safe_mode),
                    Message::InitCompleted,
                )
            }
            Message::Navigate(route) => {
                self.state.selected_route = route;
                Task::none()
            }
            Message::ToggleAppearance => {
                self.state.theme.mode = self.state.theme.mode.toggle();
                Task::none()
            }
            Message::EventReceived(event) => {
                self.state.push_event_summary(&event);
                Task::none()
            }
            Message::CloseRequested(window_id) => {
                if self.state.shutdown_in_progress {
                    return Task::none();
                }
                self.state.shutdown_in_progress = true;
                if let Some(hub) = self.state.hub.take() {
                    Task::perform(
                        async move {
                            hub.shutdown().await;
                            window_id
                        },
                        Message::ShutdownComplete,
                    )
                } else {
                    window::close(window_id)
                }
            }
            Message::ShutdownComplete(window_id) => window::close(window_id),
        }
    }

    fn view(&self) -> Element<'_, Message> {
        views::foundation::view(&self.state)
    }
}
