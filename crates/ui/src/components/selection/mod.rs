//! Selection controls: checkbox, tri-state, radio, animated toggle, segmented, dropdowns, slider, stepper.

use iced::widget::{
    button, checkbox, column, container, radio, row, scrollable, slider, text, text_input, Space,
};
use iced::{Alignment, Background, Border, Element, Length, Padding};
use psm_theme::appearance::with_alpha;
use psm_theme::component_styles::button::ButtonVariant;
use psm_theme::component_styles::input::{text_input_style, InputStateKind};
use psm_theme::component_styles::selection::{checkbox_style, radio_style, slider_style};
use psm_theme::typography::{inter, TypographyRole};
use psm_theme::{borders, radius, spacing, ThemeConfig};

use crate::assets::{icon_sized, Icon};
use crate::components::buttons::{icon_button, ButtonSize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TriState {
    Unchecked,
    Indeterminate,
    Checked,
}

impl TriState {
    pub fn next(self) -> Self {
        match self {
            TriState::Unchecked => TriState::Checked,
            TriState::Indeterminate => TriState::Checked,
            TriState::Checked => TriState::Unchecked,
        }
    }
}

pub fn ui_checkbox<'a, M: 'a>(
    cfg: &ThemeConfig,
    label: &'a str,
    checked: bool,
    on_toggle: Option<impl Fn(bool) -> M + 'a>,
) -> Element<'a, M> {
    let cfg_copy = *cfg;
    let mut cb = checkbox(checked)
        .label(label)
        .size(18.0)
        .spacing(spacing::SM)
        .text_size(cfg.scaled_font(TypographyRole::Body.spec().size))
        .style(move |_, status| checkbox_style(&cfg_copy, status));
    if let Some(f) = on_toggle {
        cb = cb.on_toggle(f);
    }
    cb.into()
}

pub fn tri_state_checkbox<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    label: &'a str,
    state: TriState,
    on_press: M,
) -> Element<'a, M> {
    let c = cfg.colors();
    let cfg_copy = *cfg;
    let (bg, border_color, ic) = match state {
        TriState::Unchecked => (c.surface, c.border_strong, None),
        TriState::Indeterminate => (c.accent, c.accent, Some(Icon::Minus)),
        TriState::Checked => (c.accent, c.accent, Some(Icon::Check)),
    };
    let box_el: Element<'a, M> = container(match ic {
        Some(i) => icon_sized(i, 12.0, c.accent_foreground),
        None => Space::new().width(12.0).height(12.0).into(),
    })
    .width(18.0)
    .height(18.0)
    .align_x(Alignment::Center)
    .align_y(Alignment::Center)
    .style(move |_| container::Style {
        background: Some(Background::Color(bg)),
        border: Border {
            color: border_color,
            width: borders::HAIRLINE,
            radius: radius::EXTRA_SMALL.into(),
        },
        ..container::Style::default()
    })
    .into();

    button(
        row![
            box_el,
            text(label)
                .size(cfg.scaled_font(TypographyRole::Body.spec().size))
                .color(c.text_primary),
        ]
        .spacing(spacing::SM)
        .align_y(Alignment::Center),
    )
    .padding(Padding::from(2.0))
    .style(move |_, status| {
        psm_theme::component_styles::button::style(
            &cfg_copy,
            ButtonVariant::Text,
            false,
            false,
            status,
        )
    })
    .on_press(on_press)
    .into()
}

pub fn ui_radio<'a, V, M: Clone + 'a>(
    cfg: &ThemeConfig,
    label: &'a str,
    value: V,
    selected: Option<V>,
    on_select: impl FnOnce(V) -> M + 'a,
) -> Element<'a, M>
where
    V: Copy + Eq + 'a,
{
    let cfg_copy = *cfg;
    radio(label, value, selected, on_select)
        .size(18.0)
        .spacing(spacing::SM)
        .text_size(cfg.scaled_font(TypographyRole::Body.spec().size))
        .style(move |_, status| radio_style(&cfg_copy, status))
        .into()
}

