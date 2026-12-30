//! Gallery sections 20–22: Animation Playground, Responsive Layout, Accessibility Preview.

use iced::widget::{column, container, row, text, Space};
use iced::{Alignment, Background, Border, Element, Length, Padding};
use psm_theme::component_styles::button::ButtonVariant;
use psm_theme::typography::{inter, jetbrains_mono};
use psm_theme::{
    contrast_ratio, radius, spacing, MotionDurations, ThemeConfig, MIN_CONTROL_CONTRAST,
    MIN_LARGE_TEXT_CONTRAST, MIN_TEXT_CONTRAST,
};
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::components::buttons::{ui_button, ButtonProps};
use psm_ui::components::data::{key_value_row, progress_bar};
use psm_ui::components::navigation::{section_header, section_header_owned};
use psm_ui::components::surfaces::{card, elevated_card};
use psm_ui::responsive::{adaptive_grid, adaptive_row, split_pane, Breakpoint};

use super::{GalleryMsg, GalleryState};

pub fn animation_playground<'a>(
    cfg: &ThemeConfig,
    state: &'a GalleryState,
) -> Element<'a, GalleryMsg> {
    let c = cfg.colors();
    let t = state.anim.value("playground", 0.62);
    let left_flex = ((t * 900.0).round() as u16).max(1);
    let right_flex = 900u16.saturating_sub(left_flex).max(1);

    let track = container(
        row![
            Space::new().width(Length::FillPortion(left_flex)),
            container(icon_sized(Icon::Sparkles, 18.0, c.accent_foreground))
                .width(Length::Fixed(38.0))
                .height(Length::Fixed(38.0))
                .align_x(Alignment::Center)
                .align_y(Alignment::Center)
                .style(move |_| container::Style {
                    background: Some(Background::Color(c.accent)),
                    border: Border {
                        radius: radius::MEDIUM.into(),
                        ..Border::default()
                    },
                    ..container::Style::default()
                }),
            Space::new().width(Length::FillPortion(right_flex)),
        ]
        .width(Length::Fill)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding(Padding::from(spacing::MD))
    .style(move |_| container::Style {
        background: Some(Background::Color(c.background_secondary)),
        border: Border {
            color: c.border_subtle,
            width: 1.0,
            radius: radius::MEDIUM.into(),
        },
        ..container::Style::default()
    });

    column![
        section_header_owned(
            cfg,
            "20 · Native Rust Animation Playground",
            Some(format!(
                "Active animations: {} · Speed: {:.2}× · Zero frame demand when idle.",
                state.anim.active_count(),
                cfg.animation_speed
            )),
        ),
        card(
            cfg,
            column![
                track,
                progress_bar(cfg, "CubicOut Interpolation", t, c.accent_secondary),
                row![
                    ui_button(
                        cfg,
                        ButtonProps::new("Replay Transition")
                            .variant(ButtonVariant::Primary)
                            .leading(Icon::Play)
                            .on_press(GalleryMsg::ReplayAnimation),
                    ),
                    ui_button(
                        cfg,
                        ButtonProps::new("Reverse Mid-Flight")
                            .variant(ButtonVariant::Secondary)
                            .leading(Icon::RotateCw)
                            .on_press(GalleryMsg::ReverseAnimation),
                    ),
                ]
                .spacing(spacing::SM),
                key_value_row(
                    cfg,
                    "Button Hover / Press",
                    format!(
                        "{}ms / {}ms",
                        MotionDurations::BUTTON_HOVER_MS,
                        MotionDurations::BUTTON_PRESS_MS
                    )
                ),
                key_value_row(
                    cfg,
                    "Checkbox / Toggle",
                    format!(
                        "{}ms / {}ms",
                        MotionDurations::CHECKBOX_MS,
                        MotionDurations::TOGGLE_MS
                    )
                ),
                key_value_row(
                    cfg,
                    "Dropdown / Tooltip",
                    format!(
                        "{}ms / {}ms",
                        MotionDurations::DROPDOWN_MS,
                        MotionDurations::TOOLTIP_MS
                    )
                ),
                key_value_row(
                    cfg,
                    "Tab / Sidebar",
                    format!(
                        "{}ms / {}ms",
                        MotionDurations::TAB_INDICATOR_MS,
                        MotionDurations::SIDEBAR_EXPAND_MS
                    )
                ),
                key_value_row(
                    cfg,
                    "Modal / Toast / Page",
                    format!(
                        "{}ms / {}ms / {}ms",
                        MotionDurations::MODAL_MS,
                        MotionDurations::TOAST_MS,
                        MotionDurations::PAGE_TRANSITION_MS
                    )
                ),
            ]
            .spacing(spacing::MD),
        ),
    ]
    .spacing(spacing::LG)
    .into()
}

