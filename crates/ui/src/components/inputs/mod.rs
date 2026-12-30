//! Input and form components with validation, password toggle, port/number bounds, and copy actions.

use iced::widget::{button, column, container, row, text, text_input};
use iced::{Alignment, Element, Length, Padding};
use psm_theme::component_styles::button::ButtonVariant;
use psm_theme::component_styles::input::{text_input_style, InputStateKind};
use psm_theme::typography::{inter, jetbrains_mono, TypographyRole};
use psm_theme::{spacing, ThemeConfig};

use crate::assets::{icon_sized, Icon};
use crate::components::buttons::{icon_button, ui_button, ButtonProps, ButtonSize};

/// Pure validation helper for standard TCP/UDP port numbers (1..=65535).
pub fn validate_port_input(raw: &str) -> Result<u16, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Port is required (1–65535).".to_string());
    }
    match trimmed.parse::<u16>() {
        Ok(0) => Err("Port must be between 1 and 65535.".to_string()),
        Ok(p) => Ok(p),
        Err(_) => Err("Enter a valid port number (1–65535).".to_string()),
    }
}

/// Pure validation helper for bounded integer fields while preserving partial edit states.
pub fn validate_number_input(raw: &str, min: i64, max: i64) -> Result<i64, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "-" {
        return Err(format!("Enter a number between {min} and {max}."));
    }
    let val = trimmed
        .parse::<i64>()
        .map_err(|_| format!("Invalid integer (range {min}–{max})."))?;
    if val < min || val > max {
        return Err(format!("Value must be between {min} and {max}."));
    }
    Ok(val)
}

#[derive(Debug, Clone)]
pub struct FormFieldProps<'a> {
    pub label: &'a str,
    pub required: bool,
    pub helper: Option<&'a str>,
    pub error: Option<String>,
    pub success: Option<&'a str>,
}

pub fn form_field<'a, M: 'a>(
    cfg: &ThemeConfig,
    props: FormFieldProps<'a>,
    control: impl Into<Element<'a, M>>,
) -> Element<'a, M> {
    let c = cfg.colors();
    let lbl_spec = TypographyRole::Label.spec();
    let mut header = row![text(props.label)
        .font(inter(lbl_spec.weight))
        .size(cfg.scaled_font(lbl_spec.size))
        .color(c.text_primary)]
    .spacing(4.0);
    if props.required {
        header = header.push(text("*").color(c.danger).size(cfg.scaled_font(13.0)));
    }

    let mut col = column![header, control.into()]
        .spacing(spacing::XS)
        .width(Length::Fill);

    if let Some(err) = props.error {
        col = col.push(validation_message_owned(cfg, err, true));
    } else if let Some(ok) = props.success {
        col = col.push(validation_message(cfg, ok, false));
    } else if let Some(helper) = props.helper {
        col = col.push(
            text(helper)
                .size(cfg.scaled_font(TypographyRole::Caption.spec().size))
                .color(c.text_muted),
        );
    }
    col.into()
}

pub fn form_section<'a, M: 'a>(
    cfg: &ThemeConfig,
    title: &'a str,
    description: Option<&'a str>,
    body: impl Into<Element<'a, M>>,
) -> Element<'a, M> {
    let c = cfg.colors();
    let spec = TypographyRole::CardTitle.spec();
    let mut col = column![text(title)
        .font(inter(spec.weight))
        .size(cfg.scaled_font(spec.size))
        .color(c.text_primary)]
    .spacing(spacing::FORM_FIELD_GAP)
    .width(Length::Fill);
    if let Some(desc) = description {
        col = col.push(
            text(desc)
                .size(cfg.scaled_font(TypographyRole::BodySmall.spec().size))
                .color(c.text_secondary),
        );
    }
    col.push(body.into()).into()
}

pub fn validation_message<'a, M: 'a>(
    cfg: &ThemeConfig,
    msg: &'a str,
    is_error: bool,
) -> Element<'a, M> {
    validation_message_owned(cfg, msg.to_string(), is_error)
}

