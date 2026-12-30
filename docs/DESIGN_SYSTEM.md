# Design System Architecture

## Crate Layout

```text
crates/theme/src/
  lib.rs              Public re-exports and Phase 1 compatibility facade
  palette.rs          Raw dark, light, and high-contrast hex palettes
  semantic.rs         26 SemanticColors roles + WCAG luminance/contrast helpers
  appearance.rs       5 AppearanceMode variants + ThemeConfig + Phase 1 Palette
  typography.rs       15 TypographyRole specs (Inter + JetBrains Mono)
  spacing.rs          4px/8px spacing scale + layout gap tokens
  radius.rs           Corner radius scale (4px..18px + pill)
  borders.rs          Border width tokens
  elevation.rs        5 Elevation levels (Flat..Modal)
  opacity.rs          Glass/overlay opacity tokens
  motion.rs           MotionDurations & MotionPreference
  density.rs          Compact & Comfortable density metrics
  glass.rs            MaterialCapability (Levels 2–4) & MaterialVariant (10)
  accessibility.rs    AccessibilityPrefs & contrast thresholds
  tokens.rs           Backwards-compatible Phase 1 token facade
  component_styles/   Iced style functions (button, input, selection, surface, notification, navigation)

crates/ui/src/
  lib.rs              Public re-exports + Phase 1 helpers preserved
  assets/             Embedded fonts, 83 cached Lucide SVGs, cached pre-blurred backdrop
  animation/          Easing, Tween, Timeline, bounded AnimationRegistry
  accessibility/      AccessibleLabel, FocusTrapState, NavKeyAction decoder
  responsive/         Breakpoint (Compact/Standard/Wide/ExtraWide) & layout helpers
  components/         buttons, inputs, selection, surfaces, data (+ canvas charts), overlays, navigation, feedback
```

## Component Gallery
Launch the isolated 22-section design system gallery without initializing SQLite, `ServiceHub`, SteamCMD, or Discord:

```bash
cargo run -p psm-desktop --features ui-gallery -- --ui-gallery
```

Optional dev screenshot capture (all 17 PNGs under `docs/screenshots/phase-02/`):

```bash
cargo run -p psm-desktop --features ui-gallery -- --ui-gallery --capture-screenshots docs/screenshots/phase-02
```

## Startup Splash Assets & Preview (Phase 3)
- `psm_ui::assets::cached_splash_artwork()` prepares `assets/backgrounds/pal2.jpeg` once off the UI thread (`crop_x = 0.25`, `crop_y = 0.19`, directional `#090E17` scrim, cached in `OnceLock<Option<Handle>>`).
- `psm_theme::MotionDurations` adds exact splash timings (`SPLASH_WINDOW_APPEAR_MS`, `SPLASH_LOGO_APPEAR_MS`, `SPLASH_TITLE_REVEAL_MS`, `SPLASH_SUBTITLE_APPEAR_MS`, `SPLASH_STATUS_TRANSITION_MS`, `SPLASH_PROGRESS_INTERP_MS`, `SPLASH_EXIT_MS`, `MAIN_WINDOW_APPEAR_MS`).
- Isolated startup preview (never accesses SQLite or backend services):

```bash
cargo run -p psm-desktop --features startup-preview -- --startup-preview
cargo run -p psm-desktop --features startup-preview -- --startup-preview --capture-screenshots docs/screenshots/phase-03
```
