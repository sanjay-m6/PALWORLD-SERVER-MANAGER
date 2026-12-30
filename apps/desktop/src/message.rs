use iced::widget::image;
use iced::window;
use psm_core::AppEvent;

use crate::bootstrap::InitSuccess;
use crate::navigation::Route;

/// Typed application messages processed on the Iced update loop.
#[derive(Debug, Clone)]
pub enum Message {
    InitCompleted(Result<InitSuccess, String>),
    BackdropReady(Option<image::Handle>),
    RetryInit,
    Navigate(Route),
    ToggleAppearance,
    EventReceived(AppEvent),
    CloseRequested(window::Id),
    ShutdownComplete(window::Id),
}
