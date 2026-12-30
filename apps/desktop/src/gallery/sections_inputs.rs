//! Gallery sections 06–09: Buttons, Text Inputs, Selection Controls, Dropdowns.

use iced::widget::{column, container, row, text};
use iced::{Alignment, Element, Length};
use psm_theme::component_styles::button::ButtonVariant;
use psm_theme::component_styles::input::InputStateKind;
use psm_theme::spacing;
use psm_theme::ThemeConfig;
use psm_ui::assets::Icon;
use psm_ui::components::buttons::{icon_button, split_button, ui_button, ButtonProps, ButtonSize};
use psm_ui::components::inputs::{
    copyable_value, form_field, form_section, input_with_action, number_input, password_input,
    path_input, port_input, readonly_input, search_input, styled_text_input, validate_port_input,
    FormFieldProps,
};
use psm_ui::components::navigation::{section_header, section_header_owned};
use psm_ui::components::selection::{
    dropdown, multi_select, numeric_stepper, segmented_control, toggle_switch, tri_state_checkbox,
    ui_checkbox, ui_radio, ui_slider,
};
use psm_ui::components::surfaces::card;
use psm_ui::responsive::{adaptive_grid, wrap_layout, Breakpoint};

use super::fixtures::{DROPDOWN_REGIONS, MULTI_SELECT_FLAGS};
use super::{GalleryMsg, GalleryState};

pub fn buttons<'a>(cfg: &ThemeConfig, state: &'a GalleryState) -> Element<'a, GalleryMsg> {
    let variants = [
        ("Primary", ButtonVariant::Primary, Some(Icon::Play)),
        ("Secondary", ButtonVariant::Secondary, Some(Icon::Settings)),
        ("Outline", ButtonVariant::Outline, Some(Icon::Download)),
        ("Ghost", ButtonVariant::Ghost, Some(Icon::RefreshCw)),
        ("Text", ButtonVariant::Text, None),
        ("Success", ButtonVariant::Success, Some(Icon::CircleCheck)),
        (
            "Destructive",
            ButtonVariant::Destructive,
            Some(Icon::Trash2),
        ),
        ("Toolbar", ButtonVariant::Toolbar, Some(Icon::Terminal)),
    ];

    let mut variant_items: Vec<Element<'a, GalleryMsg>> = Vec::new();
    for (lbl, var, ic) in variants {
        let mut p = ButtonProps::new(lbl)
            .variant(var)
            .on_press(GalleryMsg::ButtonClicked(lbl));
        if let Some(i) = ic {
            p = p.leading(i);
        }
        variant_items.push(ui_button(cfg, p));
    }
    variant_items.push(split_button(
        cfg,
        "Deploy",
        Some(Icon::Upload),
        Some(GalleryMsg::ButtonClicked("Split Primary")),
        Some(GalleryMsg::ButtonClicked("Split Menu")),
    ));
    variant_items.push(icon_button(
        cfg,
        Icon::Settings,
        ButtonSize::Medium,
        "Configure",
        Some(GalleryMsg::ButtonClicked("IconOnly")),
    ));

    let sizes = [
        ("Compact 28px", ButtonSize::Compact),
        ("Small 32px", ButtonSize::Small),
        ("Medium 36px", ButtonSize::Medium),
        ("Large 42px", ButtonSize::Large),
        ("ExtraLarge 48px", ButtonSize::ExtraLarge),
    ];
    let size_items: Vec<Element<'a, GalleryMsg>> = sizes
        .into_iter()
        .map(|(lbl, sz)| {
            ui_button(
                cfg,
                ButtonProps::new(lbl)
                    .size(sz)
                    .variant(ButtonVariant::Primary)
                    .leading(Icon::Play)
                    .on_press(GalleryMsg::ButtonClicked(lbl)),
            )
        })
        .collect();

    let state_items = vec![
        ui_button(
            cfg,
            ButtonProps::new("Normal")
                .variant(ButtonVariant::Primary)
                .on_press(GalleryMsg::ButtonClicked("Normal")),
        ),
        ui_button(
            cfg,
            ButtonProps::new("Selected")
                .variant(ButtonVariant::Secondary)
                .selected(true)
                .on_press(GalleryMsg::ButtonClicked("Selected")),
        ),
        ui_button(
            cfg,
            ButtonProps::new("Focused Ring")
                .variant(ButtonVariant::Secondary)
                .focused(true)
                .on_press(GalleryMsg::ButtonClicked("Focused")),
        ),
        ui_button(
            cfg,
            ButtonProps::new("Loading")
                .variant(ButtonVariant::Primary)
                .loading(true)
                .on_press(GalleryMsg::ButtonClicked("Blocked")),
        ),
        ui_button(
            cfg,
            ButtonProps::new("Disabled")
                .variant(ButtonVariant::Secondary)
                .disabled(),
        ),
        ui_button(
            cfg,
            ButtonProps::new("Toggle Loading")
                .variant(ButtonVariant::Outline)
                .loading(state.demo_loading_btn)
                .on_press(GalleryMsg::ToggleDemoLoadingButton),
        ),
    ];

    column![
        section_header_owned(
            cfg,
            "06 · Button System",
            Some(format!(
                "10 variants × 5 heights · Last click: {}",
                state.last_action
            )),
        ),
        card(
            cfg,
            column![
                section_header(cfg, "Variants", None),
                wrap_layout(variant_items, spacing::SM),
            ]
            .spacing(spacing::MD),
        ),
        card(
            cfg,
            column![
                section_header(cfg, "Size Scale", None),
                row(size_items)
                    .spacing(spacing::SM)
                    .align_y(Alignment::Center)
                    .wrap(),
            ]
            .spacing(spacing::MD),
        ),
        card(
            cfg,
            column![
                section_header(cfg, "Interactive States", None),
                wrap_layout(state_items, spacing::SM),
            ]
            .spacing(spacing::MD),
        ),
    ]
    .spacing(spacing::LG)
    .into()
}

