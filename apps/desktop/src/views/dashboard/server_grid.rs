//! Responsive adaptive server-card grid respecting available shell workspace width.

use iced::widget::{column, container, row, Space};
use iced::{Element, Length};

use crate::dashboard::config;
use crate::message::Message;
use crate::state::AppState;
use crate::views::dashboard::server_card;

pub fn view<'a>(state: &'a AppState, visible_ids: &[i64]) -> Element<'a, Message> {
    let cfg = &state.theme;
    let sidebar_w = state.shell.animations.sidebar_width();
    let pad = state.shell.breakpoint.page_padding();
    let avail_w = (state.shell.window_size.width - sidebar_w - pad * 2.0 - 24.0).max(300.0);
    let min_card = config::SERVER_CARD_MIN_WIDTH * cfg.a11y.clamped_text_scale().max(1.0);
    let cols = ((avail_w + config::CARD_GAP) / (min_card + config::CARD_GAP))
        .floor()
        .clamp(1.0, 4.0) as usize;

    let allow_artwork =
        !state.safe_mode && !cfg.a11y.high_contrast && cfg.effective_mode().is_glass();

    let mut grid = column![].spacing(config::CARD_GAP).width(Length::Fill);
    // Cap rendered cards per batch to protect large inventories (100–250 servers);
    // list view provides full pagination across any inventory size.
    let cap = 48usize;
    let slice = &visible_ids[..visible_ids.len().min(cap)];
    for chunk in slice.chunks(cols) {
        let mut r = row![].spacing(config::CARD_GAP).width(Length::Fill);
        for &id in chunk {
            let Some(srv) = state.servers.iter().find(|s| s.id == id) else {
                continue;
            };
            let card_el = server_card::view(
                cfg,
                srv,
                state.dashboard.server_metrics.get(&id),
                state.dashboard.pending_actions.get(id),
                state.dashboard.prefs.favorites.contains(&id),
                state
                    .dashboard
                    .active_installs
                    .get(&id)
                    .is_some_and(|i| i.is_installing),
                allow_artwork,
            );
            r = r.push(container(card_el).width(Length::FillPortion(1)));
        }
        for _ in chunk.len()..cols {
            r = r.push(Space::new().width(Length::FillPortion(1)));
        }
        grid = grid.push(r);
    }

    if visible_ids.len() > cap {
        let c = cfg.colors();
        grid = grid.push(
            container(
                iced::widget::text(format!(
                    "Showing first {cap} of {} servers in grid view. Switch to List view for paginated browsing.",
                    visible_ids.len()
                ))
                .size(cfg.scaled_font(11.5))
                .color(c.text_muted),
            )
            .width(Length::Fill)
            .padding(iced::Padding::from([6.0, 0.0])),
        );
    }

    grid.into()
}
