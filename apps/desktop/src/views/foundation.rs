//! Phase 1 minimal functional foundation screen.
//!
//! Displays real initialization state, real database status, real read-only server list
//! from `psm-services`, honest navigation scaffold for future phases, and theme preview.

use iced::widget::{button, column, container, image, row, scrollable, text, Space};
use iced::{Alignment, Background, Element, Length, Padding};
use psm_core::models::ServerStatus;
use psm_theme::{appearance::Palette, color, spacing, typography};
use psm_ui::{
    empty_state, error_banner, kv_row, nav_button, panel_container, secondary_button,
    section_title, sidebar_container, status_badge, subtle_card, BadgeTone,
};

use crate::main_logo_handle;
use crate::message::Message;
use crate::navigation::Route;
use crate::state::{AppState, InitPhase};

pub fn view(state: &AppState) -> Element<'_, Message> {
    let palette = state.appearance.palette();

    let sidebar = build_sidebar(state, palette);
    let main_body = match state.selected_route {
        Route::Foundation => build_foundation_content(state, palette),
        pending => build_pending_route(pending, palette),
    };

    let layout = row![
        sidebar,
        container(
            scrollable(main_body)
                .width(Length::Fill)
                .height(Length::Fill)
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding::from(spacing::XXL))
        .style(move |_| container::Style {
            background: Some(Background::Color(palette.bg_primary)),
            text_color: Some(palette.text_primary),
            ..container::Style::default()
        }),
    ]
    .width(Length::Fill)
    .height(Length::Fill);

    layout.into()
}

fn build_sidebar(state: &AppState, palette: Palette) -> Element<'_, Message> {
    let logo = image(main_logo_handle()).width(36).height(36);
    let header = row![
        logo,
        column![
            text("Palworld Manager")
                .size(typography::TITLE_MD)
                .color(palette.text_primary),
            text(format!("v{}", state.app_version))
                .size(typography::MICRO)
                .color(palette.accent_primary),
        ]
        .spacing(2),
    ]
    .spacing(spacing::SM)
    .align_y(Alignment::Center);

    let mut nav_col = column![header, Space::new().height(spacing::MD)].spacing(spacing::XS);

    for &route in Route::ALL {
        let active = state.selected_route == route;
        let label_row = if let Some(phase) = route.target_phase() {
            row![
                text(route.label()).size(typography::CAPTION),
                Space::new().width(Length::Fill),
                text(format!("P{phase}"))
                    .size(typography::MICRO)
                    .color(palette.text_secondary),
            ]
            .align_y(Alignment::Center)
        } else {
            row![text(route.label()).size(typography::CAPTION)].align_y(Alignment::Center)
        };

        let btn = button(label_row)
            .width(Length::Fill)
            .padding(Padding::from([spacing::SM, spacing::MD]))
            .style(move |_, status| nav_button(palette, active, status))
            .on_press(Message::Navigate(route));
        nav_col = nav_col.push(btn);
    }

    container(scrollable(nav_col).height(Length::Fill))
        .width(236)
        .height(Length::Fill)
        .padding(Padding::from(spacing::LG))
        .style(move |_| sidebar_container(palette))
        .into()
}

