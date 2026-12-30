# Third-Party Notices & Asset Attribution

## Application Code
- **Palworld Server Manager** — Copyright © 2026 Sanjay, licensed under Apache-2.0 (`assets/licenses/LICENSE-APACHE-2.0` and root `LICENSE`).

## Migrated Local Assets
- `assets/icons/*` — Application icons migrated from `src-tauri/icons/` (repository-owned branding assets).
- `assets/images/pal.png` — Application emblem migrated from `src/Asset/pal.png` (identical to removed `public/app-icon.png`, SHA-256 verified).
- `assets/images/banner.png` — Banner graphic migrated from `public/banner.png`.
- `assets/backgrounds/pal1.jpeg`..`pal5.jpeg` — Background artwork migrated from `src/Asset/`.
- `assets/data/pal_database.json` — Exported from `src/lib/palDatabase.ts` (tag `v1.11.0`).
- `locales/legacy/*` — Exported legacy translation strings (`en`, `es`, `de`, `zh`, `it`, `ta`, `ru`) from `src/lib/i18n.ts` (tag `v1.11.0`).

## Planned Local Assets (Phase 2)
- `Inter` font family (SIL Open Font License 1.1) — not yet bundled in Phase 1; system sans fallback used.
- `JetBrains Mono` font family (SIL Open Font License 1.1) — not yet bundled in Phase 1; system monospace fallback used.
- `Lucide` SVG icons (ISC License) — not yet bundled in Phase 1.

## Rust Crate Dependencies
See `docs/DEPENDENCIES.md` for every crate dependency and its purpose.