/// Animated toggle switch whose thumb slides continuously along `anim_t` (`0.0..=1.0`).
pub fn toggle_switch<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    label: &'a str,
    anim_t: f32,
    on_toggle: Option<M>,
) -> Element<'a, M> {
    let c = cfg.colors();
    let t = anim_t.clamp(0.0, 1.0);
    let track_w = 42.0_f32;
    let track_h = 22.0_f32;
    let thumb_d = 16.0_f32;
    let pad = 3.0_f32;
    let travel = track_w - thumb_d - pad * 2.0;
    let left_offset = pad + travel * t;
    let disabled = on_toggle.is_none();

    let track_bg = if disabled {
        c.surface_disabled
    } else {
        psm_theme::semantic::lerp_color(c.surface_interactive, c.accent, t)
    };
    let track_border = if disabled {
        c.border_subtle
    } else {
        psm_theme::semantic::lerp_color(c.border_strong, c.accent, t)
    };
    let thumb_color = if disabled {
        c.text_disabled
    } else if t > 0.5 {
        c.accent_foreground
    } else {
        c.text_primary
    };

    let track = container(
        row![
            Space::new().width(Length::Fixed(left_offset)),
            container(Space::new().width(thumb_d).height(thumb_d)).style(move |_| {
                container::Style {
                    background: Some(Background::Color(thumb_color)),
                    border: Border {
                        radius: radius::PILL.into(),
                        ..Border::default()
                    },
                    ..container::Style::default()
                }
            }),
        ]
        .align_y(Alignment::Center),
    )
    .width(Length::Fixed(track_w))
    .height(Length::Fixed(track_h))
    .align_y(Alignment::Center)
    .style(move |_| container::Style {
        background: Some(Background::Color(track_bg)),
        border: Border {
            color: track_border,
            width: borders::HAIRLINE,
            radius: radius::PILL.into(),
        },
        ..container::Style::default()
    });

    let cfg_copy = *cfg;
    let mut btn = button(
        row![
            track,
            text(label)
                .size(cfg.scaled_font(TypographyRole::Body.spec().size))
                .color(if disabled {
                    c.text_disabled
                } else {
                    c.text_primary
                }),
        ]
        .spacing(spacing::SM)
        .align_y(Alignment::Center),
    )
    .padding(Padding::from(2.0))
    .style(move |_, status| {
        psm_theme::component_styles::button::style(
            &cfg_copy,
            ButtonVariant::Text,
            false,
            false,
            status,
        )
    });

    if let Some(msg) = on_toggle {
        btn = btn.on_press(msg);
    }
    btn.into()
}

/// Pill-shaped segmented control for mutually exclusive compact choices.
pub fn segmented_control<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    options: &'a [&'a str],
    selected_idx: usize,
    on_select: impl Fn(usize) -> M + 'a,
) -> Element<'a, M> {
    let c = cfg.colors();
    let mut r = row![].spacing(2.0).align_y(Alignment::Center);
    for (idx, &opt) in options.iter().enumerate() {
        let active = idx == selected_idx;
        r = r.push(
            button(
                text(opt)
                    .font(inter(if active {
                        iced::font::Weight::Medium
                    } else {
                        iced::font::Weight::Normal
                    }))
                    .size(cfg.scaled_font(TypographyRole::Caption.spec().size))
                    .color(if active {
                        c.accent_foreground
                    } else {
                        c.text_secondary
                    }),
            )
            .padding(Padding::from([6.0, 12.0]))
            .style(move |_, status| {
                let bg = if active {
                    c.accent
                } else if matches!(status, button::Status::Hovered) {
                    c.surface_interactive
                } else {
                    iced::Color::TRANSPARENT
                };
                button::Style {
                    background: Some(Background::Color(bg)),
                    text_color: if active {
                        c.accent_foreground
                    } else {
                        c.text_secondary
                    },
                    border: Border {
                        radius: radius::PILL.into(),
                        ..Border::default()
                    },
                    ..button::Style::default()
                }
            })
            .on_press(on_select(idx)),
        );
    }

    let cfg_wrap = *cfg;
    container(r)
        .padding(Padding::from(3.0))
        .style(move |_| {
            let w = cfg_wrap.colors();
            container::Style {
                background: Some(Background::Color(w.background_secondary)),
                border: Border {
                    color: w.border_subtle,
                    width: borders::HAIRLINE,
                    radius: radius::PILL.into(),
                },
                ..container::Style::default()
            }
        })
        .into()
}

