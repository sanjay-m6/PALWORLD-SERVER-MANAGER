//! Premium compact native startup splash view (WPS-inspired + Apple Liquid Glass).
//!
//! Pure presentation layer: consumes `SplashViewModel` without owning DB, service, or
//! async logic. Uses centralized `psm-theme` tokens, bundled fonts, local `Icon::X`,
//! existing application icon, and optional pre-composited `pal2.jpeg` artwork.

use iced::widget::{
    button, column, container, image, mouse_area, row, stack, text, tooltip, Space,
};
use iced::{Alignment, Background, Border, Color, ContentFit, Element, Length, Padding};
use psm_theme::appearance::with_alpha;
use psm_theme::component_styles::notification::FeedbackTone;
use psm_theme::typography::{inter, TypographyRole};
use psm_theme::{borders, radius, spacing, MaterialCapability, MotionPreference, ThemeConfig};
use psm_ui::assets::{icon_sized, Icon};

use crate::main_logo_handle;
use crate::startup::animation::SplashVisualFrame;
use crate::startup::copy::{self, StartupLocale};

/// Read-only view model rendered by `views::splash::view`.
pub struct SplashViewModel<'a> {
    pub theme: &'a ThemeConfig,
    pub artwork: Option<&'a image::Handle>,
    pub app_version: &'a str,
    pub locale: StartupLocale,
    pub status_message: &'a str,
    pub progress_target: Option<f32>,
    pub frame: SplashVisualFrame,
    pub safe_mode: bool,
    pub is_preview: bool,
    pub is_slow: bool,
    pub compact: bool,
    pub use_rounded_outer: bool,
}