fn build_foundation_content(state: &AppState, palette: Palette) -> Element<'_, Message> {
    let (init_label, init_tone) = match &state.init_phase {
        InitPhase::Initializing => ("Initializing...", BadgeTone::Warning),
        InitPhase::Ready => ("Ready", BadgeTone::Success),
        InitPhase::Failed(_) => ("Initialization Failed", BadgeTone::Danger),
    };

    let mut header_badges = row![
        status_badge(init_label, init_tone, palette),
        status_badge("Iced 0.14 + WGPU", BadgeTone::Accent, palette),
    ]
    .spacing(spacing::SM);

    if state.safe_mode {
        header_badges = header_badges.push(status_badge("Safe Mode", BadgeTone::Warning, palette));
    }

    let hero = row![
        image(main_logo_handle()).width(56).height(56),
        column![
            text("Palworld Server Manager")
                .size(typography::TITLE_XL)
                .color(palette.text_primary),
            text(format!(
                "Native Rust Foundation · v{} · Phase 1 of 19",
                state.app_version
            ))
            .size(typography::CAPTION)
            .color(palette.text_secondary),
            Space::new().height(spacing::XS),
            header_badges,
        ]
        .spacing(spacing::XS),
        Space::new().width(Length::Fill),
        button(text(state.appearance.label()).size(typography::CAPTION))
            .padding(Padding::from([spacing::SM, spacing::MD]))
            .style(move |_, status| secondary_button(palette, status))
            .on_press(Message::ToggleAppearance),
    ]
    .spacing(spacing::LG)
    .align_y(Alignment::Center);

    let mut root = column![hero].spacing(spacing::XL).width(Length::Fill);

    if let InitPhase::Failed(ref err) = state.init_phase {
        root = root.push(error_banner(
            "Database / Service Initialization Error",
            err.clone(),
            "No existing database file was modified, renamed, or deleted. Resolve the issue and retry.",
            "Retry Initialization",
            Message::RetryInit,
            palette,
        ));
    }

    // Runtime & Database Status Panel
    let db_path = state
        .db_status
        .path
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "Pending resolution".to_string());
    let db_conn = if state.db_status.connected {
        "Connected"
    } else {
        "Disconnected"
    };
    let journal = state
        .db_status
        .journal_mode
        .clone()
        .unwrap_or_else(|| "—".to_string());
    let init_ms = state
        .db_status
        .last_init_ms
        .map(|ms| format!("{ms} ms"))
        .unwrap_or_else(|| "—".to_string());

    let status_panel = container(
        column![
            section_title("Database & Runtime Status", palette),
            kv_row("Database Connection", db_conn, palette),
            kv_row("Database Path", db_path, palette),
            kv_row("Journal Mode", journal.to_uppercase(), palette),
            kv_row(
                "Foreign Keys",
                if state.db_status.foreign_keys_enabled {
                    "Enabled"
                } else {
                    "Disabled / Pending"
                },
                palette,
            ),
            kv_row("Backend Init Duration", init_ms, palette),
            kv_row("Server Count", state.servers.len().to_string(), palette),
            kv_row(
                "Buffered Events",
                format!("{} (max 50 shown)", state.recent_events.len()),
                palette,
            ),
            kv_row(
                "Pop-out Windows",
                format!("{} active (UI in Phase 10)", state.windows.active_popouts()),
                palette,
            ),
        ]
        .spacing(spacing::SM),
    )
    .width(Length::Fill)
    .padding(Padding::from(spacing::LG))
    .style(move |_| panel_container(palette));

    // Real Read-Only Server List
    let server_section_body: Element<'_, Message> = if state.servers.is_empty() {
        let (title, body) = match state.init_phase {
            InitPhase::Initializing => (
                "Loading servers...",
                "Reading registered Palworld instances from SQLite.",
            ),
            InitPhase::Failed(_) => (
                "Server inventory unavailable",
                "Resolve the initialization error above and retry.",
            ),
            InitPhase::Ready => (
                "No servers registered",
                "No fictional servers are shown. Existing v1.11.0 records in palworld_manager.db will appear here automatically; creation wizard lands in Phase 6.",
            ),
        };
        empty_state(title, body, palette)
    } else {
        let mut list = column![].spacing(spacing::SM);
        for srv in &state.servers {
            let tone = match srv.status {
                ServerStatus::Running | ServerStatus::Online => BadgeTone::Success,
                ServerStatus::Starting
                | ServerStatus::Stopping
                | ServerStatus::Restarting
                | ServerStatus::Updating => BadgeTone::Warning,
                ServerStatus::Crashed => BadgeTone::Danger,
                ServerStatus::Stopped => BadgeTone::Neutral,
            };
            let card = container(
                row![
                    column![
                        text(&srv.name)
                            .size(typography::TITLE_MD)
                            .color(palette.text_primary),
                        text(format!(
                            "ID {} · {} · Game {} / Query {} / RCON {}",
                            srv.id,
                            srv.install_path.display(),
                            srv.ports.game_port,
                            srv.ports.query_port,
                            srv.ports.rcon_port
                        ))
                        .size(typography::MICRO)
                        .color(palette.text_secondary),
                    ]
                    .spacing(spacing::XS)
                    .width(Length::Fill),
                    status_badge(srv.status.to_string(), tone, palette),
                ]
                .spacing(spacing::MD)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding(Padding::from(spacing::MD))
            .style(move |_| subtle_card(palette));
            list = list.push(card);
        }
        list.into()
    };

    let servers_panel = container(
        column![
            row![
                section_title("Registered Servers (Read-Only)", palette),
                Space::new().width(Length::Fill),
                status_badge(
                    format!("{} total", state.servers.len()),
                    BadgeTone::Secondary,
                    palette,
                ),
            ]
            .align_y(Alignment::Center),
            server_section_body,
        ]
        .spacing(spacing::MD),
    )
    .width(Length::Fill)
    .padding(Padding::from(spacing::LG))
    .style(move |_| panel_container(palette));

    // Theme Token Preview Panel
    let swatches = row![
        swatch("Primary BG", color::BG_PRIMARY, palette),
        swatch("Secondary BG", color::BG_SECONDARY, palette),
        swatch("Surface", color::SURFACE, palette),
        swatch("Cyan Accent", color::ACCENT_PRIMARY, palette),
        swatch("Indigo Accent", color::ACCENT_SECONDARY, palette),
        swatch("Success", color::SUCCESS, palette),
        swatch("Warning", color::WARNING, palette),
        swatch("Danger", color::DANGER, palette),
    ]
    .spacing(spacing::SM);

    let theme_panel = container(
        column![
            section_title(
                "Design System Token Preview (Full System in Phase 2)",
                palette
            ),
            swatches,
        ]
        .spacing(spacing::MD),
    )
    .width(Length::Fill)
    .padding(Padding::from(spacing::LG))
    .style(move |_| panel_container(palette));

    root.push(status_panel)
        .push(servers_panel)
        .push(theme_panel)
        .into()
}

