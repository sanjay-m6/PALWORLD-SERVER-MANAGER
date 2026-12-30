//! Gallery sections 16–19: Dialogs, Notifications, Loading States, Empty & Error States.

use iced::widget::{column, row, text};
use iced::Element;
use psm_theme::component_styles::button::ButtonVariant;
use psm_theme::component_styles::notification::FeedbackTone;
use psm_theme::spacing;
use psm_theme::ThemeConfig;
use psm_ui::assets::Icon;
use psm_ui::components::buttons::{ui_button, ButtonProps};
use psm_ui::components::feedback::{
    empty_state_panel, error_state_panel, indeterminate_progress, loading_spinner,
    no_search_results, offline_state_panel, permission_denied_panel, retry_panel, skeleton_card,
    skeleton_table,
};
use psm_ui::components::navigation::section_header;
use psm_ui::components::overlays::{
    banner, context_menu, drawer_panel, inline_alert, popover, toast_stack, MenuEntry,
};
use psm_ui::components::surfaces::card;
use psm_ui::responsive::{adaptive_grid, wrap_layout, Breakpoint};

use super::{GalleryMsg, GalleryState};

pub fn dialogs<'a>(cfg: &ThemeConfig, state: &'a GalleryState) -> Element<'a, GalleryMsg> {
    let actions = vec![
        ui_button(
            cfg,
            ButtonProps::new("Open Destructive Modal")
                .variant(ButtonVariant::Destructive)
                .leading(Icon::AlertTriangle)
                .on_press(GalleryMsg::OpenModal(true)),
        ),
        ui_button(
            cfg,
            ButtonProps::new("Open Standard Modal")
                .variant(ButtonVariant::Primary)
                .on_press(GalleryMsg::OpenModal(false)),
        ),
        ui_button(
            cfg,
            ButtonProps::new(if state.drawer_open {
                "Close Drawer"
            } else {
                "Open Drawer"
            })
            .variant(ButtonVariant::Secondary)
            .on_press(GalleryMsg::ToggleDrawer),
        ),
    ];

    let menu = context_menu(
        cfg,
        vec![
            MenuEntry {
                label: "Start Server".into(),
                shortcut: Some("Ctrl+R".into()),
                icon: Some(Icon::Play),
                destructive: false,
                on_press: Some(GalleryMsg::ButtonClicked("Menu: Start")),
            },
            MenuEntry {
                label: "Open Folder".into(),
                shortcut: None,
                icon: Some(Icon::FolderOpen),
                destructive: false,
                on_press: Some(GalleryMsg::ButtonClicked("Menu: Folder")),
            },
            MenuEntry {
                label: "Read-Only Entry".into(),
                shortcut: None,
                icon: Some(Icon::Lock),
                destructive: false,
                on_press: None,
            },
            MenuEntry {
                label: "Delete Instance".into(),
                shortcut: Some("Del".into()),
                icon: Some(Icon::Trash2),
                destructive: true,
                on_press: Some(GalleryMsg::OpenModal(true)),
            },
        ],
    );

    let mut root = column![
        section_header(
            cfg,
            "16 · Dialogs, Context Menu, Popover & Drawer",
            Some("Focus-safe modals block pointer click-through with explicit destructive confirmations."),
        ),
        card(cfg, wrap_layout(actions, spacing::SM)),
        row![
            menu,
            popover(
                cfg,
                column![
                    text("Floating Popover")
                        .size(cfg.scaled_font(14.0))
                        .color(cfg.colors().text_primary),
                    text("Uses FloatingPanel glass surface elevation.")
                        .size(cfg.scaled_font(12.0))
                        .color(cfg.colors().text_secondary),
                ]
                .spacing(4.0),
            ),
        ]
        .spacing(spacing::LG)
        .wrap(),
    ]
    .spacing(spacing::LG);

    if state.drawer_open {
        root = root.push(drawer_panel(
            cfg,
            "Inspector Drawer (Demo)",
            GalleryMsg::ToggleDrawer,
            text("Contextual panel without navigating away from the current screen.")
                .size(cfg.scaled_font(13.0))
                .color(cfg.colors().text_secondary),
        ));
    }

    root.into()
}

