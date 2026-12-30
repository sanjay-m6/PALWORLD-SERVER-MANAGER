#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod bootstrap;
#[cfg(feature = "ui-gallery")]
mod gallery;
mod message;
mod navigation;
mod state;
mod subscriptions;
mod views;
mod windows;

use std::fs::{self, OpenOptions};
use std::panic;
use std::sync::Mutex;

use iced::{window, Size};
use psm_platform::{ui_alerts::show_fatal_error, AppPaths, InstanceGuard, APP_IDENTIFIER};

const APP_ICON_PNG: &[u8] = include_bytes!("../../../assets/icons/icon.png");

fn main() -> iced::Result {
    let args: Vec<String> = std::env::args().collect();
    let safe_mode = args.iter().any(|a| a == "--safe-mode");

    // Initialize structured tracing to stderr and <app_data_dir>/logs/psm.log when available.
    init_logging();

    // Install panic hook with Windows GUI alert fallback (effective even with panic = "abort").
    panic::set_hook(Box::new(|info| {
        let msg = info
            .payload()
            .downcast_ref::<&str>()
            .copied()
            .or_else(|| info.payload().downcast_ref::<String>().map(String::as_str))
            .unwrap_or("Unknown panic");
        let loc = info
            .location()
            .map(|l| l.to_string())
            .unwrap_or_else(|| "unknown".to_string());
        let body = format!("Location: {loc}\nError: {msg}");
        tracing::error!(error = %body, "Fatal application panic");
        show_fatal_error("Critical Error — Palworld Server Manager", &body);
    }));

    let window_settings = window::Settings {
        size: Size::new(1400.0, 900.0),
        min_size: Some(Size::new(1024.0, 640.0)),
        position: window::Position::Centered,
        decorations: true,
        exit_on_close_request: false,
        icon: load_window_icon(),
        ..window::Settings::default()
    };

    #[cfg(feature = "ui-gallery")]
    if args.iter().any(|a| a == "--ui-gallery") {
        let capture_dir = args
            .iter()
            .position(|a| a == "--capture-screenshots")
            .and_then(|idx| args.get(idx + 1))
            .map(std::path::PathBuf::from);
        tracing::info!(
            ?capture_dir,
            "Launching isolated Phase 2 UI component gallery"
        );
        return gallery::run(window_settings, capture_dir);
    }

    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        safe_mode,
        "Starting Palworld Server Manager (native Rust + Iced/WGPU)"
    );

    // Prevent duplicate active manager instances from running duplicate schedulers/auto-starts.
    let _instance_guard = match InstanceGuard::try_acquire(APP_IDENTIFIER) {
        Ok(Some(guard)) => Some(guard),
        Ok(None) => {
            tracing::info!("Another instance is already running; exiting duplicate launch");
            return Ok(());
        }
        Err(err) => {
            tracing::warn!(error = %err, "Single-instance guard unavailable; continuing cautiously");
            None
        }
    };

    app::run(safe_mode, window_settings)
}

fn init_logging() {
    let env_filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));

    let resolved_paths = match std::env::var_os("PSM_DATA_DIR_OVERRIDE") {
        Some(override_dir) => Ok(AppPaths::from_root(override_dir)),
        None => AppPaths::resolve(),
    };
    let log_file = resolved_paths.ok().and_then(|paths| {
        let dir = paths.logs_dir();
        fs::create_dir_all(&dir).ok()?;
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join("psm.log"))
            .ok()
    });

    if let Some(file) = log_file {
        let _ = tracing_subscriber::fmt()
            .with_env_filter(env_filter)
            .with_ansi(false)
            .with_writer(Mutex::new(file))
            .try_init();
    } else {
        let _ = tracing_subscriber::fmt()
            .with_env_filter(env_filter)
            .try_init();
    }
}

fn load_window_icon() -> Option<window::Icon> {
    let decoded = image::load_from_memory(APP_ICON_PNG).ok()?.into_rgba8();
    let (width, height) = decoded.dimensions();
    window::icon::from_rgba(decoded.into_raw(), width, height).ok()
}

pub(crate) fn main_logo_handle() -> iced::widget::image::Handle {
    iced::widget::image::Handle::from_bytes(APP_ICON_PNG)
}