pub fn validation_message_owned<'a, M: 'a>(
    cfg: &ThemeConfig,
    msg: String,
    is_error: bool,
) -> Element<'a, M> {
    let c = cfg.colors();
    let color = if is_error { c.danger } else { c.success };
    let ic = if is_error {
        Icon::CircleX
    } else {
        Icon::CircleCheck
    };
    row![
        icon_sized(ic, 13.0, color),
        text(msg)
            .size(cfg.scaled_font(TypographyRole::Caption.spec().size))
            .color(color),
    ]
    .spacing(6.0)
    .align_y(Alignment::Center)
    .into()
}

pub fn styled_text_input<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    placeholder: &'a str,
    value: &'a str,
    kind: InputStateKind,
    on_input: Option<impl Fn(String) -> M + 'a>,
) -> Element<'a, M> {
    let cfg_copy = *cfg;
    let mut input = text_input(placeholder, value)
        .padding(Padding::from([spacing::SM, spacing::MD]))
        .size(cfg.scaled_font(TypographyRole::Body.spec().size))
        .style(move |_, status| text_input_style(&cfg_copy, kind, status));
    if let Some(handler) = on_input {
        input = input.on_input(handler);
    }
    input.into()
}

pub fn password_input<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    placeholder: &'a str,
    value: &'a str,
    revealed: bool,
    on_input: impl Fn(String) -> M + 'a,
    on_toggle_reveal: M,
) -> Element<'a, M> {
    let cfg_copy = *cfg;
    let input = text_input(placeholder, value)
        .secure(!revealed)
        .padding(Padding::from([spacing::SM, spacing::MD]))
        .size(cfg.scaled_font(TypographyRole::Body.spec().size))
        .style(move |_, status| text_input_style(&cfg_copy, InputStateKind::Normal, status))
        .on_input(on_input);

    let toggle_ic = if revealed { Icon::EyeOff } else { Icon::Eye };
    let tip = if revealed {
        "Hide password"
    } else {
        "Show password"
    };
    row![
        input.width(Length::Fill),
        icon_button(
            cfg,
            toggle_ic,
            ButtonSize::Medium,
            tip,
            Some(on_toggle_reveal)
        ),
    ]
    .spacing(spacing::XS)
    .align_y(Alignment::Center)
    .into()
}

pub fn search_input<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    placeholder: &'a str,
    value: &'a str,
    on_input: impl Fn(String) -> M + 'a,
    on_clear: Option<M>,
) -> Element<'a, M> {
    let c = cfg.colors();
    let cfg_copy = *cfg;
    let mut r = row![
        icon_sized(Icon::Search, 15.0, c.text_muted),
        text_input(placeholder, value)
            .padding(Padding::from([spacing::SM, spacing::SM]))
            .size(cfg.scaled_font(TypographyRole::Body.spec().size))
            .style(move |_, status| text_input_style(&cfg_copy, InputStateKind::Normal, status))
            .on_input(on_input)
            .width(Length::Fill),
    ]
    .spacing(spacing::XS)
    .align_y(Alignment::Center);

    if !value.is_empty() {
        if let Some(clear_msg) = on_clear {
            r = r.push(icon_button(
                cfg,
                Icon::X,
                ButtonSize::Compact,
                "Clear search",
                Some(clear_msg),
            ));
        }
    }
    r.into()
}

/// Path display with browse action message (never opens OS dialogs directly inside `psm-ui`).
pub fn path_input<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    value: &'a str,
    placeholder: &'a str,
    on_input: impl Fn(String) -> M + 'a,
    on_browse: M,
) -> Element<'a, M> {
    row![
        styled_text_input(
            cfg,
            placeholder,
            value,
            InputStateKind::Normal,
            Some(on_input)
        ),
        ui_button(
            cfg,
            ButtonProps::new("Browse")
                .variant(ButtonVariant::Secondary)
                .leading(Icon::FolderOpen)
                .on_press(on_browse),
        ),
    ]
    .spacing(spacing::SM)
    .align_y(Alignment::Center)
    .into()
}

