//! Real-time download activity graph (`160px` height) reusing Phase 2 `area_line_chart`.
//! Never fabricates points before measurement begins; pauses redraw when view is hidden.

use iced::widget::{column, container, row, text};
use iced::{Alignment, Element, Length, Padding};
use psm_theme::typography::{inter, jetbrains_mono};
use psm_theme::{spacing, MaterialVariant};
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::components::data::area_line_chart;

use crate::installations::config;
use crate::message::Message;
use crate::state::AppState;

pub fn view(state: &AppState, server_id: i64) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let cfg_copy = *cfg;

    let raw_pts: Vec<f32> = state
        .installations
        .transfer_series
        .get(&server_id)
        .map(|d| d.iter().copied().collect())
        .unwrap_or_default();

    let peak = raw_pts.iter().copied().fold(0.0_f32, f32::max);
    let current = raw_pts.last().copied();
    let y_max = (peak * 1.25).max(10.0);

    let header = row![
        icon_sized(Icon::Activity, 15.0, c.accent),
        text("Download Activity")
            .font(inter(iced::font::Weight::Semibold))
            .size(cfg.scaled_font(13.0))
            .color(c.text_primary)
            .width(Length::Fill),
        text(match current {
            Some(v) => format!("{v:.2} MiB/s (peak {peak:.2} MiB/s)"),
            None => "Awaiting measured samples".to_string(),
        })
        .font(jetbrains_mono(iced::font::Weight::Normal))
        .size(cfg.scaled_font(11.0))
        .color(c.text_muted),
    ]
    .spacing(spacing::XS)
    .align_y(Alignment::Center);

    let body: Element<'_, Message> = if raw_pts.is_empty() {
        container(
            text("No measured network transfer samples recorded yet. Speed graph populates only during active SteamCMD downloads.")
                .size(cfg.scaled_font(11.5))
                .color(c.text_muted),
        )
        .width(Length::Fill)
        .height(Length::Fixed(config::CHART_HEIGHT - 12.0))
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .into()
    } else {
        let opt_samples: Vec<Option<f32>> = raw_pts.into_iter().map(Some).collect();
        area_line_chart(
            cfg,
            opt_samples,
            c.accent,
            0.0,
            y_max,
            " MiB/s",
            config::CHART_HEIGHT - 12.0,
        )
    };

    container(column![header, body].spacing(spacing::XS))
        .width(Length::Fill)
        .height(Length::Fixed(220.0))
        .padding(Padding::from(16.0))
        .style(move |_| {
            psm_theme::component_styles::surface::material_style(
                &cfg_copy,
                MaterialVariant::ContentSurface,
            )
        })
        .into()
}
