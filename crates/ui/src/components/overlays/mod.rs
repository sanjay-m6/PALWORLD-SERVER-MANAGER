//! Overlays, dialogs, destructive confirmations, toasts, bounded toast stack, banners, and menus.

use std::collections::VecDeque;

use iced::widget::{button, column, container, opaque, row, scrollable, stack, text, Space};
use iced::{Alignment, Background, Border, Element, Length, Padding};
use psm_theme::component_styles::button::ButtonVariant;
use psm_theme::component_styles::notification::{alert_container, toast_container, FeedbackTone};
use psm_theme::typography::{inter, TypographyRole};
use psm_theme::{borders, radius, spacing, MaterialVariant, ThemeConfig};

use crate::assets::{icon_sized, Icon};
use crate::components::buttons::{icon_button, ui_button, ButtonProps, ButtonSize};

/// Maximum number of visible simultaneous toasts.
pub const MAX_VISIBLE_TOASTS: usize = 5;

#[derive(Debug, Clone)]
pub struct ToastItem {
    pub id: u64,
    pub tone: FeedbackTone,
    pub title: String,
    pub message: String,
    pub persistent: bool,
    pub remaining_ms: u64,
}

#[derive(Debug, Default)]
pub struct ToastQueue {
    items: VecDeque<ToastItem>,
    next_id: u64,
}

impl ToastQueue {
    pub fn push(
        &mut self,
        tone: FeedbackTone,
        title: impl Into<String>,
        message: impl Into<String>,
    ) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        let persistent = matches!(tone, FeedbackTone::Danger);
        let item = ToastItem {
            id,
            tone,
            title: title.into(),
            message: message.into(),
            persistent,
            remaining_ms: if persistent { 0 } else { 5_000 },
        };
        if self.items.len() >= MAX_VISIBLE_TOASTS {
            // Evict oldest non-critical toast first.
            if let Some(pos) = self.items.iter().position(|t| !t.persistent) {
                self.items.remove(pos);
            } else {
                self.items.pop_front();
            }
        }
        self.items.push_back(item);
        id
    }

    pub fn dismiss(&mut self, id: u64) {
        self.items.retain(|t| t.id != id);
    }

    pub fn tick(&mut self, elapsed_ms: u64, hovered_id: Option<u64>) {
        self.items.retain_mut(|t| {
            if t.persistent || hovered_id == Some(t.id) {
                return true;
            }
            t.remaining_ms = t.remaining_ms.saturating_sub(elapsed_ms);
            t.remaining_ms > 0
        });
    }

    pub fn items(&self) -> &VecDeque<ToastItem> {
        &self.items
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

pub fn inline_alert<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    tone: FeedbackTone,
    title: &'a str,
    body: &'a str,
    action: Option<(&'a str, M)>,
) -> Element<'a, M> {
    let c = cfg.colors();
    let fg = tone.color(cfg);
    let ic = match tone {
        FeedbackTone::Success => Icon::CircleCheck,
        FeedbackTone::Warning => Icon::AlertTriangle,
        FeedbackTone::Danger => Icon::CircleX,
        FeedbackTone::Info | FeedbackTone::Neutral => Icon::Info,
    };
    let mut content = column![
        text(title)
            .font(inter(iced::font::Weight::Semibold))
            .size(cfg.scaled_font(TypographyRole::Label.spec().size))
            .color(fg),
        text(body)
            .size(cfg.scaled_font(TypographyRole::BodySmall.spec().size))
            .color(c.text_primary),
    ]
    .spacing(2.0)
    .width(Length::Fill);

    if let Some((lbl, msg)) = action {
        content = content.push(ui_button(
            cfg,
            ButtonProps::new(lbl)
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Compact)
                .on_press(msg),
        ));
    }

    let cfg_copy = *cfg;
    container(
        row![icon_sized(ic, 18.0, fg), content]
            .spacing(spacing::MD)
            .align_y(Alignment::Start),
    )
    .width(Length::Fill)
    .padding(Padding::from(spacing::MD))
    .style(move |_| alert_container(&cfg_copy, tone))
    .into()
}

