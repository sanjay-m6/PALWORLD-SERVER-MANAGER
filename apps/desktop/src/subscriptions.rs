//! Iced subscriptions bridging window close requests and the bounded `EventBus`.

use futures_util::Stream;
use iced::{stream, window, Subscription};
use psm_core::events::EventBus;
use psm_core::AppEvent;

use crate::message::Message;

/// Returns active runtime subscriptions. Performs zero timer polling while idle.
pub fn subscriptions(events: EventBus) -> Subscription<Message> {
    Subscription::batch([
        window::close_requests().map(Message::CloseRequested),
        Subscription::run_with(events, event_bus_stream).map(Message::EventReceived),
    ])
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
