//! Iced subscriptions bridging window close requests, lifecycle events, keyboard shortcuts,
//! native tray events, demand-driven animations, and the bounded `EventBus`.

use std::hash::{Hash, Hasher};
use std::sync::Arc;
use std::time::{Duration, Instant};

use futures_util::Stream;
use iced::{keyboard, stream, window, Subscription};
use psm_core::events::EventBus;
use psm_core::AppEvent;
use psm_platform::tray::TrayEvent;
use tokio::sync::{mpsc, Mutex};

use crate::dashboard::config::{DISK_POLL_INTERVAL, HOST_POLL_INTERVAL, RECONCILE_INTERVAL};
use crate::dashboard::DashboardMessage;
use crate::message::Message;
use crate::shell::ShellMessage;

/// Hashable wrapper carrying a bounded tray event receiver without polling.
#[derive(Clone)]
pub struct TrayEventHandle {
    id: u64,
    rx: Arc<Mutex<Option<mpsc::Receiver<TrayEvent>>>>,
}

impl TrayEventHandle {
    pub fn new(id: u64, rx: mpsc::Receiver<TrayEvent>) -> Self {
        Self {
            id,
            rx: Arc::new(Mutex::new(Some(rx))),
        }
    }
}

impl Hash for TrayEventHandle {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

/// Configuration snapshot driving active subscriptions with zero idle polling.
pub struct SubscriptionInput {
    pub events: EventBus,
    pub startup_anim_sub: Subscription<Instant>,
    pub shell_anim_sub: Subscription<Instant>,
    pub startup_active: bool,
    pub shell_active: bool,
    pub dashboard_active: bool,
    pub installations_active: bool,
    pub watch_startup_dismiss: bool,
    pub needs_toast_timer: bool,
    pub needs_persist_timer: bool,
    pub needs_dashboard_prefs_timer: bool,
    pub tray_handle: Option<TrayEventHandle>,
}

/// Returns active runtime subscriptions. Performs zero timer polling once idle.
pub fn subscriptions(input: SubscriptionInput) -> Subscription<Message> {
    let mut subs = vec![
        window::close_requests().map(Message::CloseRequested),
        Subscription::run_with(input.events, event_bus_stream).map(Message::EventReceived),
        input.startup_anim_sub.map(Message::StartupAnimTick),
        input
            .shell_anim_sub
            .map(|t| Message::Shell(ShellMessage::AnimTick(t))),
    ];

    if input.startup_active {
        // Low-frequency (1 Hz) watchdog solely to reveal the "taking longer than usual" hint.
        subs.push(iced::time::every(Duration::from_secs(1)).map(Message::SlowCheckTick));
    }

    if input.shell_active {
        subs.push(window::events().map(|(_id, ev)| Message::Shell(ShellMessage::WindowEvent(ev))));
    }

    if input.needs_toast_timer {
        subs.push(
            iced::time::every(crate::shell::ShellState::toast_tick_interval())
                .map(|_| Message::Shell(ShellMessage::ToastTick)),
        );
    }

    if input.needs_persist_timer {
        subs.push(
            iced::time::every(Duration::from_millis(250))
                .map(|_| Message::Shell(ShellMessage::PersistFlushTick)),
        );
    }

    if input.needs_dashboard_prefs_timer {
        subs.push(
            iced::time::every(Duration::from_millis(250))
                .map(|_| Message::Dashboard(DashboardMessage::PersistPrefsTick)),
        );
    }

    // Dashboard-only polling pauses completely when hidden, minimized, or on another route.
    if input.dashboard_active {
        subs.push(
            iced::time::every(HOST_POLL_INTERVAL)
                .map(|_| Message::Dashboard(DashboardMessage::HostPollTick)),
        );
        subs.push(
            iced::time::every(RECONCILE_INTERVAL)
                .map(|_| Message::Dashboard(DashboardMessage::ReconcileTick)),
        );
        subs.push(
            iced::time::every(DISK_POLL_INTERVAL)
                .map(|_| Message::Dashboard(DashboardMessage::DiskPollTick)),
        );
    }

    // UI sync tick ONLY while Installations tab is visible and unhidden (backend owns jobs).
    if input.installations_active {
        subs.push(
            iced::time::every(Duration::from_millis(750)).map(|_| {
                Message::Installations(crate::installations::InstallationsMessage::PollTick)
            }),
        );
    }

    if let Some(tray) = input.tray_handle {
        subs.push(
            Subscription::run_with(tray, tray_event_stream)
                .map(|ev| Message::Shell(ShellMessage::TrayEvent(ev))),
        );
    }

    if input.watch_startup_dismiss {
        subs.push(keyboard::listen().filter_map(|event| match event {
            keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(keyboard::key::Named::Escape),
                ..
            } => Some(Message::CancelStartup),
            _ => None,
        }));
    } else if input.shell_active {
        // Forward only shortcut-candidate key presses; decoded against live context in `update`.
        subs.push(keyboard::listen().filter_map(|event| match event {
            keyboard::Event::KeyPressed {
                key,
                modifiers,
                repeat,
                ..
            } => {
                let candidate = matches!(
                    key,
                    keyboard::Key::Named(
                        keyboard::key::Named::Escape
                            | keyboard::key::Named::F1
                            | keyboard::key::Named::ArrowUp
                            | keyboard::key::Named::ArrowDown
                            | keyboard::key::Named::ArrowLeft
                            | keyboard::key::Named::ArrowRight
                            | keyboard::key::Named::Home
                            | keyboard::key::Named::End
                            | keyboard::key::Named::Enter
                            | keyboard::key::Named::Space
                    )
                ) || modifiers.control()
                    || modifiers.logo()
                    || modifiers.alt();
                candidate.then_some(Message::Shell(ShellMessage::KeyPressed {
                    key,
                    modifiers,
                    repeat,
                }))
            }
            _ => None,
        }));
    }

    Subscription::batch(subs)
}

fn event_bus_stream(events: &EventBus) -> impl Stream<Item = AppEvent> {
    let mut rx = events.subscribe();
    stream::channel(
        64,
        move |mut output: iced::futures::channel::mpsc::Sender<AppEvent>| async move {
            use futures_util::SinkExt;
            loop {
                match rx.recv().await {
                    Ok(ev) => {
                        if output.send(ev).await.is_err() {
                            break;
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(skipped)) => {
                        tracing::debug!(skipped, "UI event subscription lagged; coalescing");
                        continue;
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                }
            }
        },
    )
}

fn tray_event_stream(handle: &TrayEventHandle) -> impl Stream<Item = TrayEvent> {
    let rx_slot = handle.rx.clone();
    stream::channel(
        16,
        move |mut output: iced::futures::channel::mpsc::Sender<TrayEvent>| async move {
            use futures_util::SinkExt;
            let Some(mut rx) = rx_slot.lock().await.take() else {
                return;
            };
            while let Some(ev) = rx.recv().await {
                if output.send(ev).await.is_err() {
                    break;
                }
            }
        },
    )
}