/// Renders the borderless startup splash surface with optional drag-to-move and close control.
pub fn view<'a, M: Clone + 'a>(
    vm: SplashViewModel<'a>,
    on_close: M,
    on_drag: Option<M>,
) -> Element<'a, M> {
    let cfg = vm.theme;
    let c = cfg.colors();
    let copy = copy::strings(vm.locale);
    let cap = cfg.material_capability();
    let is_opaque = matches!(cap, MaterialCapability::Level4OpaqueFallback);
    let is_hc = cfg.effective_mode() == psm_theme::AppearanceMode::HighContrast;

    let outer_alpha = (vm.frame.window_opacity * vm.frame.exit_opacity).clamp(0.0, 1.0);
    let corner_radius = if vm.use_rounded_outer {
        radius::DIALOG
    } else {
        0.0
    };

    let pad_x = if vm.compact { spacing::XXL } else { 34.0 };
    let pad_top = if vm.compact { 24.0 } else { 30.0 };
    let pad_bottom = if vm.compact { 20.0 } else { 24.0 };
    let logo_base = if vm.compact { 56.0 } else { 68.0 };
    let logo_slot = logo_base + 4.0;
    let logo_px = (logo_base * vm.frame.logo_scale.clamp(0.90, 1.0)).round();

    // Subtle frosted dark navy glass border and top edge highlight.
    let border_color = if is_hc {
        c.border_strong
    } else if is_opaque {
        c.border_default
    } else {
        with_alpha(Color::WHITE, 0.14 * outer_alpha)
    };
    let edge_highlight = if is_opaque || is_hc {
        Color::TRANSPARENT
    } else {
        with_alpha(Color::WHITE, 0.08 * outer_alpha)
    };

    // Background layer: pre-composited right-focused pal2.jpeg when in glass mode and loaded;
    // solid dark navy semantic surface otherwise (zero blocking blur on frame 1).
    let bg_color = if is_opaque || is_hc {
        c.background
    } else {
        with_alpha(c.background, outer_alpha.max(0.85))
    };

    let base_surface =
        container(Space::new().width(Length::Fill).height(Length::Fill)).style(move |_| {
            container::Style {
                background: Some(Background::Color(bg_color)),
                border: Border {
                    color: border_color,
                    width: if is_hc {
                        borders::EMPHASIS
                    } else {
                        borders::HAIRLINE
                    },
                    radius: corner_radius.into(),
                },
                ..container::Style::default()
            }
        });

    // Optional artwork layer (disabled automatically in safe mode, high contrast, reduced transparency).
    let show_artwork = !is_opaque && !is_hc && !vm.safe_mode && !cfg.a11y.reduced_transparency;
    let artwork_layer: Option<Element<'a, M>> = if show_artwork {
        vm.artwork.map(|handle| {
            image(handle.clone())
                .width(Length::Fill)
                .height(Length::Fill)
                .content_fit(ContentFit::Cover)
                .border_radius(corner_radius)
                .opacity((0.92 * outer_alpha).clamp(0.0, 1.0))
                .into()
        })
    } else {
        None
    };

    let close_resting_bg = if show_artwork {
        with_alpha(c.background, 0.42 * outer_alpha)
    } else {
        Color::TRANSPARENT
    };
    let close_icon_color = if show_artwork {
        with_alpha(c.text_primary, 0.88 * outer_alpha)
    } else {
        with_alpha(c.text_secondary, outer_alpha.max(0.3))
    };

    // Close button in upper-right corner (minimal chrome, generous 32x32 target).
    let close_btn = tooltip(
        button(
            container(icon_sized(Icon::X, 15.0, close_icon_color))
                .width(Length::Fixed(30.0))
                .height(Length::Fixed(30.0))
                .align_x(Alignment::Center)
                .align_y(Alignment::Center),
        )
        .padding(0.0)
        .style(move |_, status| {
            let hover_bg = match status {
                button::Status::Hovered => {
                    if is_hc {
                        c.surface_selected
                    } else {
                        with_alpha(c.background_secondary, 0.78)
                    }
                }
                button::Status::Pressed => with_alpha(Color::WHITE, 0.20),
                _ => close_resting_bg,
            };
            button::Style {
                background: Some(Background::Color(hover_bg)),
                text_color: c.text_primary,
                border: Border {
                    radius: radius::SMALL.into(),
                    color: if is_hc && matches!(status, button::Status::Hovered) {
                        c.focus_ring
                    } else if show_artwork {
                        with_alpha(Color::WHITE, 0.14 * outer_alpha)
                    } else {
                        Color::TRANSPARENT
                    },
                    width: if is_hc || show_artwork {
                        borders::HAIRLINE
                    } else {
                        0.0
                    },
                },
                ..button::Style::default()
            }
        })
        .on_press(on_close),
        container(
            text(copy.close_tooltip)
                .font(inter(iced::font::Weight::Normal))
                .size(cfg.scaled_font(TypographyRole::Caption.spec().size))
                .color(c.text_primary),
        )
        .padding(Padding::from([5.0, 9.0]))
        .style(move |_| {
            psm_theme::component_styles::surface::material_style(
                cfg,
                psm_theme::MaterialVariant::TooltipSurface,
            )
        }),
        tooltip::Position::Bottom,
    );

    // Optional understated badges (Safe Mode / Preview).
    let mut mode_chips = row![].spacing(spacing::XS).align_y(Alignment::Center);
    if vm.safe_mode {
        mode_chips = mode_chips.push(mini_badge(
            cfg,
            Icon::Shield,
            copy.safe_mode_badge,
            FeedbackTone::Warning,
            outer_alpha,
        ));
    }
    if vm.is_preview {
        mode_chips = mode_chips.push(mini_badge(
            cfg,
            Icon::Sparkles,
            copy.preview_badge,
            FeedbackTone::Info,
            outer_alpha,
        ));
    }

    // Upper-left logo with scale + fade entrance inside a fixed slot (zero layout shift).
    let logo_opacity = (vm.frame.logo_opacity * outer_alpha).clamp(0.0, 1.0);
    let logo_widget = container(
        image(main_logo_handle())
            .width(Length::Fixed(logo_px))
            .height(Length::Fixed(logo_px))
            .content_fit(ContentFit::Contain)
            .opacity(logo_opacity),
    )
    .width(Length::Fixed(logo_slot))
    .height(Length::Fixed(logo_slot))
    .align_x(Alignment::Center)
    .align_y(Alignment::Center);

    let title_alpha = (vm.frame.title_opacity * outer_alpha).clamp(0.0, 1.0);
    let subtitle_alpha = (vm.frame.subtitle_opacity * outer_alpha).clamp(0.0, 1.0);
    let title_offset = vm.frame.title_offset_y.clamp(0.0, 8.0);
    let title_size = if vm.compact {
        cfg.scaled_font(22.0)
    } else {
        cfg.scaled_font(TypographyRole::PageTitle.spec().size)
    };
    let subtitle_size = cfg.scaled_font(TypographyRole::BodySmall.spec().size);

    // Restrained cyan-to-indigo accent divider below the brand subtitle.
    let accent_rule = row![
        container(
            Space::new()
                .width(Length::Fixed(24.0))
                .height(Length::Fixed(2.0))
        )
        .style(move |_| container::Style {
            background: Some(Background::Color(with_alpha(c.accent, subtitle_alpha))),
            border: Border {
                radius: radius::PILL.into(),
                ..Border::default()
            },
            ..container::Style::default()
        },),
        container(
            Space::new()
                .width(Length::Fixed(10.0))
                .height(Length::Fixed(2.0))
        )
        .style(move |_| container::Style {
            background: Some(Background::Color(with_alpha(
                c.accent_secondary,
                subtitle_alpha * 0.72,
            ))),
            border: Border {
                radius: radius::PILL.into(),
                ..Border::default()
            },
            ..container::Style::default()
        },),
    ]
    .spacing(3.0);

    let brand_block = column![
        Space::new().height(Length::Fixed(title_offset)),
        text(copy.app_title)
            .font(inter(iced::font::Weight::Semibold))
            .size(title_size)
            .color(with_alpha(c.text_primary, title_alpha)),
        text(copy.subtitle)
            .font(inter(iced::font::Weight::Normal))
            .size(subtitle_size)
            .color(with_alpha(c.text_secondary, subtitle_alpha)),
        Space::new().height(Length::Fixed(spacing::XS)),
        accent_rule,
        Space::new().height(Length::Fixed((8.0 - title_offset).max(0.0))),
    ]
    .spacing(spacing::XS)
    .max_width(if vm.compact { 330.0 } else { 370.0 });

    let top_row = row![
        logo_widget,
        Space::new().width(Length::Fill),
        mode_chips,
        close_btn,
    ]
    .spacing(spacing::SM)
    .align_y(Alignment::Start);

    // Bottom status + version + 3px cyan progress line.
    let status_alpha = (vm.frame.status_opacity * outer_alpha).clamp(0.0, 1.0);
    let version_text = format!("v{}", vm.app_version);
    let version_size = cfg.scaled_font(TypographyRole::Caption.spec().size);
    let stack_version =
        cfg.a11y.clamped_text_scale() >= 1.18 || (vm.compact && vm.status_message.len() > 34);

    let status_label = text(vm.status_message)
        .font(inter(iced::font::Weight::Normal))
        .size(cfg.scaled_font(TypographyRole::BodySmall.spec().size))
        .color(with_alpha(c.text_secondary, status_alpha));

    let version_label = text(version_text)
        .font(inter(iced::font::Weight::Normal))
        .size(version_size)
        .color(with_alpha(c.text_muted, outer_alpha));

    let mut status_block: iced::widget::Column<'a, M> = column![].spacing(spacing::XS);
    if stack_version {
        status_block = status_block.push(status_label);
        status_block = status_block
            .push(row![Space::new().width(Length::Fill), version_label].width(Length::Fill));
    } else {
        status_block = status_block.push(
            row![container(status_label).width(Length::Fill), version_label,]
                .spacing(spacing::MD)
                .align_y(Alignment::End),
        );
    }

    if vm.is_slow {
        status_block = status_block.push(
            text(copy.slow_hint)
                .font(inter(iced::font::Weight::Normal))
                .size(cfg.scaled_font(TypographyRole::Caption.spec().size))
                .color(with_alpha(c.warning, outer_alpha)),
        );
    }

    let progress_line = build_progress_line(
        cfg,
        vm.progress_target,
        vm.frame.progress_fraction,
        vm.frame.indeterminate_phase,
        outer_alpha,
        is_hc,
    );

    let body_content = column![
        top_row,
        Space::new().height(if vm.compact {
            Length::Fixed(spacing::MD)
        } else {
            Length::Fixed(spacing::LG)
        }),
        brand_block,
        Space::new().height(Length::Fill),
        status_block,
        Space::new().height(Length::Fixed(spacing::S6 + 2.0)),
        progress_line,
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .padding(Padding {
        top: pad_top,
        right: pad_x,
        bottom: pad_bottom,
        left: pad_x,
    });

    // Thin top glass highlight edge and crisp outer border frame.
    let frame_border = container(
        column![
            container(Space::new().width(Length::Fill).height(Length::Fixed(1.0))).style(
                move |_| container::Style {
                    background: Some(Background::Color(edge_highlight)),
                    ..container::Style::default()
                },
            ),
            Space::new().height(Length::Fill),
        ]
        .padding(Padding {
            top: 0.0,
            right: corner_radius,
            bottom: 0.0,
            left: corner_radius,
        }),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .style(move |_| container::Style {
        border: Border {
            color: border_color,
            width: if is_hc {
                borders::EMPHASIS
            } else {
                borders::HAIRLINE
            },
            radius: corner_radius.into(),
        },
        ..container::Style::default()
    });

    let interactive_body: Element<'a, M> = if let Some(drag_msg) = on_drag {
        mouse_area(body_content).on_press(drag_msg).into()
    } else {
        body_content.into()
    };

    let mut layers: Vec<Element<'a, M>> = vec![base_surface.into()];
    if let Some(art) = artwork_layer {
        layers.push(art);
    }
    layers.push(frame_border.into());
    layers.push(interactive_body);

    stack(layers)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn mini_badge<'a, M: 'a>(
    cfg: &ThemeConfig,
    ic: Icon,
    label: &'static str,
    tone: FeedbackTone,
    alpha: f32,
) -> Element<'a, M> {
    let fg = with_alpha(tone.color(cfg), alpha);
    let bg = with_alpha(tone.color(cfg), 0.14 * alpha);
    let border_col = with_alpha(tone.color(cfg), 0.42 * alpha);
    container(
        row![
            icon_sized(ic, 11.0, fg),
            text(label)
                .font(inter(iced::font::Weight::Medium))
                .size(cfg.scaled_font(TypographyRole::Badge.spec().size))
                .color(fg),
        ]
        .spacing(4.0)
        .align_y(Alignment::Center),
    )
    .padding(Padding::from([3.0, 8.0]))
    .style(move |_| container::Style {
        background: Some(Background::Color(bg)),
        border: Border {
            color: border_col,
            width: borders::HAIRLINE,
            radius: radius::PILL.into(),
        },
        ..container::Style::default()
    })
    .into()
}

