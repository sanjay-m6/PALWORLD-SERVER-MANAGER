//! Gallery sections 10–15: Cards, Status Indicators, Data Tables, Charts, Progress, Navigation.

use iced::widget::{column, row, text, Space};
use iced::{Alignment, Element, Length};
use psm_theme::typography::inter;
use psm_theme::{spacing, ThemeConfig};
use psm_ui::assets::{icon_sized, Icon};
use psm_ui::components::data::{
    avatar, circular_progress, code_block, copyable_text, data_table, key_value_row, line_chart,
    metric_card, pagination, progress_bar, resource_meter, sparkline, status_indicator,
    ServerVisualStatus, TableColumn,
};
use psm_ui::components::navigation::{
    back_button, breadcrumb, section_header, sidebar_group, sidebar_item, status_bar_item, tab_bar,
    toolbar, toolbar_group, window_control_button,
};
use psm_ui::components::surfaces::{
    card, divider, elevated_card, expandable_section, interactive_card,
};
use psm_ui::responsive::{adaptive_grid, wrap_layout, Breakpoint};

use super::fixtures::{
    constant_chart_series, sample_chart_series, sample_cpu_sparkline, sample_ram_sparkline,
    SAMPLE_CODE_INI,
};
use super::{GalleryMsg, GalleryState};

pub fn cards<'a>(
    cfg: &ThemeConfig,
    state: &'a GalleryState,
    bp: Breakpoint,
) -> Element<'a, GalleryMsg> {
    let c = cfg.colors();
    let cols = bp.grid_columns().min(3);
    let metrics = vec![
        metric_card(
            cfg,
            "CPU Usage (Demo)",
            "38%",
            "11th Gen i5-11400",
            Icon::Cpu,
            c.accent,
        ),
        metric_card(
            cfg,
            "Memory (Demo)",
            "6.2 GB",
            "of 16.0 GB RAM",
            Icon::MemoryStick,
            c.accent_secondary,
        ),
        metric_card(
            cfg,
            "Active Players (Demo)",
            "27",
            "across 3 servers",
            Icon::Users,
            c.success,
        ),
    ];

    let interactive = vec![
        interactive_card(
            cfg,
            state.selected_card == 0,
            column![
                row![
                    avatar(cfg, "PA", 34.0),
                    text("Pal-Alpha")
                        .font(inter(iced::font::Weight::Semibold))
                        .size(cfg.scaled_font(15.0))
                        .color(c.text_primary)
                ]
                .spacing(spacing::SM)
                .align_y(Alignment::Center),
                key_value_row(cfg, "Port", "8211"),
                key_value_row(cfg, "Build", "v0.4.x (Demo)"),
            ]
            .spacing(spacing::XS),
            GalleryMsg::SelectCard(0),
        ),
        interactive_card(
            cfg,
            state.selected_card == 1,
            column![
                row![
                    avatar(cfg, "PB", 34.0),
                    text("Pal-Builder")
                        .font(inter(iced::font::Weight::Semibold))
                        .size(cfg.scaled_font(15.0))
                        .color(c.text_primary)
                ]
                .spacing(spacing::SM)
                .align_y(Alignment::Center),
                key_value_row(cfg, "Port", "8212"),
                key_value_row(cfg, "Build", "v0.4.x (Demo)"),
            ]
            .spacing(spacing::XS),
            GalleryMsg::SelectCard(1),
        ),
    ];

    column![
        section_header(
            cfg,
            "10 · Cards & Surfaces",
            Some("Metric, interactive, elevated, expandable, key-value, and code block cards.")
        ),
        adaptive_grid(cols, metrics, spacing::MD),
        adaptive_grid(
            if bp == Breakpoint::Compact { 1 } else { 2 },
            interactive,
            spacing::MD
        ),
        expandable_section(
            cfg,
            "Sample Configuration Snippet (Expandable)",
            state.card_expanded,
            GalleryMsg::ToggleExpandCard,
            column![
                code_block(cfg, SAMPLE_CODE_INI),
                copyable_text(
                    cfg,
                    "steam://connect/127.0.0.1:8211",
                    GalleryMsg::ButtonClicked("Copied connect URL")
                ),
            ]
            .spacing(spacing::SM),
        ),
    ]
    .spacing(spacing::LG)
    .into()
}

