//! Iced subscriptions bridging window close requests, keyboard dismiss during startup,
//! demand-driven startup animations, and the bounded `EventBus`.

use std::time::{Duration, Instant};

use futures_util::Stream;
use iced::{keyboard, stream, window, Subscription};
use psm_core::events::EventBus;
use psm_core::AppEvent;

use crate::message::Message;

/// Returns active runtime subscriptions. Performs zero timer polling once startup settles.
pub fn subscriptions(
    events: EventBus,
    anim_sub: Subscription<Instant>,
    startup_active: bool,
    watch_keyboard_dismiss: bool,
) -> Subscription<Message> {
    let mut subs = vec![
        window::close_requests().map(Message::CloseRequested),
        Subscription::run_with(events, event_bus_stream).map(Message::EventReceived),
        anim_sub.map(Message::StartupAnimTick),
    ];

    if startup_active {
        // Low-frequency (1 Hz) watchdog solely to reveal the "taking longer than usual" hint.
        // Stopped immediately when initialization finishes, fails, or cancels.
        subs.push(iced::time::every(Duration::from_secs(1)).map(Message::SlowCheckTick));
    }

    if watch_keyboard_dismiss {
        subs.push(keyboard::listen().filter_map(|event| match event {
            keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(keyboard::key::Named::Escape),
                ..
            } => Some(Message::CancelStartup),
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
