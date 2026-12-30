//! Accessible startup error & recovery view reusing Phase 2 `psm-ui` components.
//!
//! Displays calm, clear guidance without exposing raw secrets or silently deleting/replacing
//! user databases. Expandable technical details reveal sanitized diagnostics.

use iced::widget::{column, container, row, scrollable, text, Space};
use iced::{Alignment, Background, Border, Element, Length, Padding};
use psm_theme::appearance::with_alpha;
use psm_theme::component_styles::button::ButtonVariant;
use psm_theme::component_styles::notification::FeedbackTone;
use psm_theme::typography::{inter, jetbrains_mono, TypographyRole};
use psm_theme::{borders, radius, spacing, MaterialCapability, ThemeConfig};
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::components::buttons::{icon_button, ui_button, ButtonProps, ButtonSize};
use psm_ui::components::surfaces::expandable_section;
use psm_ui::responsive::wrap_layout;

use crate::startup::copy::{self, StartupLocale};
use crate::startup::recovery::StartupFailure;

/// Callback messages produced by the startup recovery screen.
pub struct RecoveryActions<M> {
    pub on_retry: M,
    pub on_copy_diagnostics: M,
    pub on_open_folder: M,
    pub on_continue_safe_mode: M,
    pub on_toggle_details: M,
    pub on_exit: M,
}

/// Read-only view model rendered by `views::startup_error::view`.
pub struct RecoveryViewModel<'a> {
    pub theme: &'a ThemeConfig,
    pub failure: &'a StartupFailure,
    pub locale: StartupLocale,
    pub app_version: &'a str,
    pub details_expanded: bool,
    pub diagnostics_copied: bool,
    pub safe_mode: bool,
    pub use_rounded_outer: bool,
}

/// Renders the startup recovery screen sized gracefully for the splash/expanded window.
pub fn view<'a, M: Clone + 'a>(
    vm: RecoveryViewModel<'a>,
    actions: RecoveryActions<M>,
) -> Element<'a, M> {
    let cfg = vm.theme;
    let failure = vm.failure;
    let locale = vm.locale;
    let app_version = vm.app_version;
    let details_expanded = vm.details_expanded;
    let diagnostics_copied = vm.diagnostics_copied;
    let safe_mode = vm.safe_mode;
    let use_rounded_outer = vm.use_rounded_outer;
    let c = cfg.colors();
    let copy = copy::strings(locale);
    let is_hc = cfg.effective_mode() == psm_theme::AppearanceMode::HighContrast;
    let is_opaque = matches!(
        cfg.material_capability(),
        MaterialCapability::Level4OpaqueFallback
    );
    let corner_radius = if use_rounded_outer {
        radius::DIALOG
    } else {
        0.0
    };

    let border_color = if is_hc {
        c.border_strong
    } else if is_opaque {
        c.border_default
    } else {
        with_alpha(c.danger, 0.35)
    };

    let tone_color = FeedbackTone::Danger.color(cfg);
    let icon_badge = container(icon_sized(Icon::AlertTriangle, 24.0, tone_color))
        .width(Length::Fixed(48.0))
        .height(Length::Fixed(48.0))
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .style(move |_| container::Style {
            background: Some(Background::Color(with_alpha(tone_color, 0.14))),
            border: Border {
                color: with_alpha(tone_color, 0.40),
                width: borders::HAIRLINE,
                radius: radius::LARGE.into(),
            },
            ..container::Style::default()
        });

    let header = row![
        icon_badge,
        column![
            text(&failure.title)
                .font(inter(iced::font::Weight::Semibold))
                .size(cfg.scaled_font(TypographyRole::SectionTitle.spec().size))
                .color(c.text_primary),
            text(format!(
                "Palworld Server Manager · v{app_version} · {}",
                failure.kind.code()
            ))
            .font(jetbrains_mono(iced::font::Weight::Normal))
            .size(cfg.scaled_font(11.0))
            .color(c.text_muted),
        ]
        .spacing(spacing::XS)
        .width(Length::Fill),
        icon_button(
            cfg,
            Icon::X,
            ButtonSize::Small,
            copy.close_tooltip,
            Some(actions.on_exit.clone()),
        ),
    ]
    .spacing(spacing::MD)
    .align_y(Alignment::Start);

    let description = text(&failure.description)
        .font(inter(iced::font::Weight::Normal))
        .size(cfg.scaled_font(TypographyRole::Body.spec().size))
        .color(c.text_secondary);

    let mut action_items: Vec<Element<'a, M>> = Vec::new();
    if failure.can_retry {
        action_items.push(ui_button(
            cfg,
            ButtonProps::new(copy.action_retry)
                .variant(ButtonVariant::Primary)
                .size(ButtonSize::Small)
                .leading(Icon::RefreshCw)
                .on_press(actions.on_retry),
        ));
    }
    if failure.can_continue_safe_mode && !safe_mode {
        action_items.push(ui_button(
            cfg,
            ButtonProps::new(copy.action_continue_safe_mode)
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Small)
                .leading(Icon::Shield)
                .on_press(actions.on_continue_safe_mode),
        ));
    }
    action_items.push(ui_button(
        cfg,
        ButtonProps::new(if diagnostics_copied {
            copy.action_copied
        } else {
            copy.action_copy_diagnostics
        })
        .variant(ButtonVariant::Outline)
        .size(ButtonSize::Small)
        .leading(if diagnostics_copied {
            Icon::Check
        } else {
            Icon::Copy
        })
        .on_press(actions.on_copy_diagnostics),
    ));
    if failure.can_open_data_folder {
        action_items.push(ui_button(
            cfg,
            ButtonProps::new(copy.action_open_folder)
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Small)
                .leading(Icon::FolderOpen)
                .on_press(actions.on_open_folder),
        ));
    }
    action_items.push(ui_button(
        cfg,
        ButtonProps::new(copy.action_exit)
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Small)
            .on_press(actions.on_exit),
    ));

    let diag_text = failure.format_diagnostics(app_version, safe_mode);
    let details_body = container(
        scrollable(
            text(diag_text)
                .font(jetbrains_mono(iced::font::Weight::Normal))
                .size(cfg.scaled_font(11.0))
                .color(c.text_secondary),
        )
        .height(Length::Fixed(148.0)),
    )
    .width(Length::Fill)
    .padding(Padding::from(spacing::SM))
    .style(move |_| container::Style {
        background: Some(Background::Color(c.background_secondary)),
        border: Border {
            color: c.border_subtle,
            width: borders::HAIRLINE,
            radius: radius::SMALL.into(),
        },
        ..container::Style::default()
    });

    let details = expandable_section(
        cfg,
        copy.details_toggle,
        details_expanded,
        actions.on_toggle_details,
        details_body,
    );

    let body = column![
        header,
        description,
        wrap_layout(action_items, spacing::SM),
        details,
        Space::new().height(Length::Fill),
    ]
    .spacing(spacing::MD)
    .width(Length::Fill)
    .height(Length::Fill);

    container(scrollable(body).width(Length::Fill).height(Length::Fill))
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding::from(spacing::XXL))
        .style(move |_| container::Style {
            background: Some(Background::Color(c.background)),
            text_color: Some(c.text_primary),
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
        })
        .into()
}