/// Renders the restrained 3px cyan loading line (determinate interpolation or indeterminate sweep).
fn build_progress_line<'a, M: 'a>(
    cfg: &ThemeConfig,
    target: Option<f32>,
    interpolated_fraction: f32,
    indeterminate_phase: f32,
    alpha: f32,
    is_hc: bool,
) -> Element<'a, M> {
    let c = cfg.colors();
    let track_bg = if is_hc {
        c.surface_elevated
    } else {
        with_alpha(c.border_default, 0.36 * alpha)
    };
    let fill_color = with_alpha(c.accent, alpha);
    let trail_color = with_alpha(c.accent_secondary, alpha * 0.72);
    let track_height = 3.0;

    let inner: Element<'a, M> = match target {
        Some(_) => {
            let clamped = interpolated_fraction.clamp(0.0, 1.0);
            let fill_units = (clamped * 1000.0).round() as u16;
            let rest_units = 1000u16.saturating_sub(fill_units);
            if fill_units == 0 {
                Space::new()
                    .width(Length::Fill)
                    .height(Length::Fixed(track_height))
                    .into()
            } else {
                let mut bar_row = row![container(Space::new())
                    .width(Length::FillPortion(fill_units))
                    .height(Length::Fixed(track_height))
                    .style(move |_| container::Style {
                        background: Some(Background::Color(fill_color)),
                        border: Border {
                            radius: radius::PILL.into(),
                            ..Border::default()
                        },
                        ..container::Style::default()
                    })];
                if rest_units > 0 {
                    bar_row = bar_row.push(Space::new().width(Length::FillPortion(rest_units)));
                }
                bar_row.width(Length::Fill).into()
            }
        }
        None => {
            if cfg.motion_preference() == MotionPreference::Reduced {
                // Static restrained indicator under reduced motion (never fake percentage).
                row![
                    container(Space::new())
                        .width(Length::FillPortion(260))
                        .height(Length::Fixed(track_height))
                        .style(move |_| container::Style {
                            background: Some(Background::Color(fill_color)),
                            border: Border {
                                radius: radius::PILL.into(),
                                ..Border::default()
                            },
                            ..container::Style::default()
                        }),
                    Space::new().width(Length::FillPortion(740)),
                ]
                .width(Length::Fill)
                .into()
            } else {
                let pos = indeterminate_phase.rem_euclid(1.0);
                // Smooth sweep bouncing cleanly across the track without jumping.
                let travel = 0.5 - 0.5 * (pos * std::f32::consts::TAU).cos();
                let seg = 220u16;
                let left = (travel * (1000.0 - seg as f32)).round() as u16;
                let right = 1000u16.saturating_sub(left + seg);

                let mut sweep = row![];
                if left > 0 {
                    sweep = sweep.push(Space::new().width(Length::FillPortion(left)));
                }
                sweep = sweep.push(
                    row![
                        container(Space::new())
                            .width(Length::FillPortion(1))
                            .height(Length::Fixed(track_height))
                            .style(move |_| container::Style {
                                background: Some(Background::Color(trail_color)),
                                border: Border {
                                    radius: radius::PILL.into(),
                                    ..Border::default()
                                },
                                ..container::Style::default()
                            }),
                        container(Space::new())
                            .width(Length::FillPortion(3))
                            .height(Length::Fixed(track_height))
                            .style(move |_| container::Style {
                                background: Some(Background::Color(fill_color)),
                                border: Border {
                                    radius: radius::PILL.into(),
                                    ..Border::default()
                                },
                                ..container::Style::default()
                            }),
                    ]
                    .width(Length::FillPortion(seg)),
                );
                if right > 0 {
                    sweep = sweep.push(Space::new().width(Length::FillPortion(right)));
                }
                sweep.width(Length::Fill).into()
            }
        }
    };

    container(inner)
        .width(Length::Fill)
        .height(Length::Fixed(track_height))
        .style(move |_| container::Style {
            background: Some(Background::Color(track_bg)),
            border: Border {
                color: if is_hc {
                    c.border_default
                } else {
                    Color::TRANSPARENT
                },
                width: if is_hc { 0.5 } else { 0.0 },
                radius: radius::PILL.into(),
            },
            ..container::Style::default()
        })
        .into()
}