pub fn notifications<'a>(cfg: &ThemeConfig, state: &'a GalleryState) -> Element<'a, GalleryMsg> {
    let triggers = vec![
        ui_button(
            cfg,
            ButtonProps::new("Push Success")
                .variant(ButtonVariant::Success)
                .on_press(GalleryMsg::PushToast(FeedbackTone::Success)),
        ),
        ui_button(
            cfg,
            ButtonProps::new("Push Info")
                .variant(ButtonVariant::Primary)
                .on_press(GalleryMsg::PushToast(FeedbackTone::Info)),
        ),
        ui_button(
            cfg,
            ButtonProps::new("Push Warning")
                .variant(ButtonVariant::Secondary)
                .on_press(GalleryMsg::PushToast(FeedbackTone::Warning)),
        ),
        ui_button(
            cfg,
            ButtonProps::new("Push Error (Persistent)")
                .variant(ButtonVariant::Destructive)
                .on_press(GalleryMsg::PushToast(FeedbackTone::Danger)),
        ),
    ];

    column![
        section_header(
            cfg,
            "17 · Notifications, Alerts & Banners",
            Some("Bounded stack (max 5 visible); critical error toasts stay until manually dismissed."),
        ),
        banner(
            cfg,
            FeedbackTone::Info,
            "Demo banner: Palworld update pipeline remains offline in the isolated component gallery.",
            Some(("Acknowledge", GalleryMsg::ButtonClicked("Banner Ack"))),
            None,
        ),
        card(cfg, wrap_layout(triggers, spacing::SM)),
        toast_stack(cfg, &state.toasts, GalleryMsg::DismissToast),
        inline_alert(cfg, FeedbackTone::Success, "Backup Verified", "Snapshot archive passed integrity check (demo).", None),
        inline_alert(cfg, FeedbackTone::Warning, "Port Conflict Warning", "UDP port 8211 is reserved by another local process (demo).", Some(("Recheck", GalleryMsg::ButtonClicked("Recheck")))),
        inline_alert(cfg, FeedbackTone::Danger, "Database Locked", "Another instance holds a write lock; no file was deleted.", Some(("Retry", GalleryMsg::ButtonClicked("Retry")))),
    ]
    .spacing(spacing::MD)
    .into()
}

pub fn loading_states<'a>(cfg: &ThemeConfig, state: &'a GalleryState) -> Element<'a, GalleryMsg> {
    let shimmer_t = if state.shimmer_running {
        state.anim.value("shimmer", 0.5)
    } else {
        0.5
    };
    column![
        section_header(
            cfg,
            "18 · Loading States & Skeletons",
            Some("Shimmer stops immediately when loading completes or Reduced Motion is enabled."),
        ),
        card(
            cfg,
            column![
                row![
                    loading_spinner(cfg, "Fetching server metadata (demo)..."),
                    ui_button(
                        cfg,
                        ButtonProps::new(if state.shimmer_running {
                            "Stop Loading Demo"
                        } else {
                            "Start Loading Demo"
                        })
                        .variant(ButtonVariant::Outline)
                        .on_press(GalleryMsg::ToggleShimmer),
                    ),
                ]
                .spacing(spacing::LG),
                indeterminate_progress(cfg, "Waiting for SteamCMD output...", shimmer_t),
                skeleton_card(cfg, shimmer_t),
                skeleton_table(cfg, 4, shimmer_t),
            ]
            .spacing(spacing::MD),
        ),
    ]
    .spacing(spacing::LG)
    .into()
}

pub fn empty_and_errors<'a>(cfg: &ThemeConfig, bp: Breakpoint) -> Element<'a, GalleryMsg> {
    let cols = if bp == Breakpoint::Compact { 1 } else { 2 };
    let panels = vec![
        empty_state_panel(
            cfg,
            "No Servers Registered",
            "Create or import a Palworld server to get started.",
            Some((
                "Create Server (Demo)",
                GalleryMsg::ButtonClicked("Empty CTA"),
            )),
        ),
        no_search_results(
            cfg,
            "mod-xyz-999",
            GalleryMsg::ButtonClicked("Clear Search"),
        ),
        error_state_panel(
            cfg,
            "Initialization Error",
            "Could not open SQLite WAL file. Existing data was preserved.",
            Some(GalleryMsg::ButtonClicked("Retry Error")),
        ),
        offline_state_panel(
            cfg,
            "Remote REST API unreachable. Check server status and firewall.",
            Some(GalleryMsg::ButtonClicked("Reconnect")),
        ),
        permission_denied_panel(
            cfg,
            "Firewall rule edits require Windows Administrator privileges.",
        ),
        retry_panel(
            cfg,
            "Temporary SteamCMD download interruption (demo).",
            GalleryMsg::ButtonClicked("Try Again"),
        ),
    ];

    column![
        section_header(
            cfg,
            "19 · Empty, Offline, Permission & Error States",
            Some("Honest non-destructive status communication with explicit recovery actions."),
        ),
        adaptive_grid(cols, panels, spacing::MD),
    ]
    .spacing(spacing::LG)
    .into()
}
