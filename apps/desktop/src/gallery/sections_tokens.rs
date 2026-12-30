//! Gallery sections 01–05: Overview, Color Palette, Typography, Icon Library, Glass Materials.

use iced::widget::{column, container, row, text, Space};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding};
use psm_theme::typography::{inter, jetbrains_mono, TypographyRole};
use psm_theme::{
    contrast_ratio, radius, spacing, MaterialVariant, ThemeConfig, MIN_CONTROL_CONTRAST,
    MIN_TEXT_CONTRAST,
};
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::components::data::key_value_row;
use psm_ui::components::navigation::{section_header, section_header_owned};
use psm_ui::components::surfaces::{card, elevated_card, glass_surface};
use psm_ui::responsive::adaptive_grid;
use psm_ui::responsive::Breakpoint;

use super::fixtures::MULTILINGUAL_SAMPLES;
use super::GalleryMsg;

pub fn overview<'a>(cfg: &ThemeConfig, bp: Breakpoint) -> Element<'a, GalleryMsg> {
    let c = cfg.colors();
    let cols = bp.grid_columns().min(3);
    let summary_cards = vec![
        card(
            cfg,
            column![
                row![
                    icon_sized(Icon::Palette, 18.0, c.accent),
                    text("5 Appearance Modes")
                        .font(inter(iced::font::Weight::Semibold))
                        .size(cfg.scaled_font(15.0))
                        .color(c.text_primary),
                ]
                .spacing(spacing::SM)
                .align_y(Alignment::Center),
                text("DarkGlass, DarkOpaqueFallback, LightGlass, LightOpaque, and HighContrast with WCAG contrast checks.")
                    .size(cfg.scaled_font(13.0))
                    .color(c.text_secondary),
            ]
            .spacing(spacing::XS),
        ),
        card(
            cfg,
            column![
                row![
                    icon_sized(Icon::Sparkles, 18.0, c.accent_secondary),
                    text("Local Fonts & 83 Icons")
                        .font(inter(iced::font::Weight::Semibold))
                        .size(cfg.scaled_font(15.0))
                        .color(c.text_primary),
                ]
                .spacing(spacing::SM)
                .align_y(Alignment::Center),
                text("Bundled Inter v4.1, JetBrains Mono v2.304, and Lucide v1.96.0 SVGs cached via OnceLock.")
                    .size(cfg.scaled_font(13.0))
                    .color(c.text_secondary),
            ]
            .spacing(spacing::XS),
        ),
        card(
            cfg,
            column![
                row![
                    icon_sized(Icon::Activity, 18.0, c.success),
                    text("Demand-Driven Motion")
                        .font(inter(iced::font::Weight::Semibold))
                        .size(cfg.scaled_font(15.0))
                        .color(c.text_primary),
                ]
                .spacing(spacing::SM)
                .align_y(Alignment::Center),
                text("Bounded AnimationRegistry emits zero ticks when idle and honors Reduced Motion.")
                    .size(cfg.scaled_font(13.0))
                    .color(c.text_secondary),
            ]
            .spacing(spacing::XS),
        ),
    ];

    let cap = cfg.material_capability();
    let specs = card(
        cfg,
        column![
            section_header(cfg, "Active Rendering & Design Profile", None),
            key_value_row(cfg, "Appearance Mode", cfg.mode.label()),
            key_value_row(cfg, "Effective Mode", cfg.effective_mode().label()),
            key_value_row(cfg, "Material Capability", cap.label()),
            key_value_row(cfg, "Glass Note", cap.description()),
            key_value_row(
                cfg,
                "UI Scale / Breakpoint",
                format!(
                    "{:.0}% · {}",
                    cfg.a11y.clamped_text_scale() * 100.0,
                    bp.label()
                ),
            ),
            key_value_row(
                cfg,
                "Gallery Data",
                "Isolated demo fixtures only (zero DB / services)"
            ),
        ]
        .spacing(spacing::SM),
    );

    column![
        section_header(
            cfg,
            "01 · Design System Overview",
            Some("Palworld Server Manager 2.0 · Native Rust (Iced 0.14.0 + WGPU 27) · Zero WebView / JS"),
        ),
        adaptive_grid(cols, summary_cards, spacing::MD),
        specs,
    ]
    .spacing(spacing::LG)
    .into()
}