pub fn ui_slider<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    range: std::ops::RangeInclusive<f32>,
    value: f32,
    step: f32,
    on_change: impl Fn(f32) -> M + 'a,
) -> Element<'a, M> {
    let cfg_copy = *cfg;
    slider(range, value, on_change)
        .step(step)
        .style(move |_, status| slider_style(&cfg_copy, status))
        .into()
}

pub fn numeric_stepper<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    label: &'a str,
    value: i32,
    min: i32,
    max: i32,
    on_change: impl Fn(i32) -> M + 'a,
) -> Element<'a, M> {
    let c = cfg.colors();
    let cfg_copy = *cfg;
    let dec = (value > min).then(|| on_change((value - 1).max(min)));
    let inc = (value < max).then(|| on_change((value + 1).min(max)));
    row![
        text(label)
            .size(cfg.scaled_font(TypographyRole::Label.spec().size))
            .color(c.text_primary)
            .width(Length::Fill),
        icon_button(cfg, Icon::Minus, ButtonSize::Compact, "Decrease", dec),
        container(
            text(value.to_string())
                .size(cfg.scaled_font(TypographyRole::Body.spec().size))
                .color(c.text_primary),
        )
        .width(Length::Fixed(48.0))
        .align_x(Alignment::Center)
        .padding(Padding::from([4.0, 8.0]))
        .style(move |_| {
            psm_theme::component_styles::surface::material_style(
                &cfg_copy,
                psm_theme::MaterialVariant::OpaqueSurface,
            )
        }),
        icon_button(cfg, Icon::Plus, ButtonSize::Compact, "Increase", inc),
    ]
    .spacing(spacing::XS)
    .align_y(Alignment::Center)
    .into()
}