pub fn toast_card<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    item: &'a ToastItem,
    on_dismiss: M,
) -> Element<'a, M> {
    let c = cfg.colors();
    let fg = item.tone.color(cfg);
    let cfg_copy = *cfg;
    container(
        row![
            icon_sized(
                match item.tone {
                    FeedbackTone::Success => Icon::CircleCheck,
                    FeedbackTone::Warning => Icon::AlertTriangle,
                    FeedbackTone::Danger => Icon::CircleX,
                    _ => Icon::Info,
                },
                16.0,
                fg,
            ),
            column![
                text(&item.title)
                    .font(inter(iced::font::Weight::Semibold))
                    .size(cfg.scaled_font(TypographyRole::Label.spec().size))
                    .color(c.text_primary),
                text(&item.message)
                    .size(cfg.scaled_font(TypographyRole::Caption.spec().size))
                    .color(c.text_secondary),
            ]
            .spacing(2.0)
            .width(Length::Fill),
            icon_button(
                cfg,
                Icon::X,
                ButtonSize::Compact,
                "Dismiss notification",
                Some(on_dismiss)
            ),
        ]
        .spacing(spacing::SM)
        .align_y(Alignment::Start),
    )
    .width(Length::Fixed(340.0))
    .padding(Padding::from(spacing::MD))
    .style(move |_| toast_container(&cfg_copy, item.tone))
    .into()
}

pub fn toast_stack<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    queue: &'a ToastQueue,
    on_dismiss: impl Fn(u64) -> M + 'a,
) -> Element<'a, M> {
    let mut col = column![].spacing(spacing::SM);
    for item in queue.items().iter().rev().take(MAX_VISIBLE_TOASTS) {
        col = col.push(toast_card(cfg, item, on_dismiss(item.id)));
    }
    col.into()
}

/// Modal overlay blocking pointer click-through with optional backdrop dismissal.
pub fn modal_overlay<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    base: impl Into<Element<'a, M>>,
    dialog_content: impl Into<Element<'a, M>>,
    max_width: f32,
    on_backdrop_dismiss: Option<M>,
) -> Element<'a, M> {
    let c = cfg.colors();
    let cfg_copy = *cfg;
    let card = container(dialog_content)
        .width(Length::Fill)
        .max_width(max_width)
        .padding(Padding::from(spacing::XL))
        .style(move |_| {
            psm_theme::component_styles::surface::material_style(
                &cfg_copy,
                MaterialVariant::ModalGlass,
            )
        });

    let backdrop_body = container(opaque(card))
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding::from(spacing::LG))
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .style(move |_| container::Style {
            background: Some(Background::Color(c.overlay_scrim)),
            ..container::Style::default()
        });

    let overlay_layer: Element<'a, M> = if let Some(dismiss_msg) = on_backdrop_dismiss {
        button(backdrop_body)
            .padding(0)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_, _| button::Style {
                background: None,
                border: Border::default(),
                ..button::Style::default()
            })
            .on_press(dismiss_msg)
            .into()
    } else {
        opaque(backdrop_body)
    };

    stack![base.into(), overlay_layer].into()
}

