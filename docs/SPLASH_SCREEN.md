# Splash Screen Specification & Motion (Phase 3)

## Visual Design
- **Default size:** `600 × 340` logical pixels (`520 × 300` compact via `--compact-splash` or smaller monitor clamping).
- **Large text adaptation:** Scales height (and default width) cleanly across `text_scale` `0.85..=1.35`; wraps the version label beneath status copy when `text_scale >= 1.18` or long copy appears on compact widths.
- **Window chrome:** Borderless (`decorations: false`), fixed-size during splash (`resizable: false`, `minimizable: false`), centered (`Position::Centered`), `Level::Normal` (not always-on-top), drag-to-move supported via `window::drag`.
- **Corner treatment:** `radius::DIALOG` (`18px`) rounded surface when supported (Windows 11 `CornerPreference::Round` without unsafe hacks; opaque window backing on Linux/X11 non-composited environments to prevent black corner artifacts).
- **Branding:** Cached decoded RGBA `assets/icons/icon.png` (`68px` default / `56px` compact), `Inter` SemiBold `26px` title (`Palworld Server Manager`), `Inter` Regular `13px` subtitle (`Dedicated Server Management`), restrained cyan/indigo accent rule.
- **Artwork:** `assets/backgrounds/pal2.jpeg` chosen for its cohesive dark navy + glowing cyan palette and right-side focal composition (moon + glowing Pal). Cropped off-thread (`crop_x = 0.25`, `crop_y = 0.19`) to completely exclude the original top-left baked wordmark, downsampled to `600 × 340`, and composited once with a dark navy `#090E17` directional scrim protecting left typography and bottom status contrast. Cached in `OnceLock<Option<Handle>>` (`psm_ui::assets::cached_splash_artwork`).
- **Bottom dock:** Real stage status (`Inter` Regular `13px`), Cargo metadata version (`v2.0.0-alpha.1`, `Inter` Regular `12px`), and `3px` cyan loading line (`#32D4F5` determinate fill or soft indigo-cyan indeterminate sweep).
- **Close control:** Top-right `30×30` target with local `Icon::X`, tooltip `"Cancel startup and exit"`, and subtle dark translucent backing over bright artwork for crisp contrast.

## Material Fallbacks
Reuses `psm_theme::MaterialCapability` strictly:
- `Level2CachedBackdrop` / `Level3TranslucentTint`: `DarkGlass` mode (renders `pal2.jpeg` once ready, immediate dark navy `#090E17` surface on frame 1).
- `Level4OpaqueFallback`: `--safe-mode` (`DarkOpaqueFallback` + subtle amber `Safe Mode` badge), `HighContrast` (solid `#000000`, `borders::EMPHASIS` border, high-contrast cyan bar), and `reduced_transparency` (artwork disabled).

## Animation Sequence (`psm_ui::animation`)
All durations are centralized in `psm_theme::MotionDurations` and run as overlapping tracks inside `SplashAnimations` (zero duplicate clock, zero permanent loop):
- Window appearance: `160 ms`
- Logo fade & scale (`0.94 → 1.0`): `240 ms` (`EaseOut` / `CubicOut`)
- Title reveal (`5 px` vertical offset + fade): `200 ms` (35 ms start offset)
- Subtitle fade: `180 ms` (65 ms start offset)
- Status crossfade: `120 ms`
- Progress interpolation: `180 ms`
- Splash exit: up to `160 ms` (skipped immediately under `Reduced` motion or safe mode)
- Main-window entry: up to `200 ms` (skipped immediately under `Reduced` motion or safe mode)

If initialization completes before entrance finishes, `begin_exit()` interrupts entrance cleanly and transitions immediately. Upon handoff, `release_all()` clears every animation track so `tick_subscription()` returns `Subscription::none()`.

## Isolated Development Preview
Never opens production SQLite or starts backend services. Delays exist **only** inside `startup/preview.rs`:

```bash
cargo run -p psm-desktop --features startup-preview -- --startup-preview
cargo run -p psm-desktop --features startup-preview -- --startup-preview --scenario slow
cargo run -p psm-desktop --features startup-preview -- --startup-preview --scenario database-locked
cargo run -p psm-desktop --features startup-preview -- --startup-preview --scenario database-corrupt
cargo run -p psm-desktop --features startup-preview -- --startup-preview --scenario safe-mode
cargo run -p psm-desktop --features startup-preview -- --startup-preview --scenario compact
cargo run -p psm-desktop --features startup-preview -- --startup-preview --scenario large-text --locale de
cargo run -p psm-desktop --features startup-preview -- --startup-preview --capture-screenshots docs/screenshots/phase-03
```

Supported scenarios: `normal`, `fast`, `slow`, `first-launch`, `existing-install`, `existing-no-servers`, `database-locked`, `database-corrupt`, `permission-denied`, `missing-artwork`, `delayed-artwork`, `service-failure`, `high-contrast`, `reduced-motion`, `reduced-transparency`, `large-text`, `safe-mode`, `retry-success`, `cancel`, `compact`.
