//! Compact `30px` integrated bottom status bar using strictly real runtime state.

use iced::widget::{button, container, row, text, Space};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding};
use psm_core::models::ServerStatus;
use psm_theme::appearance::with_alpha;
use psm_theme::typography::jetbrains_mono;
use psm_theme::{spacing, ThemeConfig};
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::responsive::Breakpoint;

use crate::message::Message;
use crate::shell::{metrics, ShellMessage};
use crate::state::{AppState, InitPhase};

pub fn view(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let shell = &state.shell;
    let compact = shell.breakpoint == Breakpoint::Compact;

    // Left: readiness + DB state + safe mode indicator.
    let mut left = row![].spacing(spacing::MD).align_y(Alignment::Center);

    let (ready_text, ready_color, ready_ic) = match &state.init_phase {
        InitPhase::Ready => ("Ready", c.success, Icon::CircleCheck),
        InitPhase::Initializing => ("Initializing", c.warning, Icon::LoaderCircle),
        InitPhase::Failed(_) => ("Initialization error", c.danger, Icon::CircleX),
    };
    left = left.push(status_item(cfg, ready_ic, ready_text, ready_color));

    if !compact || matches!(state.init_phase, InitPhase::Failed(_)) {
        let (db_label, db_color) = if state.db_status.connected {
            ("Local database connected", c.text_secondary)
        } else {
            ("Database disconnected", c.warning)
        };
        left = left.push(status_item(cfg, Icon::Database, db_label, db_color));
    }

    if state.safe_mode {
        left = left.push(status_item(cfg, Icon::Shield, "Safe mode", c.warning));
    }

    // Center: active operation or tray fallback warning only when real.
    let center: Element<'_, Message> = if let Some(ref job) = shell.active_job_summary {
        status_item(cfg, Icon::LoaderCircle, job, c.accent)
    } else if !shell.tray_status.is_available() && !state.safe_mode && !compact {
        status_item(cfg, Icon::Info, "Tray unavailable", c.text_muted)
    } else {
        Space::new().width(Length::Fill).into()
    };

    // Right: real server count (running count shown only once inventory is verified Ready).
    let mut right = row![].spacing(spacing::MD).align_y(Alignment::Center);
    if !compact {
        let total = state.servers.len();
        let count_label = if total == 1 {
            "1 server".to_string()
        } else {
            format!("{total} servers")
        };
        right = right.push(status_item(
            cfg,
            Icon::Server,
            count_label,
            c.text_secondary,
        ));

        if matches!(state.init_phase, InitPhase::Ready) && total > 0 {
            let running = state
                .servers
                .iter()
                .filter(|s| matches!(s.status, ServerStatus::Running | ServerStatus::Online))
                .count();
            right = right.push(status_item(
                cfg,
                Icon::Activity,
                format!("{running} running"),
                if running > 0 { c.success } else { c.text_muted },
            ));
        }
    }

    right = right.push(
        text(format!("v{}", state.app_version))
            .font(jetbrains_mono(iced::font::Weight::Normal))
            .size(cfg.scaled_font(10.5))
            .color(c.text_muted),
    );

    let unread = shell.notifications.unread_count();
    if unread > 0 {
        let bell_color = if shell.notifications.has_unread_critical() {
            c.danger
        } else {
            c.accent
        };
        right = right.push(
            button(
                row![
                    icon_sized(Icon::Bell, 11.5, bell_color),
                    text(unread.to_string())
                        .size(cfg.scaled_font(10.5))
                        .color(bell_color),
                ]
                .spacing(3.0)
                .align_y(Alignment::Center),
            )
            .padding(Padding::from([2.0, 5.0]))
            .style(move |_, status| button::Style {
                background: Some(Background::Color(match status {
                    button::Status::Hovered => with_alpha(c.surface_interactive, 0.8),
                    _ => Color::TRANSPARENT,
                })),
                text_color: bell_color,
                border: Border::default(),
                ..button::Style::default()
            })
            .on_press(Message::Shell(ShellMessage::ToggleNotificationCenter)),
        );
    }

    let bg = if cfg.a11y.high_contrast || !cfg.effective_mode().is_glass() {
        c.background_secondary
    } else {
        with_alpha(c.background_secondary, 0.90)
    };

    container(
        row![
            left,
            Space::new().width(Length::Fill),
            center,
            Space::new().width(Length::Fill),
            right,
        ]
        .width(Length::Fill)
        .height(Length::Fixed(metrics::STATUS_BAR_HEIGHT))
        .padding(Padding::from([0.0, spacing::MD]))
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .height(Length::Fixed(metrics::STATUS_BAR_HEIGHT))
    .style(move |_| container::Style {
        background: Some(Background::Color(bg)),
        border: Border {
            color: with_alpha(c.border_subtle, 0.85),
            width: 0.0,
            radius: 0.0.into(),
        },
        text_color: Some(c.text_secondary),
        ..container::Style::default()
    })
    .into()
}

fn status_item<'a>(
    cfg: &ThemeConfig,
    ic: Icon,
    label: impl Into<String>,
    fg: Color,
) -> Element<'a, Message> {
    row![
        icon_sized(ic, 12.0, fg),
        text(label.into())
            .font(jetbrains_mono(iced::font::Weight::Normal))
            .size(cfg.scaled_font(10.5))
            .color(fg),
    ]
    .spacing(5.0)
    .align_y(Alignment::Center)
    .into()
}