pub fn confirmation_dialog<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    title: &'a str,
    description: &'a str,
    destructive: bool,
    confirm_label: &'a str,
    on_cancel: M,
    on_confirm: M,
) -> Element<'a, M> {
    let c = cfg.colors();
    let title_spec = TypographyRole::SectionTitle.spec();
    let icon_color = if destructive { c.danger } else { c.accent };
    let ic = if destructive {
        Icon::AlertTriangle
    } else {
        Icon::HelpCircle
    };

    column![
        row![
            icon_sized(ic, 22.0, icon_color),
            text(title)
                .font(inter(title_spec.weight))
                .size(cfg.scaled_font(title_spec.size))
                .color(c.text_primary),
        ]
        .spacing(spacing::SM)
        .align_y(Alignment::Center),
        scrollable(
            text(description)
                .size(cfg.scaled_font(TypographyRole::Body.spec().size))
                .color(c.text_secondary),
        )
        .height(Length::Shrink),
        row![
            Space::new().width(Length::Fill),
            ui_button(
                cfg,
                ButtonProps::new("Cancel")
                    .variant(ButtonVariant::Secondary)
                    .on_press(on_cancel),
            ),
            ui_button(
                cfg,
                ButtonProps::new(confirm_label)
                    .variant(if destructive {
                        ButtonVariant::Destructive
                    } else {
                        ButtonVariant::Primary
                    })
                    .on_press(on_confirm),
            ),
        ]
        .spacing(spacing::SM),
    ]
    .spacing(spacing::LG)
    .into()
}

/// Menu row descriptor used by context menus and popovers.
#[derive(Debug, Clone)]
pub struct MenuEntry<M> {
    pub label: String,
    pub shortcut: Option<String>,
    pub icon: Option<Icon>,
    pub destructive: bool,
    pub on_press: Option<M>,
}

pub fn context_menu<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    entries: Vec<MenuEntry<M>>,
) -> Element<'a, M> {
    let c = cfg.colors();
    let cfg_copy = *cfg;
    let mut col = column![].spacing(2.0);
    for e in entries {
        let fg = if e.on_press.is_none() {
            c.text_disabled
        } else if e.destructive {
            c.danger
        } else {
            c.text_primary
        };
        let mut r = row![].spacing(spacing::SM).align_y(Alignment::Center);
        if let Some(ic) = e.icon {
            r = r.push(icon_sized(ic, 14.0, fg));
        }
        r = r.push(
            text(e.label)
                .size(cfg.scaled_font(TypographyRole::BodySmall.spec().size))
                .color(fg)
                .width(Length::Fill),
        );
        if let Some(sc) = e.shortcut {
            r = r.push(text(sc).size(cfg.scaled_font(11.0)).color(c.text_muted));
        }
        let mut b = button(r)
            .width(Length::Fill)
            .padding(Padding::from([6.0, 10.0]))
            .style(move |_, status| button::Style {
                background: Some(Background::Color(
                    if matches!(status, button::Status::Hovered) {
                        c.surface_interactive
                    } else {
                        iced::Color::TRANSPARENT
                    },
                )),
                border: Border {
                    radius: radius::SMALL.into(),
                    ..Border::default()
                },
                ..button::Style::default()
            });
        if let Some(msg) = e.on_press {
            b = b.on_press(msg);
        }
        col = col.push(b);
    }

    container(col)
        .width(Length::Fixed(220.0))
        .padding(Padding::from(spacing::XS))
        .style(move |_| {
            psm_theme::component_styles::surface::material_style(
                &cfg_copy,
                MaterialVariant::DropdownGlass,
            )
        })
        .into()
}

pub fn drawer_panel<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    title: &'a str,
    on_close: M,
    body: impl Into<Element<'a, M>>,
) -> Element<'a, M> {
    let c = cfg.colors();
    let cfg_copy = *cfg;
    container(
        column![
            row![
                text(title)
                    .font(inter(iced::font::Weight::Semibold))
                    .size(cfg.scaled_font(TypographyRole::CardTitle.spec().size))
                    .color(c.text_primary)
                    .width(Length::Fill),
                icon_button(
                    cfg,
                    Icon::X,
                    ButtonSize::Compact,
                    "Close drawer",
                    Some(on_close)
                ),
            ]
            .align_y(Alignment::Center),
            scrollable(body).height(Length::Fill),
        ]
        .spacing(spacing::MD),
    )
    .width(Length::Fixed(320.0))
    .padding(Padding::from(spacing::LG))
    .style(move |_| {
        let mut s = psm_theme::component_styles::surface::material_style(
            &cfg_copy,
            MaterialVariant::FloatingPanel,
        );
        s.border.width = borders::HAIRLINE;
        s
    })
    .into()
}

