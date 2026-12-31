# Native Rust UI Guidelines

All permanent rules are mirrored in `AGENTS.md` (`UI RULE 01`–`UI RULE 25`).

## Core Principles
1. **100% Native Rust UI:** Built strictly on Iced 0.14.0 + WGPU 27. Never reintroduce Tauri, React, WebView, HTML/CSS, JS/TS, or Node tooling.
2. **Strict Crate Boundaries:**
   - `psm-theme` owns appearance modes, color palettes, semantic tokens, typography specs, spacing, radius, borders, elevation, opacity, density, motion durations, glass material resolution, and Iced widget style functions.
   - `psm-ui` owns reusable widgets, embedded fonts, cached Lucide SVG icons, cached pre-blurred backdrop generation, the bounded demand-driven animation registry, keyboard/focus helpers, and responsive layout helpers. `psm-ui` MUST NOT depend on `psm-database`, `psm-services`, or `psm-platform`.
   - `psm-desktop` composes `psm-theme` and `psm-ui` with typed service handles from `psm-services` and `psm-platform`.
3. **Centralized Tokens Only:** Never scatter hardcoded hex colors, font sizes, spacing constants, border radii, or animation durations inside view modules.
4. **Honest Visual States:** Support Normal, Hovered, Pressed, Focused, Selected, Disabled, Loading, and Error states. Never show fabricated percentages, mock servers, or fake connection statuses in production views.
5. **Local Assets Only:** Zero runtime CDNs, remote fonts, or emoji navigation icons. Use bundled `Inter`, `JetBrains Mono`, and `psm_ui::Icon`.
6. **Demand-Driven Motion:** Do not add a permanent 60/120 FPS tick subscription. Only request frames via `AnimationRegistry::tick_subscription()` while at least one transition is active, and honor `MotionPreference::Reduced`.
7. **Restrained Glass & Hierarchy:** Keep shadows subtle, limit pill shapes to status badges/toggles/segmented controls, avoid deeply nested identical cards, and preserve legible contrast on every composited surface (opaque fallback in safe mode, opaque themes, high contrast, and reduced transparency).
8. **Gallery & Preview Isolation:** Demonstration fixtures live strictly inside `apps/desktop/src/gallery/` (`--features ui-gallery`), `apps/desktop/src/startup/preview.rs` (`--features startup-preview`), `apps/desktop/src/shell/preview/` (`--features shell-preview`), and tests.
9. **Startup Integrity:** Follow `STARTUP RULE 01`–`STARTUP RULE 15` in `AGENTS.md`: zero artificial production startup delays, honest progress, non-destructive recovery, and zero post-handoff animation loops.
10. **Shell Integrity:** Follow `SHELL RULE 01`–`SHELL RULE 20` in `AGENTS.md`. Render all future pages inside the Phase 4 shell, use centralized typed routing, and use solid (`a = 1.0`) elevated fills on floating overlays above text to prevent WGPU linear-sRGB ghosting.