fn swatch<'a>(label: &'static str, hex: u32, palette: Palette) -> Element<'a, Message> {
    let chip_color = psm_theme::appearance::rgb(hex, 1.0);
    container(
        column![
            container(Space::new())
                .width(Length::Fill)
                .height(24)
                .style(move |_| container::Style {
                    background: Some(Background::Color(chip_color)),
                    border: iced::Border {
                        radius: 6.0.into(),
                        ..iced::Border::default()
                    },
                    ..container::Style::default()
                }),
            text(label)
                .size(typography::MICRO)
                .color(palette.text_primary),
            text(format!("#{hex:06X}"))
                .size(10.0)
                .color(palette.text_secondary),
        ]
        .spacing(4),
    )
    .width(Length::Fill)
    .padding(Padding::from(spacing::SM))
    .style(move |_| subtle_card(palette))
    .into()
}

fn build_pending_route(route: Route, palette: Palette) -> Element<'static, Message> {
    let phase = route.target_phase().unwrap_or(2);
    container(
        column![
            row![
                section_title(route.label(), palette),
                Space::new().width(spacing::SM),
                status_badge(format!("Pending Phase {phase}"), BadgeTone::Warning, palette),
            ]
            .align_y(Alignment::Center),
            empty_state(
                "Not implemented in Phase 1",
                format!(
                    "The backend services for '{}' are extracted into psm-services, and the native Iced UI screen is scheduled for Phase {phase}. No placeholder actions or mock data are rendered.",
                    route.label()
                ),
                palette,
            ),
            button(text("Back to Foundation Status").size(typography::CAPTION))
                .padding(Padding::from([spacing::SM, spacing::MD]))
                .style(move |_, status| secondary_button(palette, status))
                .on_press(Message::Navigate(Route::Foundation)),
        ]
        .spacing(spacing::MD),
    )
    .width(Length::Fill)
    .padding(Padding::from(spacing::LG))
    .style(move |_| panel_container(palette))
    .into()
}