pub fn alert_dialog<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    title: &'a str,
    description: &'a str,
    acknowledge_label: &'a str,
    on_acknowledge: M,
) -> Element<'a, M> {
    let c = cfg.colors();
    let title_spec = TypographyRole::SectionTitle.spec();
    column![
        row![
            icon_sized(Icon::Info, 22.0, c.information),
            text(title)
                .font(inter(title_spec.weight))
                .size(cfg.scaled_font(title_spec.size))
                .color(c.text_primary),
        ]
        .spacing(spacing::SM)
        .align_y(Alignment::Center),
        text(description)
            .size(cfg.scaled_font(TypographyRole::Body.spec().size))
            .color(c.text_secondary),
        row![
            Space::new().width(Length::Fill),
            ui_button(
                cfg,
                ButtonProps::new(acknowledge_label)
                    .variant(ButtonVariant::Primary)
                    .on_press(on_acknowledge),
            ),
        ],
    ]
    .spacing(spacing::LG)
    .into()
}

pub fn banner<'a, M: Clone + 'a>(
    cfg: &ThemeConfig,
    tone: FeedbackTone,
    message: &'a str,
    action: Option<(&'a str, M)>,
    on_dismiss: Option<M>,
) -> Element<'a, M> {
    let c = cfg.colors();
    let fg = tone.color(cfg);
    let mut r = row![
        icon_sized(Icon::Info, 16.0, fg),
        text(message)
            .size(cfg.scaled_font(TypographyRole::BodySmall.spec().size))
            .color(c.text_primary)
            .width(Length::Fill),
    ]
    .spacing(spacing::SM)
    .align_y(Alignment::Center);

    if let Some((lbl, msg)) = action {
        r = r.push(ui_button(
            cfg,
            ButtonProps::new(lbl)
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Compact)
                .on_press(msg),
        ));
    }
    if let Some(dismiss) = on_dismiss {
        r = r.push(icon_button(
            cfg,
            Icon::X,
            ButtonSize::Compact,
            "Dismiss banner",
            Some(dismiss),
        ));
    }

    let cfg_copy = *cfg;
    container(r)
        .width(Length::Fill)
        .padding(Padding::from([spacing::SM, spacing::MD]))
        .style(move |_| alert_container(&cfg_copy, tone))
        .into()
}

pub fn popover<'a, M: 'a>(cfg: &ThemeConfig, content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    let cfg_copy = *cfg;
    container(content)
        .padding(Padding::from(spacing::MD))
        .style(move |_| {
            psm_theme::component_styles::surface::material_style(
                &cfg_copy,
                MaterialVariant::FloatingPanel,
            )
        })
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toast_queue_is_bounded_and_keeps_critical_errors() {
        let mut q = ToastQueue::default();
        let err_id = q.push(FeedbackTone::Danger, "Err", "Critical failure");
        for i in 0..8 {
            q.push(FeedbackTone::Info, format!("Info {i}"), "msg");
        }
        assert!(q.len() <= MAX_VISIBLE_TOASTS);
        assert!(q.items().iter().any(|t| t.id == err_id));
        q.tick(10_000, None);
        assert!(
            q.items().iter().any(|t| t.id == err_id),
            "critical errors stay until dismissed"
        );
    }

    #[test]
    fn toast_hover_pauses_expiration() {
        let mut q = ToastQueue::default();
        let id = q.push(FeedbackTone::Success, "Saved", "Config written");
        q.tick(6_000, Some(id));
        assert_eq!(q.len(), 1, "hovered toast must not expire");
        q.tick(6_000, None);
        assert!(q.is_empty());
    }
}