/// Read-only monospace value with a copy trigger message.
pub fn copyable_value<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    label: &'a str,
    value: &'a str,
    on_copy: M,
) -> Element<'a, M> {
    let c = cfg.colors();
    let cfg_copy = *cfg;
    container(
        row![
            text(label)
                .size(cfg.scaled_font(TypographyRole::Caption.spec().size))
                .color(c.text_secondary),
            text(value)
                .font(jetbrains_mono(iced::font::Weight::Normal))
                .size(cfg.scaled_font(TypographyRole::Monospace.spec().size))
                .color(c.text_primary)
                .width(Length::Fill),
            button(icon_sized(Icon::Copy, 14.0, c.text_secondary))
                .padding(Padding::from(spacing::XS))
                .style(move |_, status| {
                    psm_theme::component_styles::button::style(
                        &cfg_copy,
                        ButtonVariant::IconOnly,
                        false,
                        false,
                        status,
                    )
                })
                .on_press(on_copy),
        ]
        .spacing(spacing::SM)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding(Padding::from([spacing::SM, spacing::MD]))
    .style(move |_| {
        psm_theme::component_styles::surface::material_style(
            &cfg_copy,
            psm_theme::MaterialVariant::OpaqueSurface,
        )
    })
    .into()
}

pub fn readonly_input<'a, M: 'a>(cfg: &ThemeConfig, value: &'a str) -> Element<'a, M> {
    let c = cfg.colors();
    let cfg_copy = *cfg;
    container(
        text(value)
            .size(cfg.scaled_font(TypographyRole::Body.spec().size))
            .color(c.text_secondary),
    )
    .width(Length::Fill)
    .padding(Padding::from([spacing::SM, spacing::MD]))
    .style(move |_| {
        let mut s = psm_theme::component_styles::surface::material_style(
            &cfg_copy,
            psm_theme::MaterialVariant::OpaqueSurface,
        );
        s.background = Some(iced::Background::Color(c.surface_disabled));
        s
    })
    .into()
}

pub fn input_with_action<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    placeholder: &'a str,
    value: &'a str,
    action_label: &'a str,
    on_input: impl Fn(String) -> M + 'a,
    on_action: M,
) -> Element<'a, M> {
    row![
        styled_text_input(
            cfg,
            placeholder,
            value,
            InputStateKind::Normal,
            Some(on_input)
        ),
        ui_button(
            cfg,
            ButtonProps::new(action_label)
                .variant(ButtonVariant::Secondary)
                .on_press(on_action),
        ),
    ]
    .spacing(spacing::SM)
    .align_y(Alignment::Center)
    .into()
}

pub fn number_input<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    value: &'a str,
    min: i64,
    max: i64,
    on_input: impl Fn(String) -> M + 'a,
    on_step_down: Option<M>,
    on_step_up: Option<M>,
) -> Element<'a, M> {
    let kind = if value.is_empty() || validate_number_input(value, min, max).is_ok() {
        InputStateKind::Normal
    } else {
        InputStateKind::Error
    };
    row![
        icon_button(
            cfg,
            Icon::Minus,
            ButtonSize::Medium,
            "Decrease value",
            on_step_down
        ),
        styled_text_input(cfg, "", value, kind, Some(on_input)),
        icon_button(
            cfg,
            Icon::Plus,
            ButtonSize::Medium,
            "Increase value",
            on_step_up
        ),
    ]
    .spacing(spacing::XS)
    .align_y(Alignment::Center)
    .into()
}

pub fn port_input<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    value: &'a str,
    on_input: impl Fn(String) -> M + 'a,
) -> Element<'a, M> {
    let kind = if value.is_empty() {
        InputStateKind::Normal
    } else if validate_port_input(value).is_ok() {
        InputStateKind::Success
    } else {
        InputStateKind::Error
    };
    styled_text_input(cfg, "8211", value, kind, Some(on_input))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_port_boundaries() {
        assert_eq!(validate_port_input("8211"), Ok(8211));
        assert_eq!(validate_port_input("65535"), Ok(65535));
        assert!(validate_port_input("0").is_err());
        assert!(validate_port_input("65536").is_err());
        assert!(validate_port_input("").is_err());
        assert!(validate_port_input("abc").is_err());
    }

    #[test]
    fn validates_number_bounds_and_partial_states() {
        assert_eq!(validate_number_input("32", 1, 64), Ok(32));
        assert!(validate_number_input("-", -10, 10).is_err());
        assert!(validate_number_input("100", 1, 64).is_err());
    }
}
