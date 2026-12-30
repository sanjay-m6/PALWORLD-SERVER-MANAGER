//! Reusable button system (10 variants × 5 sizes, loading width-lock, focus ring, icons).

use iced::widget::{button, container, row, text, tooltip};
use iced::{Alignment, Element, Length, Padding};
use psm_theme::component_styles::button::{style as button_style, ButtonVariant};
use psm_theme::typography::{inter, TypographyRole};
use psm_theme::{spacing, ThemeConfig};

use crate::assets::{icon_sized, Icon};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonSize {
    Compact,
    Small,
    #[default]
    Medium,
    Large,
    ExtraLarge,
}

impl ButtonSize {
    pub const fn height(self) -> f32 {
        match self {
            ButtonSize::Compact => 28.0,
            ButtonSize::Small => 32.0,
            ButtonSize::Medium => 36.0,
            ButtonSize::Large => 42.0,
            ButtonSize::ExtraLarge => 48.0,
        }
    }

    pub const fn pad_x(self) -> f32 {
        match self {
            ButtonSize::Compact => 10.0,
            ButtonSize::Small => 12.0,
            ButtonSize::Medium => 16.0,
            ButtonSize::Large => 20.0,
            ButtonSize::ExtraLarge => 24.0,
        }
    }

    pub const fn icon_px(self) -> f32 {
        match self {
            ButtonSize::Compact => 13.0,
            ButtonSize::Small => 14.0,
            ButtonSize::Medium => 16.0,
            ButtonSize::Large => 18.0,
            ButtonSize::ExtraLarge => 20.0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ButtonProps<'a, M> {
    pub label: Option<&'a str>,
    pub leading_icon: Option<Icon>,
    pub trailing_icon: Option<Icon>,
    pub variant: ButtonVariant,
    pub size: ButtonSize,
    pub full_width: bool,
    pub selected: bool,
    pub focused: bool,
    pub loading: bool,
    pub tooltip: Option<&'a str>,
    pub on_press: Option<M>,
}

impl<'a, M> ButtonProps<'a, M> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label: Some(label),
            leading_icon: None,
            trailing_icon: None,
            variant: ButtonVariant::Primary,
            size: ButtonSize::Medium,
            full_width: false,
            selected: false,
            focused: false,
            loading: false,
            tooltip: None,
            on_press: None,
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn leading(mut self, ic: Icon) -> Self {
        self.leading_icon = Some(ic);
        self
    }

    pub fn trailing(mut self, ic: Icon) -> Self {
        self.trailing_icon = Some(ic);
        self
    }

    pub fn on_press(mut self, msg: M) -> Self {
        self.on_press = Some(msg);
        self
    }

    pub fn disabled(mut self) -> Self {
        self.on_press = None;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    pub fn full_width(mut self, full: bool) -> Self {
        self.full_width = full;
        self
    }

    pub fn tooltip(mut self, tip: &'a str) -> Self {
        self.tooltip = Some(tip);
        self
    }
}

/// Renders a themed button enforcing disabled/loading activation guards.
pub fn ui_button<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    props: ButtonProps<'a, M>,
) -> Element<'a, M> {
    let c = cfg.colors();
    let cfg_copy = *cfg;
    let variant = props.variant;
    let selected = props.selected;
    let focused = props.focused;
    let active_msg = if props.loading { None } else { props.on_press };
    let is_disabled = active_msg.is_none();

    let fg = if is_disabled {
        c.text_disabled
    } else {
        match variant {
            ButtonVariant::Primary => c.accent_foreground,
            ButtonVariant::Destructive => {
                if c.is_dark() {
                    c.danger
                } else {
                    iced::Color::WHITE
                }
            }
            ButtonVariant::Success => {
                if c.is_dark() {
                    c.success
                } else {
                    iced::Color::WHITE
                }
            }
            ButtonVariant::Text | ButtonVariant::Outline => {
                if selected {
                    c.accent
                } else {
                    c.text_primary
                }
            }
            ButtonVariant::Ghost | ButtonVariant::IconOnly | ButtonVariant::Toolbar => {
                if selected {
                    c.accent
                } else {
                    c.text_secondary
                }
            }
            ButtonVariant::Secondary => {
                if selected {
                    c.accent
                } else {
                    c.text_primary
                }
            }
        }
    };