pub fn color_palette<'a>(cfg: &ThemeConfig, bp: Breakpoint) -> Element<'a, GalleryMsg> {
    let c = cfg.colors();
    let bg_comp = psm_theme::semantic::composite_over(c.surface, c.background);
    let swatches: Vec<(&str, Color, Option<f32>)> = vec![
        ("Background", c.background, None),
        ("Background Secondary", c.background_secondary, None),
        (
            "Surface",
            c.surface,
            Some(contrast_ratio(c.text_primary, bg_comp)),
        ),
        ("Surface Elevated", c.surface_elevated, None),
        ("Surface Interactive", c.surface_interactive, None),
        ("Surface Selected", c.surface_selected, None),
        (
            "Accent Primary",
            c.accent,
            Some(contrast_ratio(c.accent_foreground, c.accent)),
        ),
        ("Accent Secondary", c.accent_secondary, None),
        (
            "Success",
            c.success,
            Some(contrast_ratio(c.success, bg_comp)),
        ),
        (
            "Warning",
            c.warning,
            Some(contrast_ratio(c.warning, bg_comp)),
        ),
        ("Danger", c.danger, Some(contrast_ratio(c.danger, bg_comp))),
        ("Information", c.information, None),
        (
            "Text Primary",
            c.text_primary,
            Some(contrast_ratio(c.text_primary, bg_comp)),
        ),
        (
            "Text Secondary",
            c.text_secondary,
            Some(contrast_ratio(c.text_secondary, bg_comp)),
        ),
        (
            "Text Muted",
            c.text_muted,
            Some(contrast_ratio(c.text_muted, bg_comp)),
        ),
        (
            "Focus Ring",
            c.focus_ring,
            Some(contrast_ratio(c.focus_ring, bg_comp)),
        ),
    ];

    let cols = if bp == Breakpoint::Compact { 2 } else { 4 };
    let items: Vec<Element<'a, GalleryMsg>> = swatches
        .into_iter()
        .map(|(name, col, ratio)| {
            let hex = format!(
                "#{:02X}{:02X}{:02X}",
                (col.r * 255.0).round() as u8,
                (col.g * 255.0).round() as u8,
                (col.b * 255.0).round() as u8
            );
            let ratio_txt = match ratio {
                Some(r) => format!("{hex} · {r:.2}:1"),
                None => format!("{hex} · α={:.2}", col.a),
            };
            card(
                cfg,
                column![
                    container(Space::new().width(Length::Fill).height(Length::Fixed(34.0))).style(
                        move |_| container::Style {
                            background: Some(Background::Color(col)),
                            border: Border {
                                color: c.border_subtle,
                                width: 1.0,
                                radius: radius::SMALL.into(),
                            },
                            ..container::Style::default()
                        }
                    ),
                    text(name)
                        .font(inter(iced::font::Weight::Medium))
                        .size(cfg.scaled_font(12.0))
                        .color(c.text_primary),
                    text(ratio_txt)
                        .font(jetbrains_mono(iced::font::Weight::Normal))
                        .size(cfg.scaled_font(11.0))
                        .color(c.text_muted),
                ]
                .spacing(4.0),
            )
        })
        .collect();

    column![
        section_header_owned(
            cfg,
            "02 · Semantic Color Palette",
            Some(format!(
                "WCAG targets: body text ≥ {MIN_TEXT_CONTRAST}:1, control boundaries/focus ≥ {MIN_CONTROL_CONTRAST}:1."
            )),
        ),
        adaptive_grid(cols, items, spacing::SM),
    ]
    .spacing(spacing::LG)
    .into()
}

pub fn typography<'a>(cfg: &ThemeConfig) -> Element<'a, GalleryMsg> {
    let c = cfg.colors();
    let mut lang_items: Vec<Element<'a, GalleryMsg>> = Vec::new();
    for &(lang, source, sample) in MULTILINGUAL_SAMPLES {
        lang_items.push(elevated_card(
            cfg,
            column![
                row![
                    text(lang)
                        .font(inter(iced::font::Weight::Semibold))
                        .size(cfg.scaled_font(12.0))
                        .color(c.accent),
                    Space::new().width(Length::Fill),
                    text(source)
                        .font(jetbrains_mono(iced::font::Weight::Normal))
                        .size(cfg.scaled_font(10.0))
                        .color(c.text_muted),
                ],
                text(sample)
                    .size(cfg.scaled_font(13.0))
                    .color(c.text_primary),
            ]
            .spacing(3.0),
        ));
    }

    let mut scale_col = column![].spacing(4.0);
    for &role in TypographyRole::ALL {
        let s = role.spec();
        let label = format!("{role:?} · {:.0}px / {:?}", s.size, s.weight);
        scale_col = scale_col.push(
            row![
                text(label)
                    .font(jetbrains_mono(iced::font::Weight::Normal))
                    .size(cfg.scaled_font(11.0))
                    .color(c.text_muted)
                    .width(Length::Fixed(235.0)),
                text("Palworld Server Manager · 0123456789")
                    .font(role.font())
                    .size(cfg.scaled_font(s.size.min(28.0)))
                    .color(c.text_primary),
            ]
            .spacing(spacing::MD)
            .align_y(Alignment::Center),
        );
    }

    column![
        section_header(
            cfg,
            "03 · Typography & Multilingual Coverage",
            Some("Bundled Inter v4.1 (400/500/600/700) + JetBrains Mono v2.304 (400/500/600); PageTitle uses Semibold 600."),
        ),
        adaptive_grid(2, lang_items, spacing::SM),
        card(cfg, scale_col),
    ]
    .spacing(spacing::MD)
    .into()
}