pub fn statuses<'a>(cfg: &ThemeConfig) -> Element<'a, GalleryMsg> {
    let badges: Vec<Element<'a, GalleryMsg>> = ServerVisualStatus::ALL
        .iter()
        .map(|&st| status_indicator(cfg, st))
        .collect();

    column![
        section_header(
            cfg,
            "11 · Server Status Indicators",
            Some("All 10 lifecycle states combine semantic color, Lucide icon, and readable text label."),
        ),
        card(cfg, wrap_layout(badges, spacing::SM)),
    ]
    .spacing(spacing::LG)
    .into()
}

pub fn data_tables<'a>(cfg: &ThemeConfig, state: &'a GalleryState) -> Element<'a, GalleryMsg> {
    let cols: &[TableColumn<'static>] = &[
        TableColumn {
            title: "Server Name",
            portion: 3,
            sortable: true,
        },
        TableColumn {
            title: "Status",
            portion: 2,
            sortable: true,
        },
        TableColumn {
            title: "Port",
            portion: 1,
            sortable: true,
        },
        TableColumn {
            title: "Players",
            portion: 2,
            sortable: false,
        },
        TableColumn {
            title: "CPU",
            portion: 1,
            sortable: true,
        },
    ];

    column![
        section_header(
            cfg,
            "12 · Data Tables & Pagination",
            Some("Sortable headers, hover/selected row states, bounded slice, and pagination controls."),
        ),
        card(
            cfg,
            column![
                data_table(
                    cfg,
                    cols,
                    &state.table_rows,
                    state.table_selected,
                    state.table_sort,
                    GalleryMsg::SortTable,
                    GalleryMsg::SelectTableRow,
                    220.0,
                ),
                row![
                    text(format!(
                        "Selected row ID: {}",
                        state.table_selected.map(|i| i.to_string()).unwrap_or_else(|| "None".into())
                    ))
                    .size(cfg.scaled_font(12.0))
                    .color(cfg.colors().text_muted),
                    Space::new().width(Length::Fill),
                    pagination(cfg, state.table_page, 3, GalleryMsg::SetTablePage),
                ]
                .align_y(Alignment::Center),
            ]
            .spacing(spacing::MD),
        ),
    ]
    .spacing(spacing::LG)
    .into()
}

pub fn charts<'a>(cfg: &ThemeConfig, bp: Breakpoint) -> Element<'a, GalleryMsg> {
    let c = cfg.colors();
    let cols = if bp == Breakpoint::Compact { 1 } else { 2 };

    column![
        section_header(
            cfg,
            "13 · Data Visualization Charts",
            Some("Purely presentational Canvas widgets handling missing samples, constant series, and empty series."),
        ),
        adaptive_grid(
            cols,
            vec![
                card(
                    cfg,
                    column![
                        text("CPU Sparkline (Demo)").size(cfg.scaled_font(13.0)).color(c.text_secondary),
                        sparkline(sample_cpu_sparkline(), c.accent, 64.0),
                    ].spacing(spacing::SM),
                ),
                card(
                    cfg,
                    column![
                        text("Memory Sparkline (Demo)").size(cfg.scaled_font(13.0)).color(c.text_secondary),
                        sparkline(sample_ram_sparkline(), c.accent_secondary, 64.0),
                    ].spacing(spacing::SM),
                ),
            ],
            spacing::MD,
        ),
        card(
            cfg,
            column![
                row![
                    text("CPU & Memory Trend (gap = missing sample)").size(cfg.scaled_font(13.0)).color(c.text_secondary),
                    Space::new().width(Length::Fill),
                    icon_sized(Icon::ChartLine, 14.0, c.accent),
                ],
                line_chart(cfg, sample_chart_series(cfg), 180.0),
            ].spacing(spacing::SM),
        ),
        adaptive_grid(
            cols,
            vec![
                elevated_card(
                    cfg,
                    column![
                        text("Constant Series (no divide-by-zero)").size(cfg.scaled_font(12.0)).color(c.text_secondary),
                        line_chart(cfg, constant_chart_series(cfg), 96.0),
                    ].spacing(spacing::XS),
                ),
                elevated_card(
                    cfg,
                    column![
                        text("Empty Series (graceful grid only)").size(cfg.scaled_font(12.0)).color(c.text_secondary),
                        line_chart(cfg, Vec::new(), 96.0),
                    ].spacing(spacing::XS),
                ),
            ],
            spacing::MD,
        ),
    ]
    .spacing(spacing::LG)
    .into()
}

