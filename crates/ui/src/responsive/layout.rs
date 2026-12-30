//! Responsive layout helpers built strictly with Iced containers, rows, columns, and scrolling.

use iced::widget::{column, container, row, scrollable, Space};
use iced::{Alignment, Element, Length, Padding};

use crate::responsive::breakpoints::Breakpoint;

pub fn responsive_container<'a, M: 'a>(
    bp: Breakpoint,
    content: impl Into<Element<'a, M>>,
) -> Element<'a, M> {
    container(content)
        .width(Length::Fill)
        .padding(Padding::from(bp.page_padding()))
        .into()
}

pub fn constrained_content<'a, M: 'a>(
    max_width: f32,
    content: impl Into<Element<'a, M>>,
) -> Element<'a, M> {
    container(content)
        .width(Length::Fill)
        .max_width(max_width)
        .into()
}

pub fn scrollable_section<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    scrollable(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

/// Switches between a horizontal row on wide viewports and stacked column on compact ones.
pub fn adaptive_row<'a, M: 'a>(
    bp: Breakpoint,
    items: Vec<Element<'a, M>>,
    gap: f32,
) -> Element<'a, M> {
    if bp == Breakpoint::Compact {
        column(items).spacing(gap).width(Length::Fill).into()
    } else {
        row(items)
            .spacing(gap)
            .width(Length::Fill)
            .align_y(Alignment::Start)
            .into()
    }
}

/// Lays out items into equal-width rows using `columns` per row.
pub fn adaptive_grid<'a, M: 'a>(
    columns: usize,
    items: Vec<Element<'a, M>>,
    gap: f32,
) -> Element<'a, M> {
    let cols = columns.max(1);
    let mut rows_col = column![].spacing(gap).width(Length::Fill);
    let mut iter = items.into_iter().peekable();
    while iter.peek().is_some() {
        let mut r = row![].spacing(gap).width(Length::Fill);
        let mut pushed = 0;
        for _ in 0..cols {
            if let Some(item) = iter.next() {
                r = r.push(container(item).width(Length::FillPortion(1)));
                pushed += 1;
            }
        }
        while pushed < cols {
            r = r.push(Space::new().width(Length::FillPortion(1)));
            pushed += 1;
        }
        rows_col = rows_col.push(r);
    }
    rows_col.into()
}

pub fn form_grid<'a, M: 'a>(
    bp: Breakpoint,
    fields: Vec<Element<'a, M>>,
    gap: f32,
) -> Element<'a, M> {
    let cols = if bp == Breakpoint::Compact { 1 } else { 2 };
    adaptive_grid(cols, fields, gap)
}

pub fn wrap_layout<'a, M: 'a>(items: Vec<Element<'a, M>>, gap: f32) -> Element<'a, M> {
    row(items).spacing(gap).wrap().into()
}

pub fn split_pane<'a, M: 'a>(
    bp: Breakpoint,
    left: impl Into<Element<'a, M>>,
    right: impl Into<Element<'a, M>>,
    left_portion: u16,
    right_portion: u16,
    gap: f32,
) -> Element<'a, M> {
    if bp == Breakpoint::Compact {
        column![left.into(), right.into()]
            .spacing(gap)
            .width(Length::Fill)
            .into()
    } else {
        row![
            container(left).width(Length::FillPortion(left_portion)),
            container(right).width(Length::FillPortion(right_portion)),
        ]
        .spacing(gap)
        .width(Length::Fill)
        .into()
    }
}

pub fn aspect_ratio_box<'a, M: 'a>(
    width: f32,
    ratio_w_over_h: f32,
    content: impl Into<Element<'a, M>>,
) -> Element<'a, M> {
    let h = (width / ratio_w_over_h.max(0.1)).max(1.0);
    container(content).width(width).height(h).into()
}