pub fn icon_library<'a>(cfg: &ThemeConfig, bp: Breakpoint) -> Element<'a, GalleryMsg> {
    let c = cfg.colors();
    let cols = if bp == Breakpoint::Compact { 4 } else { 7 };
    let tiles: Vec<Element<'a, GalleryMsg>> = Icon::ALL
        .iter()
        .map(|&ic| {
            let cfg_copy = *cfg;
            container(
                column![
                    icon_sized(ic, 20.0, c.text_primary),
                    text(ic.name())
                        .font(jetbrains_mono(iced::font::Weight::Normal))
                        .size(cfg.scaled_font(10.0))
                        .color(c.text_secondary),
                ]
                .spacing(6.0)
                .align_x(Alignment::Center),
            )
            .width(Length::Fill)
            .height(Length::Fixed(76.0))
            .padding(Padding::from(spacing::SM))
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .style(move |_| {
                psm_theme::component_styles::surface::material_style(
                    &cfg_copy,
                    MaterialVariant::ContentSurface,
                )
            })
            .into()
        })
        .collect();

    column![
        section_header_owned(
            cfg,
            "04 · Local Lucide v1.96.0 Icon Library",
            Some(format!(
                "{} embedded SVG icons with OnceLock handle caching — zero runtime network or reparsing.",
                Icon::ALL.len()
            )),
        ),
        adaptive_grid(cols, tiles, spacing::SM),
    ]
    .spacing(spacing::LG)
    .into()
}

pub fn glass_materials<'a>(cfg: &ThemeConfig, bp: Breakpoint) -> Element<'a, GalleryMsg> {
    let c = cfg.colors();
    let cap = cfg.material_capability();
    let variants = [
        ("SidebarGlass", MaterialVariant::SidebarGlass),
        ("ToolbarGlass", MaterialVariant::ToolbarGlass),
        ("ContentSurface", MaterialVariant::ContentSurface),
        ("ElevatedCard", MaterialVariant::ElevatedCard),
        ("FloatingPanel", MaterialVariant::FloatingPanel),
        ("ModalGlass", MaterialVariant::ModalGlass),
        ("DropdownGlass", MaterialVariant::DropdownGlass),
        ("TooltipSurface", MaterialVariant::TooltipSurface),
        ("OpaqueSurface", MaterialVariant::OpaqueSurface),
    ];

    let cols = if bp == Breakpoint::Compact { 2 } else { 3 };
    let items: Vec<Element<'a, GalleryMsg>> = variants
        .into_iter()
        .map(|(name, var)| {
            let spec = cfg.glass(var);
            glass_surface(
                cfg,
                var,
                spacing::LG,
                column![
                    text(name)
                        .font(inter(iced::font::Weight::Semibold))
                        .size(cfg.scaled_font(15.0))
                        .color(c.text_primary),
                    text(format!(
                        "fill α={:.2} · radius={:.0}px",
                        spec.fill.a, spec.border.radius.top_left
                    ))
                    .font(jetbrains_mono(iced::font::Weight::Normal))
                    .size(cfg.scaled_font(11.0))
                    .color(c.text_secondary),
                    text(spec.capability.label())
                        .size(cfg.scaled_font(11.0))
                        .color(c.accent),
                ]
                .spacing(6.0),
            )
        })
        .collect();

    column![
        section_header_owned(
            cfg,
            "05 · Liquid Glass & Frosted Surface Materials",
            Some(format!("Active: {} — {}", cap.label(), cap.description())),
        ),
        adaptive_grid(cols, items, spacing::MD),
    ]
    .spacing(spacing::LG)
    .into()
}
