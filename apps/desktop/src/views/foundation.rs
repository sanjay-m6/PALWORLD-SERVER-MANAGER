//! Foundation status screen upgraded to Phase 2 design system components and tokens.
//!
//! Displays real initialization state, real database status, real read-only server list
//! from `psm-services`, honest navigation scaffold for future phases, and theme preview.

use iced::widget::{column, container, image, row, scrollable, stack, text, Space};
use iced::{Alignment, Background, Border, ContentFit, Element, Length, Padding};
use psm_core::models::ServerStatus;
use psm_theme::component_styles::button::ButtonVariant;
use psm_theme::component_styles::notification::FeedbackTone;
use psm_theme::typography::{inter, jetbrains_mono, TypographyRole};
use psm_theme::{radius, spacing, MaterialVariant, ThemeConfig};
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::components::buttons::{ui_button, ButtonProps, ButtonSize};
use psm_ui::components::data::{key_value_row, status_indicator, ServerVisualStatus};
use psm_ui::components::feedback::{empty_state_panel, error_state_panel};
use psm_ui::components::navigation::{back_button, page_header, section_header, sidebar_item};
use psm_ui::components::overlays::inline_alert;
use psm_ui::components::surfaces::{card, elevated_card};
use psm_ui::responsive::wrap_layout;

use crate::main_logo_handle;
use crate::message::Message;
use crate::navigation::Route;
use crate::state::{AppState, InitPhase};

pub fn view(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();

    let sidebar = build_sidebar(state, cfg);
    let main_body = match state.selected_route {
        Route::Foundation => build_foundation_content(state, cfg),
        pending => build_pending_route(pending, cfg),
    };

    let content_pane = container(
        scrollable(main_body)
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .padding(Padding::from(spacing::PAGE_PADDING));

    let fg_layout = row![sidebar, content_pane]
        .width(Length::Fill)
        .height(Length::Fill);

    if cfg.effective_mode().is_glass() && !cfg.a11y.reduced_transparency {
        if let Some(ref handle) = state.backdrop {
            let tint = iced::Color {
                a: if c.is_dark() { 0.72 } else { 0.78 },
                ..c.background
            };
            return stack![
                image(handle.clone())
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .content_fit(ContentFit::Cover),
                container(Space::new())
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .style(move |_| container::Style {
                        background: Some(Background::Color(tint)),
                        ..container::Style::default()
                    }),
                fg_layout,
            ]
            .into();
        }
    }

    container(fg_layout)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(c.background)),
            text_color: Some(c.text_primary),
            ..container::Style::default()
        })
        .into()
}

fn build_sidebar<'a>(state: &'a AppState, cfg: &ThemeConfig) -> Element<'a, Message> {
    let c = cfg.colors();
    let logo = image(main_logo_handle()).width(36).height(36);
    let header = row![
        logo,
        column![
            text("Palworld Manager")
                .font(inter(iced::font::Weight::Semibold))
                .size(cfg.scaled_font(TypographyRole::CardTitle.spec().size))
                .color(c.text_primary),
            text(format!("v{}", state.app_version))
                .font(jetbrains_mono(iced::font::Weight::Normal))
                .size(cfg.scaled_font(11.0))
                .color(c.accent),
        ]
        .spacing(2.0),
    ]
    .spacing(spacing::SM)
    .align_y(Alignment::Center);

    let mut nav_col = column![header, Space::new().height(spacing::MD)].spacing(2.0);
    for &route in Route::ALL {
        let active = state.selected_route == route;
        let phase_tag = route.target_phase().map(|p| format!("P{p}"));
        let badge_owned = phase_tag.as_deref().map(|_| match route.target_phase() {
            Some(5) => "P5",
            Some(6) => "P6",
            Some(7) => "P7",
            Some(8) => "P8",
            Some(9) => "P9",
            Some(10) => "P10",
            Some(11) => "P11",
            Some(12) => "P12",
            Some(13) => "P13",
            Some(14) => "P14",
            Some(15) => "P15",
            Some(16) => "P16",
            Some(17) => "P17",
            _ => "",
        });
        nav_col = nav_col.push(sidebar_item(
            cfg,
            route.icon(),
            route.label(),
            badge_owned,
            active,
            false,
            Some(Message::Navigate(route)),
        ));
    }

    let cfg_copy = *cfg;
    container(scrollable(nav_col).height(Length::Fill))
        .width(Length::Fixed(242.0))
        .height(Length::Fill)
        .padding(Padding::from(spacing::MD))
        .style(move |_| {
            psm_theme::component_styles::surface::material_style(
                &cfg_copy,
                MaterialVariant::SidebarGlass,
            )
        })
        .into()
}

