//! Phase 6 multi-step Server Creation & Existing Server Import Wizard views.
//!
//! Rendered strictly inside the existing Phase 4 application shell (`Route::CreateServer`).

pub mod branch_network;
pub mod completion;
pub mod directory;
pub mod gameplay_security;
pub mod identity;
pub mod import_views;
pub mod method;
pub mod remote;
pub mod review;
pub mod stepper;

use iced::widget::{column, container, mouse_area, opaque, row, scrollable, text, Space};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding};
use psm_theme::appearance::with_alpha;
use psm_theme::component_styles::button::ButtonVariant;
use psm_theme::component_styles::notification::FeedbackTone;
use psm_theme::typography::{inter, TypographyRole};
use psm_theme::{radius, spacing, MaterialVariant, ThemeConfig};
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::components::buttons::{icon_button, ui_button, ButtonProps, ButtonSize};
use psm_ui::components::overlays::inline_alert;
use psm_ui::components::surfaces::card;
use psm_ui::responsive::Breakpoint;

use crate::message::Message;
use crate::navigation::Route;
use crate::server_wizard::{config, WizardMessage, WizardStep};
use crate::state::AppState;

/// Main entry point for `Route::CreateServer` inside `views::shell::workspace::active_route_view`.
pub fn view(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let w = &state.wizard;
    let compact = state.shell.breakpoint == Breakpoint::Compact;

    let step_body: Element<'_, Message> = match w.step {
        WizardStep::SelectMethod => method::view(state),
        WizardStep::Identity => identity::view(state),
        WizardStep::Directory => directory::view(state),
        WizardStep::DetectExisting => import_views::detect_view(state),
        WizardStep::ImportReview => import_views::review_view(state),
        WizardStep::Branch => branch_network::branch_view(state),
        WizardStep::Network => branch_network::network_view(state),
        WizardStep::Gameplay => gameplay_security::gameplay_view(state),
        WizardStep::Security => gameplay_security::security_view(state),
        WizardStep::RemoteConnection => remote::view(state),
        WizardStep::FinalReview => review::view(state),
        WizardStep::Registering => completion::registering_view(state),
        WizardStep::Completed => completion::completed_view(state),
    };

    let mut form_col = column![].spacing(config::SECTION_GAP).width(Length::Fill);

    if let Some(ref err) = w.step_error {
        form_col = form_col.push(inline_alert(
            cfg,
            FeedbackTone::Danger,
            "Action Required",
            err.as_str(),
            None,
        ));
    }
    if let Some(ref err) = w.registration_error {
        form_col = form_col.push(inline_alert(
            cfg,
            FeedbackTone::Danger,
            "Registration Failed",
            err.as_str(),
            None,
        ));
    }
    if let Some(ref note) = w.status_notice {
        form_col = form_col.push(inline_alert(
            cfg,
            FeedbackTone::Info,
            "Notice",
            note.as_str(),
            None,
        ));
    }

    form_col = form_col.push(step_body);

    let main_card = card(
        cfg,
        container(form_col)
            .padding(Padding::from(if compact { 12.0 } else { 18.0 }))
            .width(Length::Fill),
    );

    let content_area: Element<'_, Message> =
        if matches!(w.step, WizardStep::Registering | WizardStep::Completed) {
            scrollable(container(main_card).width(Length::Fill).max_width(820.0))
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
        } else if compact {
            column![
                stepper::compact_header(state),
                scrollable(main_card)
                    .width(Length::Fill)
                    .height(Length::Fill),
            ]
            .spacing(spacing::MD)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
        } else {
            row![
                container(scrollable(stepper::sidebar_view(state)))
                    .width(Length::Fixed(config::STEPPER_WIDTH))
                    .height(Length::Fill),
                container(scrollable(main_card))
                    .width(Length::Fill)
                    .height(Length::Fill),
            ]
            .spacing(spacing::LG)
            .align_y(Alignment::Start)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
        };

    let footer = if matches!(w.step, WizardStep::Registering | WizardStep::Completed) {
        Space::new().height(0.0).into()
    } else {
        footer_bar(state, cfg, c.border_subtle)
    };

    container(
        column![content_area, footer]
            .spacing(spacing::MD)
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .max_width(config::MAX_CONTENT_WIDTH)
    .into()
}