pub fn inputs<'a>(
    cfg: &ThemeConfig,
    state: &'a GalleryState,
    bp: Breakpoint,
) -> Element<'a, GalleryMsg> {
    let port_err = validate_port_input(&state.input_port).err();
    let port_is_valid = port_err.is_none();
    let cols = if bp == Breakpoint::Compact { 1 } else { 2 };

    let fields = vec![
        form_field(
            cfg,
            FormFieldProps {
                label: "Server Display Name",
                required: true,
                helper: Some("Shown in server list and Discord status."),
                error: None,
                success: None,
            },
            styled_text_input(
                cfg,
                "e.g. Palworld Main",
                &state.input_name,
                InputStateKind::Normal,
                Some(GalleryMsg::InputNameChanged),
            ),
        ),
        form_field(
            cfg,
            FormFieldProps {
                label: "RCON Password",
                required: true,
                helper: Some("Masked by default; never logged."),
                error: None,
                success: None,
            },
            password_input(
                cfg,
                "Enter secret password",
                &state.input_password,
                state.password_revealed,
                GalleryMsg::InputPasswordChanged,
                GalleryMsg::TogglePasswordReveal,
            ),
        ),
        form_field(
            cfg,
            FormFieldProps {
                label: "Search Filter",
                required: false,
                helper: None,
                error: None,
                success: None,
            },
            search_input(
                cfg,
                "Search servers, mods, logs...",
                &state.input_search,
                GalleryMsg::InputSearchChanged,
                Some(GalleryMsg::InputSearchChanged(String::new())),
            ),
        ),
        form_field(
            cfg,
            FormFieldProps {
                label: "Game Port (1–65535)",
                required: true,
                helper: Some("Live port range validation."),
                error: port_err,
                success: port_is_valid.then_some("Valid TCP/UDP port range."),
            },
            port_input(cfg, &state.input_port, GalleryMsg::InputPortChanged),
        ),
        form_field(
            cfg,
            FormFieldProps {
                label: "Max Players (1–64)",
                required: false,
                helper: None,
                error: None,
                success: None,
            },
            number_input(
                cfg,
                &state.input_max_players,
                1,
                64,
                GalleryMsg::InputNumberChanged,
                Some(GalleryMsg::StepNumber(-1)),
                Some(GalleryMsg::StepNumber(1)),
            ),
        ),
        form_field(
            cfg,
            FormFieldProps {
                label: "Read-Only Identifier",
                required: false,
                helper: None,
                error: None,
                success: None,
            },
            readonly_input(cfg, "com.palworld.servermanager"),
        ),
    ];

    let wide_fields = column![
        form_field(
            cfg,
            FormFieldProps {
                label: "Installation Directory (Unicode / spaces supported)",
                required: true,
                helper: Some(
                    "Browse emits a typed message; native dialogs belong in psm-platform."
                ),
                error: None,
                success: None,
            },
            path_input(
                cfg,
                &state.input_path,
                "C:\\Servers\\Palworld",
                GalleryMsg::InputPathChanged,
                GalleryMsg::ButtonClicked("Browse Folder (Demo)"),
            ),
        ),
        form_field(
            cfg,
            FormFieldProps {
                label: "Input With Action",
                required: false,
                helper: None,
                error: None,
                success: None,
            },
            input_with_action(
                cfg,
                "Broadcast message...",
                &state.input_action,
                "Send",
                GalleryMsg::InputActionChanged,
                GalleryMsg::ButtonClicked("Send Action (Demo)"),
            ),
        ),
        copyable_value(
            cfg,
            "Steam App ID",
            "2394010",
            GalleryMsg::ButtonClicked("Copied 2394010 (Demo)"),
        ),
    ]
    .spacing(spacing::MD);

    column![
        section_header(
            cfg,
            "07 · Inputs & Form Components",
            Some("Validation states, password reveal, bounded numbers/ports, paths, and copyable values."),
        ),
        card(
            cfg,
            form_section(
                cfg,
                "Server Parameters (Demo)",
                Some("Changes stay strictly in gallery memory."),
                column![adaptive_grid(cols, fields, spacing::MD), wide_fields].spacing(spacing::MD),
            ),
        ),
    ]
    .spacing(spacing::LG)
    .into()
}