fn build_foundation_content<'a>(state: &'a AppState, cfg: &ThemeConfig) -> Element<'a, Message> {
    let c = cfg.colors();
    let (init_label, init_tone, init_ic) = match &state.init_phase {
        InitPhase::Initializing => ("Initializing...", FeedbackTone::Warning, Icon::LoaderCircle),
        InitPhase::Ready => ("Ready", FeedbackTone::Success, Icon::CircleCheck),
        InitPhase::Failed(_) => ("Initialization Failed", FeedbackTone::Danger, Icon::CircleX),
    };

    let mut badges: Vec<Element<'a, Message>> = vec![
        status_chip(cfg, init_ic, init_label, init_tone),
        status_chip(cfg, Icon::Layers, "Iced 0.14 + WGPU", FeedbackTone::Info),
    ];
    if state.safe_mode {
        badges.push(status_chip(
            cfg,
            Icon::Shield,
            "Safe Mode",
            FeedbackTone::Warning,
        ));
    }

    let hero = card(
        cfg,
        row![
            image(main_logo_handle()).width(54).height(54),
            column![
                page_header(
                    cfg,
                    "Palworld Server Manager",
                    format!(
                        "Native Rust Foundation · v{} · Phase 2 Design System Active",
                        state.app_version
                    ),
                    None,
                ),
                Space::new().height(spacing::XS),
                wrap_layout(badges, spacing::SM),
            ]
            .spacing(spacing::XS)
            .width(Length::Fill),
            ui_button(
                cfg,
                ButtonProps::new(cfg.mode.label())
                    .variant(ButtonVariant::Secondary)
                    .size(ButtonSize::Small)
                    .leading(Icon::Palette)
                    .tooltip("Cycle appearance mode")
                    .on_press(Message::ToggleAppearance),
            ),
        ]
        .spacing(spacing::LG)
        .align_y(Alignment::Center),
    );

    let mut root = column![hero].spacing(spacing::XL).width(Length::Fill);

    if let InitPhase::Failed(ref err) = state.init_phase {
        root = root.push(inline_alert(
            cfg,
            FeedbackTone::Danger,
            "Database / Service Initialization Error",
            err.as_str(),
            Some(("Retry Initialization", Message::RetryInit)),
        ));
    }

    // Real Database & Runtime Status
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
        .as_deref()
        .map(|s| s.to_uppercase())
        .unwrap_or_else(|| "—".to_string());
    let init_ms = state
        .db_status
        .last_init_ms
        .map(|ms| format!("{ms} ms"))
        .unwrap_or_else(|| "—".to_string());

    let status_panel = card(
        cfg,
        column![
            section_header(cfg, "Database & Runtime Status", None),
            key_value_row(cfg, "Database Connection", db_conn),
            key_value_row(cfg, "Database Path", db_path),
            key_value_row(cfg, "Journal Mode", journal),
            key_value_row(
                cfg,
                "Foreign Keys",
                if state.db_status.foreign_keys_enabled {
                    "Enabled"
                } else {
                    "Disabled / Pending"
                },
            ),
            key_value_row(cfg, "Backend Init Duration", init_ms),
            key_value_row(
                cfg,
                "Material Capability",
                cfg.material_capability().label()
            ),
            key_value_row(cfg, "Server Count", state.servers.len().to_string()),
            key_value_row(
                cfg,
                "Buffered Events",
                format!("{} (max 50 shown)", state.recent_events.len()),
            ),
            key_value_row(
                cfg,
                "Pop-out Windows",
                format!("{} active (UI in Phase 10)", state.windows.active_popouts()),
            ),
        ]
        .spacing(spacing::SM),
    );

    // Real Read-Only Server List
    let server_body: Element<'a, Message> = if state.servers.is_empty() {
        match state.init_phase {
            InitPhase::Initializing => empty_state_panel(
                cfg,
                "Loading servers...",
                "Reading registered Palworld instances from SQLite.",
                None,
            ),
            InitPhase::Failed(_) => error_state_panel(
                cfg,
                "Server inventory unavailable",
                "Resolve the initialization error above and retry.",
                Some(Message::RetryInit),
            ),
            InitPhase::Ready => empty_state_panel(
                cfg,
                "No servers registered",
                "No fictional servers are shown. Existing v1.11.0 records in palworld_manager.db appear here automatically; creation wizard lands in Phase 6.",
                None,
            ),
        }
    } else {
        let mut list = column![].spacing(spacing::SM);
        for srv in &state.servers {
            let visual_status = match srv.status {
                ServerStatus::Running | ServerStatus::Online => ServerVisualStatus::Online,
                ServerStatus::Starting => ServerVisualStatus::Starting,
                ServerStatus::Stopping => ServerVisualStatus::Stopping,
                ServerStatus::Restarting => ServerVisualStatus::Restarting,
                ServerStatus::Updating => ServerVisualStatus::Updating,
                ServerStatus::Crashed => ServerVisualStatus::Crashed,
                ServerStatus::Stopped => ServerVisualStatus::Offline,
            };
            list = list.push(elevated_card(
                cfg,
                row![
                    icon_sized(Icon::Server, 18.0, c.accent),
                    column![
                        text(&srv.name)
                            .font(inter(iced::font::Weight::Semibold))
                            .size(cfg.scaled_font(TypographyRole::CardTitle.spec().size))
                            .color(c.text_primary),
                        text(format!(
                            "ID {} · {} · Game {} / Query {} / RCON {}",
                            srv.id,
                            srv.install_path.display(),
                            srv.ports.game_port,
                            srv.ports.query_port,
                            srv.ports.rcon_port
                        ))
                        .font(jetbrains_mono(iced::font::Weight::Normal))
                        .size(cfg.scaled_font(11.0))
                        .color(c.text_secondary),
                    ]
                    .spacing(2.0)
                    .width(Length::Fill),
                    status_indicator(cfg, visual_status),
                ]
                .spacing(spacing::MD)
                .align_y(Alignment::Center),
            ));
        }
        list.into()
    };

    let servers_panel = card(
        cfg,
        column![
            row![
                section_header(cfg, "Registered Servers (Read-Only)", None),
                Space::new().width(Length::Fill),
                status_chip(
                    cfg,
                    Icon::Database,
                    format!("{} total", state.servers.len()),
                    FeedbackTone::Neutral,
                ),
            ]
            .align_y(Alignment::Center),
            server_body,
        ]
        .spacing(spacing::MD),
    );

    // Compact semantic swatch preview using ThemeConfig
    let swatches = wrap_layout(
        vec![
            swatch_chip(cfg, "Background", c.background),
            swatch_chip(cfg, "Surface", c.surface),
            swatch_chip(cfg, "Elevated", c.surface_elevated),
            swatch_chip(cfg, "Accent", c.accent),
            swatch_chip(cfg, "Secondary", c.accent_secondary),
            swatch_chip(cfg, "Success", c.success),
            swatch_chip(cfg, "Warning", c.warning),
            swatch_chip(cfg, "Danger", c.danger),
        ],
        spacing::SM,
    );

    let theme_panel = card(
        cfg,
        column![
            section_header(
                cfg,
                "Active Design System Tokens",
                Some("Launch with --features ui-gallery -- --ui-gallery to inspect all 22 component sections."),
            ),
            swatches,
        ]
        .spacing(spacing::MD),
    );

    root.push(status_panel)
        .push(servers_panel)
        .push(theme_panel)
        .into()
}

