# Phase 3 Handoff — Startup Experience

## What Phase 2 Provides
- **Theme & tokens (`psm-theme`):** `AppearanceMode` (5 modes), `ThemeConfig`, `SemanticColors`, `TypographyRole`, `spacing`, `radius`, `borders`, `elevation`, `opacity`, `MotionDurations`, `Density`, `MaterialCapability` (Levels 2–4), and `component_styles`.
- **Reusable UI (`psm-ui`):** Local fonts (`bundled_fonts()`), 83 cached Lucide SVGs (`Icon`), cached Level 2 pre-blurred backdrop (`cached_blurred_backdrop()`), bounded `AnimationRegistry` (`tick_subscription()`), and all core buttons, inputs, selection controls, cards, charts, tables, overlays, navigation primitives, and loading/empty/error states.
- **Gallery (`--features ui-gallery -- --ui-gallery`):** Isolated visual inspection & regression harness with 22 interactive sections and `--capture-screenshots <dir>`.
- **Foundation app (`apps/desktop`):** Already registers bundled fonts before frame 1, computes the Level 2 backdrop off the UI thread, renders `views::foundation::view` with `psm-ui` widgets, and preserves safe mode, single-instance guard, real DB initialization, retry, and graceful shutdown.

## Recommended Next Scope (Phase 3)
- Build the production startup splash/initialization screen reusing `psm_ui::components::feedback`, `progress_bar`, `state_panel`, `inline_alert`, and `AnimationRegistry` with honest stage transitions (`ResolvingPaths` → `OpeningDatabase` → `RunningMigrations` → `InitializingServices` → `Ready` / `Failed`).
- Never fabricate startup progress percentages; keep `--safe-mode` opaque fallback and non-destructive DB error recovery intact.
- Keep all Phase 3 work strictly native Rust; do not start Phase 4 shell / custom title bar work before completing Phase 3.

## Open Constraints Inherited from Phases 1–2
- Iced 0.14.0 has no AccessKit screen-reader tree exposure and no Windows 11 Mica/Acrylic blur API.
- `apps/desktop/build.rs` keeps `requireAdministrator` in release builds; debug builds use `asInvoker`.
- Always pass `-j 2` to Cargo commands on low-free-RAM hosts (~6 GB free).
- Pre-existing Phase 1 items: `backup_ops.rs`, `config_service.rs`, `server_service.rs` still import `rusqlite` directly; `reqwest 0.12.28` (via `serenity`) coexists with `0.13.6`.