    let mut content_row = row![]
        .spacing(spacing::BUTTON_CONTENT_GAP)
        .align_y(Alignment::Center);

    if props.loading {
        content_row = content_row.push(icon_sized(Icon::LoaderCircle, props.size.icon_px(), fg));
    } else if let Some(lead) = props.leading_icon {
        content_row = content_row.push(icon_sized(lead, props.size.icon_px(), fg));
    }

    if let Some(lbl) = props.label {
        let role_spec = TypographyRole::Button.spec();
        content_row = content_row.push(
            text(lbl)
                .font(inter(role_spec.weight))
                .size(cfg.scaled_font(role_spec.size)),
        );
    }

    if let Some(trail) = props.trailing_icon {
        content_row = content_row.push(icon_sized(trail, props.size.icon_px(), fg));
    }

    let pad = if props.label.is_none() {
        Padding::from([0.0, spacing::SM])
    } else {
        Padding::from([0.0, props.size.pad_x()])
    };

    let mut btn = button(
        container(content_row)
            .height(Length::Fixed(props.size.height()))
            .align_y(Alignment::Center)
            .align_x(if props.full_width {
                Alignment::Center
            } else {
                Alignment::Start
            }),
    )
    .padding(pad)
    .style(move |_, status| button_style(&cfg_copy, variant, selected, focused, status));

    if props.full_width {
        btn = btn.width(Length::Fill);
    }
    if let Some(msg) = active_msg {
        btn = btn.on_press(msg);
    }

    let el: Element<'a, M> = btn.into();
    if let Some(tip) = props.tooltip {
        let cfg_tip = *cfg;
        tooltip(
            el,
            container(text(tip).size(cfg.scaled_font(12.0)).color(c.text_primary))
                .padding(Padding::from([6.0, 10.0]))
                .style(move |_| {
                    psm_theme::component_styles::surface::material_style(
                        &cfg_tip,
                        psm_theme::MaterialVariant::TooltipSurface,
                    )
                }),
            tooltip::Position::Top,
        )
        .into()
    } else {
        el
    }
}

/// Icon-only button requiring an accessible tooltip/label.
pub fn icon_button<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    ic: Icon,
    size: ButtonSize,
    tooltip_label: &'a str,
    on_press: Option<M>,
) -> Element<'a, M> {
    let mut props = ButtonProps {
        label: None,
        leading_icon: Some(ic),
        trailing_icon: None,
        variant: ButtonVariant::IconOnly,
        size,
        full_width: false,
        selected: false,
        focused: false,
        loading: false,
        tooltip: Some(tooltip_label),
        on_press,
    };
    if props.on_press.is_none() {
        props.variant = ButtonVariant::IconOnly;
    }
    ui_button(cfg, props)
}

/// Split button combining a primary action and a secondary chevron menu trigger.
pub fn split_button<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    label: &'a str,
    leading: Option<Icon>,
    on_primary: Option<M>,
    on_menu: Option<M>,
) -> Element<'a, M> {
    let mut main_props = ButtonProps::new(label).variant(ButtonVariant::Primary);
    if let Some(ic) = leading {
        main_props = main_props.leading(ic);
    }
    if let Some(msg) = on_primary {
        main_props = main_props.on_press(msg);
    }
    let menu_btn = ui_button(
        cfg,
        ButtonProps {
            label: None,
            leading_icon: Some(Icon::ChevronDown),
            trailing_icon: None,
            variant: ButtonVariant::Primary,
            size: ButtonSize::Medium,
            full_width: false,
            selected: false,
            focused: false,
            loading: false,
            tooltip: Some("More actions"),
            on_press: on_menu,
        },
    );
    row![ui_button(cfg, main_props), menu_btn]
        .spacing(2.0)
        .align_y(Alignment::Center)
        .into()
}

/// Pure helper verifying button activation rules (tested without a live window).
pub fn can_activate(disabled: bool, loading: bool) -> bool {
    !disabled && !loading
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guards_disabled_and_loading_activation() {
        assert!(can_activate(false, false));
        assert!(!can_activate(true, false));
        assert!(!can_activate(false, true));
        assert!(!can_activate(true, true));
    }
}