fn footer_bar<'a>(
    state: &'a AppState,
    cfg: &ThemeConfig,
    border_color: Color,
) -> Element<'a, Message> {
    let w = &state.wizard;
    let is_final = w.step == WizardStep::FinalReview;
    let (idx, total) = w.step_index_in_mode();
    let cfg_copy = *cfg;

    let back_btn = if w.can_go_back() {
        ui_button(
            cfg,
            ButtonProps::new("Back")
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Medium)
                .leading(Icon::ChevronLeft)
                .on_press(Message::Wizard(WizardMessage::Back)),
        )
    } else {
        Space::new().width(0.0).into()
    };

    let primary_btn = if is_final {
        ui_button(
            cfg,
            ButtonProps::new(w.draft.mode.final_action_label())
                .variant(ButtonVariant::Primary)
                .size(ButtonSize::Medium)
                .leading(Icon::Check)
                .loading(w.submitting)
                .on_press(Message::Wizard(WizardMessage::SubmitRegistration)),
        )
    } else {
        ui_button(
            cfg,
            ButtonProps::new("Continue")
                .variant(ButtonVariant::Primary)
                .size(ButtonSize::Medium)
                .trailing(Icon::ChevronRight)
                .on_press(Message::Wizard(WizardMessage::Continue)),
        )
    };

    container(
        row![
            ui_button(
                cfg,
                ButtonProps::new("Cancel")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Medium)
                    .on_press(Message::Wizard(WizardMessage::RequestCancel(
                        Route::Dashboard,
                    ))),
            ),
            text(format!("Step {} of {total}", (idx + 1).min(total)))
                .size(cfg.scaled_font(12.0))
                .color(cfg.colors().text_muted),
            Space::new().width(Length::Fill),
            back_btn,
            primary_btn,
        ]
        .spacing(spacing::SM)
        .align_y(Alignment::Center)
        .width(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fixed(config::FOOTER_HEIGHT))
    .padding(Padding::from([0.0, spacing::LG]))
    .align_y(Alignment::Center)
    .style(move |_| {
        let mut s = psm_theme::component_styles::surface::material_style(
            &cfg_copy,
            MaterialVariant::ContentSurface,
        );
        s.border = Border {
            color: with_alpha(border_color, 0.8),
            width: 1.0,
            radius: radius::LARGE.into(),
        };
        s
    })
    .into()
}

/// Solid (`a = 1.0`) confirmation overlays owned by the wizard (prevents WGPU alpha ghosting).
pub fn overlay(state: &AppState) -> Option<Element<'_, Message>> {
    let w = &state.wizard;
    if w.discard_target.is_some() {
        return Some(confirm_overlay(
            &state.theme,
            "Discard server setup?",
            "Your entered configuration has not been registered yet. Discard this draft and leave the wizard?",
            "Continue editing",
            "Discard",
            ButtonVariant::Destructive,
            Message::Wizard(WizardMessage::CancelDiscard),
            Message::Wizard(WizardMessage::ConfirmDiscard),
        ));
    }
    if let Some(target_mode) = w.pending_method_switch {
        return Some(confirm_overlay(
            &state.theme,
            "Switch setup method?",
            &format!(
                "Switching to \"{}\" will clear directory and detection results for the current step while keeping compatible settings.",
                target_mode.label()
            ),
            "Keep current",
            "Switch method",
            ButtonVariant::Primary,
            Message::Wizard(WizardMessage::CancelMethodSwitch),
            Message::Wizard(WizardMessage::ConfirmMethodSwitch),
        ));
    }
    if let Some(target_preset) = w.pending_preset_overwrite {
        return Some(confirm_overlay(
            &state.theme,
            "Replace custom gameplay settings?",
            &format!(
                "Applying the \"{}\" preset will replace your custom XP, capture, and gather values. Passwords, ports, and paths are preserved.",
                target_preset.label()
            ),
            "Cancel",
            "Apply preset",
            ButtonVariant::Primary,
            Message::Wizard(WizardMessage::CancelPresetOverwrite),
            Message::Wizard(WizardMessage::ConfirmPresetOverwrite),
        ));
    }
    None
}

#[allow(clippy::too_many_arguments)]
fn confirm_overlay<'a>(
    cfg: &ThemeConfig,
    title: &'static str,
    body: &str,
    cancel_lbl: &'static str,
    confirm_lbl: &'static str,
    confirm_variant: ButtonVariant,
    on_cancel: Message,
    on_confirm: Message,
) -> Element<'a, Message> {
    let c = cfg.colors();
    let cfg_copy = *cfg;
    let body_owned = body.to_string();

    let panel = container(
        column![
            row![
                icon_sized(Icon::AlertTriangle, 18.0, c.warning),
                text(title)
                    .font(inter(iced::font::Weight::Semibold))
                    .size(cfg.scaled_font(TypographyRole::CardTitle.spec().size))
                    .color(c.text_primary)
                    .width(Length::Fill),
                icon_button(
                    cfg,
                    Icon::X,
                    ButtonSize::Compact,
                    "Close",
                    Some(on_cancel.clone())
                ),
            ]
            .spacing(spacing::SM)
            .align_y(Alignment::Center),
            text(body_owned)
                .size(cfg.scaled_font(12.5))
                .color(c.text_secondary),
            row![
                Space::new().width(Length::Fill),
                ui_button(
                    cfg,
                    ButtonProps::new(cancel_lbl)
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Small)
                        .on_press(on_cancel.clone()),
                ),
                ui_button(
                    cfg,
                    ButtonProps::new(confirm_lbl)
                        .variant(confirm_variant)
                        .size(ButtonSize::Small)
                        .on_press(on_confirm),
                ),
            ]
            .spacing(spacing::SM),
        ]
        .spacing(spacing::MD),
    )
    .width(Length::Fixed(460.0))
    .padding(Padding::from(spacing::XL))
    .style(move |_| {
        let mut s = psm_theme::component_styles::surface::material_style(
            &cfg_copy,
            MaterialVariant::ModalGlass,
        );
        s.background = Some(Background::Color(Color {
            a: 1.0,
            ..cfg_copy.colors().surface_elevated
        }));
        s.border = Border {
            color: with_alpha(c.border_strong, 0.85),
            width: 1.0,
            radius: radius::LARGE.into(),
        };
        s
    });

    mouse_area(
        container(opaque(panel))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .style(move |_| container::Style {
                background: Some(Background::Color(with_alpha(c.overlay_scrim, 0.62))),
                ..container::Style::default()
            }),
    )
    .on_press(on_cancel)
    .into()
}