pub fn progress<'a>(cfg: &ThemeConfig, state: &'a GalleryState) -> Element<'a, GalleryMsg> {
    let c = cfg.colors();
    let pct = state.progress_val.clamp(0.0, 1.0);
    column![
        section_header(
            cfg,
            "14 · Progress & Resource Meters",
            Some("Determinate linear/circular gauges and threshold-colored resource meters."),
        ),
        card(
            cfg,
            column![
                progress_bar(cfg, "SteamCMD Download (Demo)", pct, c.accent),
                resource_meter(cfg, "CPU Allocation", "3.8 / 6.0 cores", 0.63),
                resource_meter(cfg, "Memory Pressure", "13.9 / 16.0 GB", 0.87),
                divider(cfg),
                row![
                    circular_progress(cfg, pct, 64.0),
                    column![
                        text(format!("{:.0}% complete", pct * 100.0))
                            .font(inter(iced::font::Weight::Semibold))
                            .size(cfg.scaled_font(16.0))
                            .color(c.text_primary),
                        text("Never fabricates percentages in production views.")
                            .size(cfg.scaled_font(12.0))
                            .color(c.text_muted),
                    ]
                    .spacing(2.0),
                ]
                .spacing(spacing::LG)
                .align_y(Alignment::Center),
            ]
            .spacing(spacing::MD),
        ),
    ]
    .spacing(spacing::LG)
    .into()
}

pub fn navigation<'a>(cfg: &ThemeConfig, state: &'a GalleryState) -> Element<'a, GalleryMsg> {
    let c = cfg.colors();
    column![
        section_header(
            cfg,
            "15 · Navigation Components",
            Some("Reusable navigation primitives (production shell & title bar land in Phase 4)."),
        ),
        card(
            cfg,
            column![
                breadcrumb(
                    cfg,
                    &["Servers", "Pal-Alpha", "Configuration"],
                    GalleryMsg::SetDemoTab
                ),
                tab_bar(
                    cfg,
                    &["Overview", "Console", "Players", "Backups", "Mods"],
                    state.demo_tab,
                    GalleryMsg::SetDemoTab,
                ),
                toolbar(
                    cfg,
                    vec![
                        back_button(cfg, "Back", GalleryMsg::SetDemoTab(0)),
                        Space::new().width(Length::Fill).into(),
                        toolbar_group(vec![
                            window_control_button(
                                cfg,
                                Icon::Minimize,
                                "Minimize (visual preview)",
                                Some(GalleryMsg::ButtonClicked("Min Preview"))
                            ),
                            window_control_button(
                                cfg,
                                Icon::Maximize,
                                "Maximize (visual preview)",
                                Some(GalleryMsg::ButtonClicked("Max Preview"))
                            ),
                            window_control_button(
                                cfg,
                                Icon::X,
                                "Close (visual preview)",
                                Some(GalleryMsg::ButtonClicked("Close Preview"))
                            ),
                        ]),
                    ],
                ),
                sidebar_group(
                    cfg,
                    "MANAGEMENT PREVIEW",
                    vec![
                        sidebar_item(
                            cfg,
                            Icon::Dashboard,
                            "Dashboard",
                            None,
                            state.demo_tab == 0,
                            false,
                            Some(GalleryMsg::SetDemoTab(0))
                        ),
                        sidebar_item(
                            cfg,
                            Icon::Terminal,
                            "RCON & Logs",
                            Some("2"),
                            state.demo_tab == 1,
                            false,
                            Some(GalleryMsg::SetDemoTab(1))
                        ),
                        sidebar_item(cfg, Icon::Shield, "Firewall", None, false, false, None),
                    ],
                ),
                row![
                    status_bar_item(cfg, Icon::Database, "SQLite WAL"),
                    status_bar_item(cfg, Icon::Wifi, "Network Ready"),
                    status_bar_item(cfg, Icon::Clock, "Idle"),
                ]
                .spacing(spacing::LG),
                text(format!("Active demo tab index: {}", state.demo_tab))
                    .size(cfg.scaled_font(12.0))
                    .color(c.text_muted),
            ]
            .spacing(spacing::MD),
        ),
    ]
    .spacing(spacing::LG)
    .into()
}