/// Interactive dropdown trigger + bounded scrollable option menu (searchable optional).
#[allow(clippy::too_many_arguments)]
pub fn dropdown<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    placeholder: &'a str,
    options: &'a [String],
    selected: Option<usize>,
    is_open: bool,
    search_query: Option<&'a str>,
    highlighted: Option<usize>,
    on_toggle_open: M,
    on_select: impl Fn(usize) -> M + 'a,
    on_search: Option<impl Fn(String) -> M + 'a>,
) -> Element<'a, M> {
    let c = cfg.colors();
    let cfg_copy = *cfg;
    let trigger_label = selected
        .and_then(|i| options.get(i))
        .map(String::as_str)
        .unwrap_or(placeholder);
    let trigger_color = if selected.is_some() {
        c.text_primary
    } else {
        c.text_muted
    };

    let trigger = button(
        row![
            text(trigger_label)
                .size(cfg.scaled_font(TypographyRole::Body.spec().size))
                .color(trigger_color)
                .width(Length::Fill),
            icon_sized(
                if is_open {
                    Icon::ChevronUp
                } else {
                    Icon::ChevronDown
                },
                15.0,
                c.text_secondary,
            ),
        ]
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding(Padding::from([spacing::SM, spacing::MD]))
    .style(move |_, status| {
        psm_theme::component_styles::button::style(
            &cfg_copy,
            ButtonVariant::Secondary,
            is_open,
            is_open,
            status,
        )
    })
    .on_press(on_toggle_open);

    if !is_open {
        return trigger.into();
    }

    let query_lower = search_query.unwrap_or("").trim().to_ascii_lowercase();
    let filtered: Vec<(usize, &String)> = options
        .iter()
        .enumerate()
        .filter(|(_, opt)| {
            query_lower.is_empty() || opt.to_ascii_lowercase().contains(&query_lower)
        })
        .collect();

    let mut menu = column![].spacing(2.0).width(Length::Fill);
    if let (Some(q), Some(search_fn)) = (search_query, on_search) {
        menu = menu.push(
            text_input("Search options...", q)
                .padding(Padding::from([6.0, 10.0]))
                .size(cfg.scaled_font(TypographyRole::Caption.spec().size))
                .style(move |_, status| text_input_style(&cfg_copy, InputStateKind::Normal, status))
                .on_input(search_fn),
        );
        menu = menu.push(
            text(format!("{} matching", filtered.len()))
                .size(cfg.scaled_font(11.0))
                .color(c.text_muted),
        );
    }

    if filtered.is_empty() {
        menu = menu.push(
            container(
                text("No matching options")
                    .size(cfg.scaled_font(TypographyRole::Caption.spec().size))
                    .color(c.text_muted),
            )
            .padding(Padding::from(spacing::SM)),
        );
    } else {
        let mut opts_col = column![].spacing(2.0).width(Length::Fill);
        for (idx, opt) in filtered {
            let is_sel = selected == Some(idx);
            let is_hi = highlighted == Some(idx);
            let bg = if is_sel {
                c.surface_selected
            } else if is_hi {
                with_alpha(c.accent, 0.14)
            } else {
                iced::Color::TRANSPARENT
            };
            opts_col = opts_col.push(
                button(
                    row![
                        text(opt.as_str())
                            .size(cfg.scaled_font(TypographyRole::BodySmall.spec().size))
                            .color(if is_sel { c.accent } else { c.text_primary })
                            .width(Length::Fill),
                        if is_sel {
                            icon_sized(Icon::Check, 14.0, c.accent)
                        } else {
                            Space::new().width(14.0).into()
                        },
                    ]
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding(Padding::from([6.0, 10.0]))
                .style(move |_, status| button::Style {
                    background: Some(Background::Color(
                        if matches!(status, button::Status::Hovered) && !is_sel {
                            c.surface_interactive
                        } else {
                            bg
                        },
                    )),
                    border: Border {
                        radius: radius::SMALL.into(),
                        ..Border::default()
                    },
                    ..button::Style::default()
                })
                .on_press(on_select(idx)),
            );
        }
        menu = menu.push(scrollable(opts_col).height(Length::Fixed(168.0)));
    }

    column![
        trigger,
        container(menu)
            .width(Length::Fill)
            .padding(Padding::from(spacing::XS))
            .style(move |_| {
                psm_theme::component_styles::surface::material_style(
                    &cfg_copy,
                    psm_theme::MaterialVariant::DropdownGlass,
                )
            }),
    ]
    .spacing(spacing::XS)
    .width(Length::Fill)
    .into()
}

/// Multi-select chip list backed by toggleable checkboxes.
pub fn multi_select<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    options: &'a [&'a str],
    selected: &'a [bool],
    on_toggle: impl Fn(usize, bool) -> M + 'a,
) -> Element<'a, M> {
    let cb = std::rc::Rc::new(on_toggle);
    let mut col = column![].spacing(spacing::XS);
    for (idx, &opt) in options.iter().enumerate() {
        let is_checked = selected.get(idx).copied().unwrap_or(false);
        let on_t = std::rc::Rc::clone(&cb);
        col = col.push(ui_checkbox(
            cfg,
            opt,
            is_checked,
            Some(move |v| on_t(idx, v)),
        ));
    }
    col.into()
}

/// Pure helper computing keyboard-moved dropdown highlight index.
pub fn next_highlight(current: Option<usize>, len: usize, down: bool) -> Option<usize> {
    if len == 0 {
        return None;
    }
    Some(match (current, down) {
        (None, true) => 0,
        (None, false) => len - 1,
        (Some(i), true) => (i + 1) % len,
        (Some(i), false) => (i + len - 1) % len,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dropdown_keyboard_navigation_wraps_cleanly() {
        assert_eq!(next_highlight(None, 3, true), Some(0));
        assert_eq!(next_highlight(Some(2), 3, true), Some(0));
        assert_eq!(next_highlight(Some(0), 3, false), Some(2));
        assert_eq!(next_highlight(None, 0, true), None);
    }

    #[test]
    fn tri_state_cycles() {
        assert_eq!(TriState::Unchecked.next(), TriState::Checked);
        assert_eq!(TriState::Indeterminate.next(), TriState::Checked);
        assert_eq!(TriState::Checked.next(), TriState::Unchecked);
    }
}
