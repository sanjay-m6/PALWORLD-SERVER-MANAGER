# Accessibility Status & Honest Limitations

## Implemented in Phase 2
- **Color Contrast Validation:** Automated unit tests in `crates/theme/src/semantic.rs` verify composited primary text, secondary text, and accent foreground ratios across all 5 appearance modes (`≥ 4.5:1`). Bright cyan `#32D4F5` uses dark foreground `#07131A` instead of white.
- **High-Contrast Mode:** `AppearanceMode::HighContrast` provides solid high-contrast surfaces and yellow focus rings (`18.57:1` primary text, `15.06:1` secondary text, `14.22:1` accent foreground, `13.38:1` focus ring — verified in `16-high-contrast.png`).
- **Non-Color Status Indicators:** Every `ServerVisualStatus` pairs color with both a Lucide icon and a text label.
- **Keyboard Navigation Helpers:** `psm_ui::accessibility::decode_nav_key` covers `Tab`, `Shift+Tab`, `Enter`, `Space`, `Escape`, arrow keys, `Home`, and `End`. `FocusTrapState` models modal focus saving and restoration.
- **User Preferences:** `AccessibilityPrefs` supports `reduced_motion`, `reduced_transparency`, `high_contrast`, and clamped `text_scale` (`0.85..=1.35`).
- **Accessible Labels:** Icon-only buttons (`icon_button`) require a non-empty tooltip label.

## Known Unsupported Gap (Documented Honestly)
- **Native Screen Reader / AccessKit Tree:** Iced `0.14.0` in this workspace has **no** `accesskit` dependency or OS accessibility-tree integration. Windows Narrator / Linux Orca cannot inspect custom Iced widgets yet. Full screen-reader compliance is **not** claimed and should be revisited when Iced exposes AccessKit support.
- **Global Keyboard Shortcuts / Tab Trap Wiring:** Full live modal Escape/Tab-trap interception across all production views will be wired inside the Phase 4 application shell and Phase 18 accessibility pass.

## Implemented in Phase 3 (Startup & Recovery)
- **Keyboard Cancel:** Pressing `Escape` during splash initialization or startup recovery triggers safe startup cancellation and shutdown.
- **Large Text & Localization Adaptation:** Splash height expands cleanly across `text_scale` `0.85..=1.35`, stacking the version label beneath status copy when `text_scale >= 1.18` or long localized copy appears on compact (`520×300`) layouts. Verified visually with `13-startup-large-text.png` (German at `1.35×` scale).
- **High-Contrast / Reduced Motion / Reduced Transparency:** Verified in `07-startup-opaque-fallback.png`, `08-startup-high-contrast.png`, and `09-startup-reduced-motion.png` (static progress indicator under reduced motion, artwork suppressed in safe mode/HC/reduced transparency, `borders::EMPHASIS` high-contrast framing).
- **Non-Color Progress & Error Clarity:** Progress stages always pair textual copy with the 3px bar; recovery panels pair `Icon::AlertTriangle`, clear copy, and labeled action buttons.
- **Known Gap Remains:** Iced `0.14.0` still provides no AccessKit screen-reader tree exposure; full screen-reader support is **not** claimed.

## Implemented in Phase 4 (Application Shell)
- **Keyboard Shortcuts & Focus:** Centralized shortcuts (`Ctrl+K`, `Ctrl+B`, `Alt+Left/Right`, `Ctrl+1/2`, `Ctrl+,`, `Ctrl+Shift+N`, `F1`, `Alt+Space`, `Esc`) preserve native text-editing keys (`Ctrl+C/V/X/A/Z/Y`) inside focused inputs and ignore key-repeat for toggles/navigation. Command palette auto-focuses its search input via stable `widget::Id` and supports `Up`/`Down`/`Home`/`End`/`Enter`/`Esc`.
- **Large Text & Compact Layout:** Tested at `text_scale = 1.3` (`20-large-text.png`) and `1024×640` (`13-compact-1024x640.png`); title-bar search moves cleanly to the toolbar at `text_scale >= 1.2` or width `< 1180px`, and sidebar collapses automatically without overwriting saved user preference.
- **High Contrast & Reduced Transparency:** Verified in `17-high-contrast.png`, `18-opaque-fallback.png`, and `19-safe-mode.png` (artwork suppressed, solid opaque fills, high-contrast borders).
- **Tooltips & Truncation:** Collapsed sidebar items, truncated breadcrumbs, contextual long server names, window controls, and bell button all provide explicit tooltips.
- **Solid Floating Overlays:** Command palette, notification drawer, toasts, and dropdowns use opaque fills (`a = 1.0`) to eliminate linear-sRGB text ghosting behind foreground content.
- **Known Gap Remains:** Iced `0.14.0` still exposes no AccessKit screen-reader tree.
