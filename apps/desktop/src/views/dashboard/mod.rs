//! Production Phase 5 Dashboard rendered inside the existing Phase 4 application shell.

pub mod activity;
pub mod empty_state;
pub mod filters;
pub mod operations;
pub mod overlays;
pub mod performance;
pub mod server_card;
pub mod server_grid;
pub mod server_list;
pub mod statistics;

use iced::widget::{column, container, row, text, Space};
use iced::{Alignment, Element, Length};
use psm_theme::component_styles::notification::FeedbackTone;
use psm_theme::spacing;
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::components::overlays::inline_alert;
use psm_ui::responsive::Breakpoint;

use crate::dashboard::config;
use crate::dashboard::filters::DashboardLayout;
use crate::dashboard::DashboardMessage;
use crate::message::Message;
use crate::state::{AppState, InitPhase};

/// Renders the full Dashboard inside `views::shell::workspace::active_route_view`.
/// Never duplicates the shell's title bar, sidebar, toolbar, or status bar.
pub fn view(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let dash = &state.dashboard;

    let mut root = column![].spacing(config::SECTION_GAP).width(Length::Fill);

    // Inline feedback banner (errors, copy confirmation, lifecycle guard notices).
    if let Some((ref msg, is_warn)) = dash.banner {
        root = root.push(inline_alert(
            cfg,
            if is_warn {
                FeedbackTone::Warning
            } else {
                FeedbackTone::Info
            },
            if is_warn { "Attention" } else { "Status" },
            msg.as_str(),
            Some((
                "Dismiss",
                Message::Dashboard(DashboardMessage::DismissBanner),
            )),
        ));
    }

    // Initialization error state preserves surrounding shell cleanly.
    if let InitPhase::Failed(ref err) = state.init_phase {
        root = root.push(empty_state::error_state(cfg, err.as_str()));
        return root.into();
    }

    // Active sustained health warnings (evidence-based, hysteresis-guarded).
    if !dash.health.active_warnings.is_empty() {
        for w in &dash.health.active_warnings {
            root = root.push(inline_alert(
                cfg,
                FeedbackTone::Warning,
                w.title.as_str(),
                w.reason.as_str(),
                None,
            ));
        }
    }

    // Section 1: Four primary overview statistics cards.
    root = root.push(statistics::view(state));

    // Section 2: Real-time host CPU & RAM charts (toggleable via preferences).
    if dash.prefs.show_charts {
        root = root.push(performance::view(state));
    }

    // Section 3: Active background operations (shown when enabled & active, or subtle empty note).
    if dash.prefs.show_operations {
        let ops = dash.active_operations(&state.servers);
        if !ops.is_empty() {
            root = root.push(operations::view(cfg, ops));
        }
    }

    // Section 4: Server inventory (empty / loading / search+filters+grid or list).
    let inventory_section: Element<'_, Message> = match state.init_phase {
        InitPhase::Initializing if state.servers.is_empty() => empty_state::loading_state(cfg),
        _ if state.servers.is_empty() => empty_state::fresh_empty_state(cfg),
        _ => {
            let visible_ids = dash.visible_server_ids(&state.servers);
            let body: Element<'_, Message> = if visible_ids.is_empty() {
                empty_state::no_matching_servers(cfg, &dash.search_query)
            } else {
                match dash.layout() {
                    DashboardLayout::Grid => server_grid::view(state, &visible_ids),
                    DashboardLayout::List => server_list::view(state, &visible_ids),
                }
            };

            column![
                row![
                    icon_sized(Icon::Server, 16.0, c.accent),
                    text("Servers")
                        .font(psm_theme::typography::inter(iced::font::Weight::Semibold))
                        .size(
                            cfg.scaled_font(
                                psm_theme::typography::TypographyRole::SectionTitle
                                    .spec()
                                    .size
                            )
                        )
                        .color(c.text_primary),
                    Space::new().width(Length::Fill),
                ]
                .spacing(spacing::SM)
                .align_y(Alignment::Center),
                filters::view(state, visible_ids.len(), state.servers.len()),
                body,
            ]
            .spacing(spacing::MD)
            .width(Length::Fill)
            .into()
        }
    };
    root = root.push(inventory_section);

    // Section 5: Recent operational activity timeline.
    if dash.prefs.show_activity {
        let compact = state.shell.breakpoint == Breakpoint::Compact;
        root = root.push(activity::view(state, compact));
    }

    container(root).width(Length::Fill).into()
}
