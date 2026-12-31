use std::time::Instant;

use iced::widget::image;
use iced::{window, Size};
use psm_core::AppEvent;

use crate::dashboard::DashboardMessage;
use crate::installations::InstallationsMessage;
use crate::server_wizard::WizardMessage;
use crate::shell::ShellMessage;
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
    EventReceived(AppEvent),
    CloseRequested(window::Id),
    ShutdownComplete(window::Id),
    Shell(ShellMessage),
    Dashboard(DashboardMessage),
    Wizard(WizardMessage),
    Installations(InstallationsMessage),
}
