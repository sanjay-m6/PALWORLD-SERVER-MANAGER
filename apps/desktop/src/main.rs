#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod bootstrap;
mod dashboard;
#[cfg(feature = "ui-gallery")]
mod gallery;
mod installations;
mod message;
mod navigation;
mod server_wizard;
mod shell;
mod startup;
mod state;
mod subscriptions;
mod views;
mod windows;

use std::fs::{self, OpenOptions};
use std::panic;
use std::sync::Mutex;
use std::time::Instant;

use iced::window;
use psm_platform::{ui_alerts::show_fatal_error, AppPaths, InstanceGuard, APP_IDENTIFIER};

const APP_ICON_PNG: &[u8] = include_bytes!("../../../assets/icons/icon.png");

fn main() -> iced::Result {
    let process_start = Instant::now();
    let args: Vec<String> = std::env::args().collect();
    let options = startup::LaunchOptions::from_args(&args);

    // Initialize structured tracing to stderr and <app_data_dir>/logs/psm.log when available.
    init_logging();

    // Install panic hook with native GUI alert fallback (effective even with panic = "abort").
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
        let main_settings = startup::transition::main_window_settings(load_window_icon());
        return gallery::run(main_settings, capture_dir);
    }

    #[cfg(feature = "startup-preview")]
    if args.iter().any(|a| a == "--startup-preview") {
        let preview_opts = startup::preview::PreviewOptions::from_args(&args);
        tracing::info!(
            ?preview_opts,
            "Launching isolated Phase 3 startup splash preview"
        );
        return startup::preview::run(preview_opts, load_window_icon());
    }

    #[cfg(feature = "shell-preview")]
    if args.iter().any(|a| a == "--shell-preview") {
        let preview_opts = shell::preview::ShellPreviewOptions::from_args(&args);
        tracing::info!(
            ?preview_opts,
            "Launching isolated Phase 4 application shell preview"
        );
        return shell::preview::run(preview_opts, load_window_icon());
    }

    #[cfg(feature = "dashboard-preview")]
    if args.iter().any(|a| a == "--dashboard-preview") {
        let preview_opts = dashboard::preview::DashboardPreviewOptions::from_args(&args);
        tracing::info!(
            ?preview_opts,
            "Launching isolated Phase 5 dashboard preview"
        );
        return dashboard::preview::run(preview_opts, load_window_icon());
    }

    #[cfg(feature = "wizard-preview")]
    if args.iter().any(|a| a == "--wizard-preview") {
        let preview_opts = server_wizard::preview::WizardPreviewOptions::from_args(&args);
        tracing::info!(
            ?preview_opts,
            "Launching isolated Phase 6 server creation & import wizard preview"
        );
        return server_wizard::preview::run(preview_opts, load_window_icon());
    }

    #[cfg(feature = "installation-preview")]
    if args.iter().any(|a| a == "--installation-preview") {
        let preview_opts = installations::preview::InstallationPreviewOptions::from_args(&args);
        tracing::info!(
            ?preview_opts,
            "Launching isolated Phase 7 installation manager preview"
        );
        return installations::preview::run(preview_opts, load_window_icon());
    }

    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        safe_mode = options.safe_mode,
        compact_splash = options.compact_splash,
        "Starting Palworld Server Manager (native Rust + Iced/WGPU)"
    );

    // Prevent duplicate active manager instances from running duplicate schedulers/auto-starts.
    let guard_started = Instant::now();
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
    let single_instance_elapsed = guard_started.elapsed();

    let splash_size = startup::transition::splash_window_size(None, 1.0, options.compact_splash);
    let splash_settings =
        startup::transition::splash_window_settings(load_window_icon(), splash_size, false);

    app::run(
        options,
        splash_settings,
        process_start,
        single_instance_elapsed,
    )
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
    let (raw, width, height) = load_tray_icon_rgba()?;
    window::icon::from_rgba(raw, width, height).ok()
}

pub(crate) fn load_tray_icon_rgba() -> Option<(Vec<u8>, u32, u32)> {
    let decoded = image::load_from_memory(APP_ICON_PNG).ok()?.into_rgba8();
    let (width, height) = decoded.dimensions();
    Some((decoded.into_raw(), width, height))
}

pub(crate) fn main_logo_handle() -> iced::widget::image::Handle {
    static LOGO_HANDLE: std::sync::OnceLock<iced::widget::image::Handle> =
        std::sync::OnceLock::new();
    LOGO_HANDLE
        .get_or_init(|| {
            if let Ok(decoded) = image::load_from_memory(APP_ICON_PNG) {
                let rgba = decoded.into_rgba8();
                let (w, h) = rgba.dimensions();
                iced::widget::image::Handle::from_rgba(w, h, rgba.into_raw())
            } else {
                iced::widget::image::Handle::from_bytes(APP_ICON_PNG)
            }
        })
        .clone()
}
