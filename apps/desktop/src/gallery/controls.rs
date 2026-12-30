//! Persistent top control strip for switching appearances, density, a11y, and motion speed.

use iced::widget::{container, row, text, Space};
use iced::{Alignment, Element, Length, Padding};
use psm_theme::component_styles::button::ButtonVariant;
use psm_theme::typography::{inter, TypographyRole};
use psm_theme::{spacing, AppearanceMode, Density, MaterialVariant, ThemeConfig};
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::components::buttons::{ui_button, ButtonProps, ButtonSize};
use psm_ui::components::selection::{toggle_switch, ui_slider};

use super::GalleryMsg;

pub fn view<'a>(
    cfg: &ThemeConfig,
    reduced_motion_t: f32,
    reduced_transp_t: f32,
) -> Element<'a, GalleryMsg> {
    let c = cfg.colors();
    let cap = cfg.material_capability();

    let mut mode_row = row![].spacing(4.0).align_y(Alignment::Center);
    for &mode in AppearanceMode::ALL {
        let active = cfg.mode == mode;
        mode_row = mode_row.push(ui_button(
            cfg,
            ButtonProps::new(mode.label())
                .variant(if active {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Ghost
                })
                .size(ButtonSize::Compact)
                .selected(active)
                .on_press(GalleryMsg::SetAppearance(mode)),
        ));
    }

    let density_btn = ui_button(
        cfg,
        ButtonProps::new(match cfg.density {
            Density::Compact => "Compact",
            Density::Comfortable => "Comfortable",
        })
        .variant(ButtonVariant::Outline)
        .size(ButtonSize::Compact)
        .leading(Icon::SlidersHorizontal)
        .on_press(GalleryMsg::ToggleDensity),
    );

    let cfg_cap = *cfg;
    let cap_badge = container(
        row![
            icon_sized(Icon::Layers, 12.0, c.accent),
            text(cap.label())
                .font(inter(iced::font::Weight::Medium))
                .size(cfg.scaled_font(11.0))
                .color(c.accent),
        ]
        .spacing(5.0)
        .align_y(Alignment::Center),
    )
    .padding(Padding::from([4.0, 9.0]))
    .style(move |_| {
        psm_theme::component_styles::surface::material_style(
            &cfg_cap,
            MaterialVariant::OpaqueSurface,
        )
    });

    let top = row![
        mode_row,
        Space::new().width(Length::Fill),
        density_btn,
        cap_badge,
    ]
    .spacing(spacing::SM)
    .align_y(Alignment::Center)
    .wrap();

    let bottom = row![
        toggle_switch(
            cfg,
            "Reduced Motion",
            reduced_motion_t,
            Some(GalleryMsg::ToggleReducedMotion),
        ),
        toggle_switch(
            cfg,
            "Reduced Transparency",
            reduced_transp_t,
            Some(GalleryMsg::ToggleReducedTransparency),
        ),
        row![
            text(format!(
                "Font {:.0}%",
                cfg.a11y.clamped_text_scale() * 100.0
            ))
            .size(cfg.scaled_font(TypographyRole::Caption.spec().size))
            .color(c.text_secondary),
            container(ui_slider(
                cfg,
                0.85..=1.35,
                cfg.a11y.clamped_text_scale(),
                0.05,
                GalleryMsg::SetTextScale,
            ))
            .width(Length::Fixed(100.0)),
        ]
        .spacing(spacing::XS)
        .align_y(Alignment::Center),
        row![
            text(format!("Speed {:.2}×", cfg.animation_speed))
                .size(cfg.scaled_font(TypographyRole::Caption.spec().size))
                .color(c.text_secondary),
            container(ui_slider(
                cfg,
                0.25..=2.0,
                cfg.animation_speed,
                0.25,
                GalleryMsg::SetAnimationSpeed,
            ))
            .width(Length::Fixed(90.0)),
        ]
        .spacing(spacing::XS)
        .align_y(Alignment::Center),
    ]
    .spacing(spacing::LG)
    .align_y(Alignment::Center)
    .wrap();

    let cfg_copy = *cfg;
    container(iced::widget::column![top, bottom].spacing(spacing::SM))
        .width(Length::Fill)
        .padding(Padding::from([spacing::SM, spacing::MD]))
        .style(move |_| {
            psm_theme::component_styles::surface::material_style(
                &cfg_copy,
                MaterialVariant::ToolbarGlass,
            )
        })
        .into()
}
