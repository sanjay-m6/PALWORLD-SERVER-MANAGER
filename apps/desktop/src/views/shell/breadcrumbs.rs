//! Clickable breadcrumb navigation with truncation tooltips and compact collapse.

use iced::widget::{button, container, row, text, tooltip};
use iced::{Alignment, Element, Padding};
use psm_theme::component_styles::button::ButtonVariant;
use psm_theme::typography::{inter, TypographyRole};
use psm_theme::MaterialVariant;
use psm_ui::assets::{icon_sized, Icon};

use crate::message::Message;
use crate::shell::routing::build_breadcrumbs;
use crate::shell::ShellMessage;
use crate::state::AppState;

pub fn view(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let compact = state.shell.breakpoint == psm_ui::responsive::Breakpoint::Compact;
    let segments = build_breadcrumbs(state.shell.history.current(), &state.servers, compact);
    let total = segments.len();

    let mut r = row![].spacing(5.0).align_y(Alignment::Center);
    for (idx, seg) in segments.into_iter().enumerate() {
        let is_last = idx + 1 == total;
        let is_clickable = seg.target.is_some();
        let needs_tooltip = seg.collapsed_ellipsis || seg.label != seg.full_label;
        let full = seg.full_label;
        let lbl = seg.label;

        let el: Element<'_, Message> = if is_last || !is_clickable {
            text(lbl)
                .font(inter(if is_last {
                    iced::font::Weight::Medium
                } else {
                    iced::font::Weight::Normal
                }))
                .size(cfg.scaled_font(TypographyRole::Caption.spec().size))
                .color(if is_last {
                    c.text_primary
                } else {
                    c.text_secondary
                })
                .into()
        } else {
            let cfg_copy = *cfg;
            button(
                text(lbl)
                    .size(cfg.scaled_font(TypographyRole::Caption.spec().size))
                    .color(c.text_secondary),
            )
            .padding(Padding::from([2.0, 4.0]))
            .style(move |_, status| {
                psm_theme::component_styles::button::style(
                    &cfg_copy,
                    ButtonVariant::Text,
                    false,
                    false,
                    status,
                )
            })
            .on_press(Message::Shell(ShellMessage::BreadcrumbClick(idx)))
            .into()
        };

        let item = if needs_tooltip {
            let cfg_tip = *cfg;
            tooltip(
                el,
                container(text(full).size(cfg.scaled_font(11.0)).color(c.text_primary))
                    .padding(Padding::from([4.0, 8.0]))
                    .style(move |_| {
                        psm_theme::component_styles::surface::material_style(
                            &cfg_tip,
                            MaterialVariant::TooltipSurface,
                        )
                    }),
                tooltip::Position::Bottom,
            )
            .into()
        } else {
            el
        };

        r = r.push(item);
        if !is_last {
            r = r.push(icon_sized(Icon::ChevronRight, 11.0, c.text_muted));
        }
    }

    r.into()
}