pub fn responsive_layout<'a>(
    cfg: &ThemeConfig,
    bp: Breakpoint,
    viewport_w: f32,
    viewport_h: f32,
) -> Element<'a, GalleryMsg> {
    let c = cfg.colors();
    let tiles: Vec<Element<'a, GalleryMsg>> = (1..=4)
        .map(|i| {
            elevated_card(
                cfg,
                column![
                    text(format!("Adaptive Tile {i}"))
                        .font(inter(iced::font::Weight::Semibold))
                        .size(cfg.scaled_font(14.0))
                        .color(c.text_primary),
                    text("Reflows across Compact / Standard / Wide / ExtraWide.")
                        .size(cfg.scaled_font(12.0))
                        .color(c.text_secondary),
                ]
                .spacing(4.0),
            )
        })
        .collect();

    column![
        section_header_owned(
            cfg,
            "21 · Responsive Layout & Breakpoints",
            Some(format!(
                "Viewport: {:.0} × {:.0} logical px · Active breakpoint: {}",
                viewport_w,
                viewport_h,
                bp.label()
            )),
        ),
        card(
            cfg,
            column![
                adaptive_grid(bp.grid_columns(), tiles, spacing::SM),
                split_pane(
                    bp,
                    elevated_card(
                        cfg,
                        text("Primary Split Pane (stacks < 1100px)")
                            .size(cfg.scaled_font(13.0))
                            .color(c.text_primary)
                    ),
                    elevated_card(
                        cfg,
                        text("Secondary Inspector Pane")
                            .size(cfg.scaled_font(13.0))
                            .color(c.text_secondary)
                    ),
                    3,
                    2,
                    spacing::SM,
                ),
                adaptive_row(
                    bp,
                    vec![
                        elevated_card(
                            cfg,
                            text("Min Window: 1024 × 640")
                                .size(cfg.scaled_font(12.0))
                                .color(c.accent)
                        ),
                        elevated_card(
                            cfg,
                            text("Default: 1400 × 900")
                                .size(cfg.scaled_font(12.0))
                                .color(c.text_primary)
                        ),
                        elevated_card(
                            cfg,
                            text("DPI Scales: 100%–200%")
                                .size(cfg.scaled_font(12.0))
                                .color(c.text_secondary)
                        ),
                    ],
                    spacing::SM,
                ),
            ]
            .spacing(spacing::MD),
        ),
    ]
    .spacing(spacing::LG)
    .into()
}

pub fn accessibility_preview<'a>(cfg: &ThemeConfig) -> Element<'a, GalleryMsg> {
    let c = cfg.colors();
    let bg_comp = psm_theme::semantic::composite_over(c.surface, c.background);
    let r_primary = contrast_ratio(c.text_primary, bg_comp);
    let r_secondary = contrast_ratio(c.text_secondary, bg_comp);
    let r_accent_fg = contrast_ratio(c.accent_foreground, c.accent);
    let r_focus = contrast_ratio(c.focus_ring, bg_comp);

    let pass = |val: f32, target: f32| {
        if val >= target {
            format!("{val:.2}:1 (PASS ≥ {target}:1)")
        } else {
            format!("{val:.2}:1 (CHECK < {target}:1)")
        }
    };

    column![
        section_header(
            cfg,
            "22 · Accessibility & High-Contrast Preview",
            Some("Keyboard focus ring, WCAG contrast measurements, and honest screen-reader limitation note."),
        ),
        card(
            cfg,
            column![
                key_value_row(cfg, "Primary Text / Surface", pass(r_primary, MIN_TEXT_CONTRAST)),
                key_value_row(cfg, "Secondary Text / Surface", pass(r_secondary, MIN_TEXT_CONTRAST)),
                key_value_row(cfg, "Accent Foreground / Accent", pass(r_accent_fg, MIN_CONTROL_CONTRAST)),
                key_value_row(cfg, "Focus Ring / Surface", pass(r_focus, MIN_LARGE_TEXT_CONTRAST)),
                key_value_row(cfg, "Keyboard Keys", "Tab, Shift+Tab, Enter, Space, Esc, Arrows, Home, End"),
                key_value_row(cfg, "Screen Reader (AccessKit)", "Not exposed in Iced 0.14.0 (documented gap)"),
            ]
            .spacing(spacing::SM),
        ),
        elevated_card(
            cfg,
            column![
                text("Visible Focus Ring Example")
                    .font(inter(iced::font::Weight::Semibold))
                    .size(cfg.scaled_font(14.0))
                    .color(c.text_primary),
                ui_button(
                    cfg,
                    ButtonProps::new("Focused Action Control")
                        .variant(ButtonVariant::Secondary)
                        .focused(true)
                        .leading(Icon::ShieldCheck)
                        .on_press(GalleryMsg::ButtonClicked("Focused Demo")),
                ),
                text("Reduced motion disables decorative animation; reduced transparency forces solid opaque surfaces.")
                    .font(jetbrains_mono(iced::font::Weight::Normal))
                    .size(cfg.scaled_font(11.0))
                    .color(c.text_muted),
            ]
            .spacing(spacing::SM),
        ),
    ]
    .spacing(spacing::LG)
    .into()
}