fn status_chip<'a>(
    cfg: &ThemeConfig,
    ic: Icon,
    label: impl Into<String>,
    tone: FeedbackTone,
) -> Element<'a, Message> {
    let fg = tone.color(cfg);
    let bg = psm_theme::appearance::with_alpha(fg, psm_theme::opacity::BADGE_FILL);
    container(
        row![
            icon_sized(ic, 12.0, fg),
            text(label.into())
                .font(inter(iced::font::Weight::Medium))
                .size(cfg.scaled_font(TypographyRole::Badge.spec().size))
                .color(fg),
        ]
        .spacing(5.0)
        .align_y(Alignment::Center),
    )
    .padding(Padding::from([3.0, 9.0]))
    .style(move |_| container::Style {
        background: Some(Background::Color(bg)),
        border: Border {
            color: psm_theme::appearance::with_alpha(fg, 0.42),
            width: 1.0,
            radius: radius::PILL.into(),
        },
        ..container::Style::default()
    })
    .into()
}

fn swatch_chip<'a>(
    cfg: &ThemeConfig,
    label: &'static str,
    color: iced::Color,
) -> Element<'a, Message> {
    let c = cfg.colors();
    let hex = format!(
        "#{:02X}{:02X}{:02X}",
        (color.r * 255.0).round() as u8,
        (color.g * 255.0).round() as u8,
        (color.b * 255.0).round() as u8
    );
    container(
        row![
            container(Space::new().width(14.0).height(14.0)).style(move |_| container::Style {
                background: Some(Background::Color(color)),
                border: Border {
                    color: c.border_default,
                    width: 1.0,
                    radius: radius::EXTRA_SMALL.into(),
                },
                ..container::Style::default()
            }),
            text(label)
                .size(cfg.scaled_font(12.0))
                .color(c.text_primary),
            text(hex)
                .font(jetbrains_mono(iced::font::Weight::Normal))
                .size(cfg.scaled_font(11.0))
                .color(c.text_muted),
        ]
        .spacing(6.0)
        .align_y(Alignment::Center),
    )
    .padding(Padding::from([6.0, 10.0]))
    .style(move |_| container::Style {
        background: Some(Background::Color(c.background_secondary)),
        border: Border {
            color: c.border_subtle,
            width: 1.0,
            radius: radius::MEDIUM.into(),
        },
        ..container::Style::default()
    })
    .into()
}