pub fn selection_controls<'a>(
    cfg: &ThemeConfig,
    state: &'a GalleryState,
    bp: Breakpoint,
) -> Element<'a, GalleryMsg> {
    let cols = if bp == Breakpoint::Compact { 1 } else { 2 };
    let left = card(
        cfg,
        column![
            section_header(cfg, "Checkboxes, Radios & Toggles", None),
            ui_checkbox(
                cfg,
                "Enable auto-update check",
                state.chk_auto_update,
                Some(GalleryMsg::ToggleCheckbox),
            ),
            tri_state_checkbox(
                cfg,
                "Tri-state batch selection",
                state.tri_state,
                GalleryMsg::CycleTriState,
            ),
            row![
                ui_radio(
                    cfg,
                    "Public",
                    0usize,
                    Some(state.radio_choice),
                    GalleryMsg::SetRadio
                ),
                ui_radio(
                    cfg,
                    "Nightly",
                    1usize,
                    Some(state.radio_choice),
                    GalleryMsg::SetRadio
                ),
                ui_radio(
                    cfg,
                    "Beta",
                    2usize,
                    Some(state.radio_choice),
                    GalleryMsg::SetRadio
                ),
            ]
            .spacing(spacing::LG),
            toggle_switch(
                cfg,
                "Animated Toggle Switch",
                state
                    .anim
                    .value("demo-toggle", if state.toggle_on { 1.0 } else { 0.0 }),
                Some(GalleryMsg::ToggleSwitch),
            ),
            toggle_switch(cfg, "Disabled Toggle", 0.0, None),
        ]
        .spacing(spacing::MD),
    );

    let right = card(
        cfg,
        column![
            section_header(cfg, "Segmented, Slider & Stepper", None),
            segmented_control(
                cfg,
                &["Overview", "Metrics", "Console"],
                state.segment_idx,
                GalleryMsg::SetSegment,
            ),
            column![
                text(format!(
                    "Backup Retention: {} days",
                    state.slider_val.round() as i32
                ))
                .size(cfg.scaled_font(13.0))
                .color(cfg.colors().text_secondary),
                ui_slider(
                    cfg,
                    1.0..=30.0,
                    state.slider_val,
                    1.0,
                    GalleryMsg::SetSlider
                ),
            ]
            .spacing(4.0),
            numeric_stepper(
                cfg,
                "Max Backups Retained",
                state.stepper_val,
                1,
                50,
                GalleryMsg::SetStepper,
            ),
        ]
        .spacing(spacing::MD),
    );

    column![
        section_header(
            cfg,
            "08 · Selection Controls",
            Some("Checkboxes, tri-state, radio group, animated toggles, segmented control, slider, and stepper."),
        ),
        adaptive_grid(cols, vec![left, right], spacing::MD),
    ]
    .spacing(spacing::LG)
    .into()
}

pub fn dropdowns<'a>(
    cfg: &ThemeConfig,
    state: &'a GalleryState,
    bp: Breakpoint,
) -> Element<'a, GalleryMsg> {
    let cols = if bp == Breakpoint::Compact { 1 } else { 2 };
    let options: &'a [String] = &state.dropdown_options;

    let left = card(
        cfg,
        column![
            section_header(
                cfg,
                "Searchable Dropdown",
                Some("Bounded scrollable list with live filtering and selected checkmark."),
            ),
            container(dropdown(
                cfg,
                "Select hosting region...",
                options,
                state.dropdown_selected,
                state.dropdown_open,
                Some(&state.dropdown_search),
                state.dropdown_highlight,
                GalleryMsg::ToggleDropdown,
                GalleryMsg::SelectDropdown,
                Some(GalleryMsg::SearchDropdown),
            ))
            .width(Length::Fill),
            text(format!(
                "Selected: {}",
                state
                    .dropdown_selected
                    .and_then(|i| DROPDOWN_REGIONS.get(i))
                    .copied()
                    .unwrap_or("None")
            ))
            .size(cfg.scaled_font(12.0))
            .color(cfg.colors().text_muted),
        ]
        .spacing(spacing::MD),
    );

    let right = card(
        cfg,
        column![
            section_header(
                cfg,
                "Multi-Select Options",
                Some("Independent toggles backed by a bounded flag slice."),
            ),
            multi_select(
                cfg,
                MULTI_SELECT_FLAGS,
                &state.multi_selected,
                GalleryMsg::ToggleMultiSelect,
            ),
        ]
        .spacing(spacing::MD),
    );

    column![
        section_header(
            cfg,
            "09 · Dropdowns & Multi-Select",
            Some(
                "Keyboard-navigable option selection with search filter and bounded viewport menu."
            ),
        ),
        adaptive_grid(cols, vec![left, right], spacing::MD),
    ]
    .spacing(spacing::LG)
    .into()
}
