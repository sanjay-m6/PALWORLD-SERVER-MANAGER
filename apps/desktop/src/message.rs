use std::time::Instant;

use iced::widget::image;
use iced::{window, Size};
use psm_core::AppEvent;

use crate::navigation::Route;
use crate::startup::StartupEvent;

/// Typed application messages processed on the Iced update loop.
#[derive(Debug, Clone)]
pub enum Message {
    WindowIdentified(Option<window::Id>),
    MonitorSizeKnown(Option<Size>),
    StartupEvent(StartupEvent),
    SplashArtworkReady(Option<image::Handle>),
    BackdropReady(Option<image::Handle>),
    StartupAnimTick(Instant),
    SlowCheckTick(Instant),
    SplashDragRequested,
    CancelStartup,
    RetryInit,
    RetryInitSafeMode,
    ToggleFailureDetails,
    CopyDiagnostics,
    DiagnosticsCopied,
    OpenDataFolder,
    Navigate(Route),
    ToggleAppearance,
    EventReceived(AppEvent),
    CloseRequested(window::Id),
    ShutdownComplete(window::Id),
}