fn build_pending_route(route: Route, cfg: &ThemeConfig) -> Element<'static, Message> {
    let phase = route.target_phase().unwrap_or(2);
    card(
        cfg,
        column![
            row![
                icon_sized(route.icon(), 20.0, cfg.colors().accent),
                section_header(cfg, route.label(), None),
                Space::new().width(Length::Fill),
                status_chip(
                    cfg,
                    Icon::Clock,
                    match phase {
                        5 => "Pending Phase 5",
                        6 => "Pending Phase 6",
                        7 => "Pending Phase 7",
                        8 => "Pending Phase 8",
                        9 => "Pending Phase 9",
                        10 => "Pending Phase 10",
                        11 => "Pending Phase 11",
                        12 => "Pending Phase 12",
                        13 => "Pending Phase 13",
                        14 => "Pending Phase 14",
                        15 => "Pending Phase 15",
                        16 => "Pending Phase 16",
                        17 => "Pending Phase 17",
                        _ => "Pending",
                    },
                    FeedbackTone::Warning,
                ),
            ]
            .spacing(spacing::SM)
            .align_y(Alignment::Center),
            empty_state_panel(
                cfg,
                "Scheduled for a later phase",
                "Backend services are extracted into psm-services; the production native Iced screen is intentionally not built yet and shows no placeholder data.",
                None,
            ),
            back_button(cfg, "Back to Foundation Status", Message::Navigate(Route::Foundation)),
        ]
        .spacing(spacing::MD),
    )
}
