//! Step 1 — Three prominent selectable setup method cards (`14px` radius).

use iced::widget::{button, column, container, row, text, Space};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding};
use psm_theme::appearance::with_alpha;
use psm_theme::typography::{inter, TypographyRole};
use psm_theme::{radius, spacing, MaterialVariant, ThemeConfig};
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::responsive::Breakpoint;

use crate::message::Message;
use crate::server_wizard::{config, WizardMessage, WizardMode};
use crate::state::AppState;

pub fn view(state: &AppState) -> Element<'_, Message> {
    let cfg = &state.theme;
    let c = cfg.colors();
    let selected = state.wizard.draft.mode;
    let compact = state.shell.breakpoint == Breakpoint::Compact;

    let cards = vec![
        method_card(
            cfg,
            Icon::Plus,
            "Create New Server",
            "Configure a new Palworld dedicated server and prepare it for installation.",
            &[
                "Fresh directory validation",
                "Port conflict check & presets",
                "Installs separately after setup",
            ],
            selected == WizardMode::CreateLocal,
            WizardMode::CreateLocal,
        ),
        method_card(
            cfg,
            Icon::FolderOpen,
            "Import Existing Server",
            "Register an existing Palworld server while preserving its worlds and configuration.",
            &[
                "Strictly read-only detection",
                "Reads PalWorldSettings.ini",
                "Prevents duplicate records",
            ],
            selected == WizardMode::ImportExisting,
            WizardMode::ImportExisting,
        ),
        method_card(
            cfg,
            Icon::Network,
            "Connect Remote Server",
            "Register an existing remote server using supported management interfaces.",
            &[
                "No local folder required",
                "Optional REST API probe",
                "Local process actions disabled",
            ],
            selected == WizardMode::RegisterRemote,
            WizardMode::RegisterRemote,
        ),
    ];

    let layout: Element<'_, Message> = if compact {
        let mut col = column![].spacing(spacing::MD);
        for card in cards {
            col = col.push(card);
        }
        col.into()
    } else {
        let mut r = row![].spacing(spacing::MD).width(Length::Fill);
        for card in cards {
            r = r.push(container(card).width(Length::FillPortion(1)));
        }
        r.into()
    };

    column![
        text("Choose Setup Method")
            .font(inter(iced::font::Weight::Semibold))
            .size(cfg.scaled_font(TypographyRole::SectionTitle.spec().size))
            .color(c.text_primary),
        text("Registration saves server metadata in SQLite only. It never downloads SteamCMD, modifies firewall rules, or alters existing worlds.")
            .size(cfg.scaled_font(12.5))
            .color(c.text_secondary),
        Space::new().height(4.0),
        layout,
    ]
    .spacing(spacing::SM)
    .width(Length::Fill)
    .into()
}

fn method_card<'a>(
    cfg: &ThemeConfig,
    ic: Icon,
    title: &'static str,
    description: &'static str,
    bullets: &[&'static str],
    selected: bool,
    mode: WizardMode,
) -> Element<'a, Message> {
    let c = cfg.colors();
    let cfg_copy = *cfg;

    let mut features = column![].spacing(5.0);
    for &b in bullets {
        features = features.push(
            row![
                icon_sized(
                    Icon::Check,
                    12.0,
                    if selected { c.accent } else { c.text_muted }
                ),
                text(b).size(cfg.scaled_font(11.5)).color(c.text_secondary),
            ]
            .spacing(6.0)
            .align_y(Alignment::Center),
        );
    }

    let inner = column![
        row![
            container(icon_sized(
                ic,
                20.0,
                if selected { c.accent } else { c.text_secondary }
            ))
            .width(Length::Fixed(40.0))
            .height(Length::Fixed(40.0))
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .style(move |_| container::Style {
                background: Some(Background::Color(if selected {
                    with_alpha(c.accent, 0.16)
                } else {
                    with_alpha(c.background_secondary, 0.85)
                })),
                border: Border {
                    color: if selected {
                        with_alpha(c.accent, 0.45)
                    } else {
                        with_alpha(c.border_default, 0.45)
                    },
                    width: 1.0,
                    radius: radius::MEDIUM.into(),
                },
                ..container::Style::default()
            }),
            Space::new().width(Length::Fill),
            if selected {
                container(
                    row![
                        icon_sized(Icon::CircleCheck, 12.0, c.accent),
                        text("Selected").size(cfg.scaled_font(10.5)).color(c.accent),
                    ]
                    .spacing(4.0)
                    .align_y(Alignment::Center),
                )
                .padding(Padding::from([3.0, 8.0]))
                .style(move |_| container::Style {
                    background: Some(Background::Color(with_alpha(c.accent, 0.14))),
                    border: Border {
                        color: with_alpha(c.accent, 0.45),
                        width: 1.0,
                        radius: radius::PILL.into(),
                    },
                    ..container::Style::default()
                })
                .into()
            } else {
                Element::from(Space::new().width(0.0))
            },
        ]
        .align_y(Alignment::Center),
        text(title)
            .font(inter(iced::font::Weight::Semibold))
            .size(cfg.scaled_font(14.5))
            .color(c.text_primary),
        text(description)
            .size(cfg.scaled_font(12.0))
            .color(c.text_secondary),
        container(Space::new().width(Length::Fill).height(Length::Fixed(1.0))).style(move |_| {
            container::Style {
                background: Some(Background::Color(with_alpha(c.border_subtle, 0.65))),
                ..container::Style::default()
            }
        }),
        features,
    ]
    .spacing(12.0)
    .width(Length::Fill);

    button(
        container(inner)
            .width(Length::Fill)
            .padding(Padding::from(18.0)),
    )
    .width(Length::Fill)
    .padding(0)
    .style(move |_, status| {
        let base = psm_theme::component_styles::surface::material_style(
            &cfg_copy,
            MaterialVariant::ContentSurface,
        );
        button::Style {
            background: Some(Background::Color(if selected {
                with_alpha(c.accent, 0.08)
            } else {
                match status {
                    button::Status::Hovered => with_alpha(c.surface_interactive, 0.72),
                    _ => base
                        .background
                        .and_then(|b| match b {
                            Background::Color(col) => Some(col),
                            _ => None,
                        })
                        .unwrap_or(Color::TRANSPARENT),
                }
            })),
            border: Border {
                color: if selected {
                    c.accent
                } else if matches!(status, button::Status::Hovered) {
                    with_alpha(c.accent, 0.5)
                } else {
                    with_alpha(c.border_default, 0.5)
                },
                width: if selected { 1.5 } else { 1.0 },
                radius: config::METHOD_CARD_RADIUS.into(),
            },
            text_color: c.text_primary,
            ..button::Style::default()
        }
    })
    .on_press(Message::Wizard(WizardMessage::SelectMode(mode)))
    .into()
}
