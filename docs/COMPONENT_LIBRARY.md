# Reusable Component Library (`psm-ui`)

All widgets live in `crates/ui/src/components/` and accept `&ThemeConfig` (zero hardcoded tokens, zero DB/OS/service calls).

| Module | Implemented Components |
| --- | --- |
| `buttons` | `ui_button` (10 variants: `Primary`, `Secondary`, `Ghost`, `Outline`, `Destructive`, `Success`, `IconOnly`, `Text`, `Toolbar`, plus `split_button`), 5 sizes (`Compact` 28px .. `ExtraLarge` 48px), `icon_button`, loading width/activation guard, tooltip, focus ring |
| `inputs` | `styled_text_input`, `password_input` (masked + reveal toggle), `search_input` (with clear), `number_input` (bounded + steppers), `port_input` (1–65535 live validation), `path_input` (emits browse message), `readonly_input`, `input_with_action`, `copyable_value`, `form_field`, `form_section`, `validation_message` / `validation_message_owned` |
| `selection` | `ui_checkbox`, `tri_state_checkbox`, `ui_radio`, animated `toggle_switch`, `segmented_control`, `dropdown` (scrollable + optional search filter + checkmark + keyboard wrap helper), `multi_select`, `ui_slider`, `numeric_stepper` |
| `surfaces` | `glass_surface`, `card`, `elevated_card`, `interactive_card`, `divider`, `expandable_section` |
| `data` (+ `charts`) | `metric_card`, `status_indicator` (10 `ServerVisualStatus` variants pairing color + icon + text), `key_value_row`, `data_table` (sortable, selectable, bounded to 100 visible rows), `pagination`, `progress_bar`, `resource_meter`, `avatar`, `image_thumbnail`, `copyable_text`, `code_block`, Canvas `sparkline`, `line_chart`, `circular_progress` |
| `overlays` | `modal_overlay` (blocks click-through via `opaque`), `confirmation_dialog` (standard & destructive), `alert_dialog`, `toast_card`, `toast_stack` + bounded `ToastQueue` (`MAX_VISIBLE_TOASTS = 5`, critical errors persistent, hover pauses timeout), `inline_alert`, `banner`, `context_menu`, `popover`, `drawer_panel` |
| `navigation` | `sidebar_item`, `sidebar_group`, `navigation_rail`, `tab_bar`, `breadcrumb`, `toolbar`, `toolbar_group`, `back_button`, `page_header`, `section_header` / `section_header_owned`, `status_bar_item`, visual `window_control_button` |
| `feedback` | `skeleton_bar`, `skeleton_card`, `skeleton_table`, `loading_spinner`, `indeterminate_progress`, `state_panel`, `empty_state_panel`, `no_search_results`, `error_state_panel`, `offline_state_panel`, `permission_denied_panel`, `retry_panel` |

## Legacy Phase 1 Compatibility
`psm_ui` continues exporting `status_badge`, `BadgeTone`, `primary_button`, `secondary_button`, `nav_button`, `empty_state`, `error_banner`, `kv_row`, `section_title`, `panel_container`, `sidebar_container`, and `subtle_card`.
