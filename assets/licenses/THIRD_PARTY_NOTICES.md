# Third-Party Notices & Asset Attribution

## Application Code
- **Palworld Server Manager** — Copyright © 2026 Sanjay, licensed under Apache-2.0 (`assets/licenses/LICENSE-APACHE-2.0` and root `LICENSE`).

## Migrated Local Assets (Phase 1)
- `assets/icons/*` — Application icons migrated from `src-tauri/icons/` (repository-owned branding assets).
- `assets/images/pal.png` — Application emblem migrated from `src/Asset/pal.png` (identical to removed `public/app-icon.png`, SHA-256 verified).
- `assets/images/banner.png` — Banner graphic migrated from `public/banner.png`.
- `assets/backgrounds/pal1.jpeg`..`pal5.jpeg` — Background artwork migrated from `src/Asset/`.
- `assets/data/pal_database.json` — Exported from `src/lib/palDatabase.ts` (tag `v1.11.0`).
- `locales/legacy/*` — Exported legacy translation strings (`en`, `es`, `de`, `zh`, `it`, `ta`, `ru`) from `src/lib/i18n.ts` (tag `v1.11.0`).

## Bundled Local Fonts & Icon Libraries (Phase 2)
- **Inter v4.1** (`assets/fonts/inter/Inter-{Regular,Medium,SemiBold,Bold}.ttf`)
  - Upstream: https://github.com/rsms/inter
  - License: SIL Open Font License 1.1 (`assets/licenses/OFL-INTER.txt`)
- **JetBrains Mono v2.304** (`assets/fonts/jetbrains-mono/JetBrainsMono-{Regular,Medium,SemiBold}.ttf`)
  - Upstream: https://github.com/JetBrains/JetBrainsMono
  - License: SIL Open Font License 1.1 (`assets/licenses/OFL-JETBRAINS-MONO.txt`)
- **Lucide Icons v1.96.0** (83 selected SVGs under `assets/icons/lucide/` + `manifest.json`)
  - Upstream: https://github.com/lucide-icons/lucide
  - License: ISC License (`assets/licenses/ISC-LUCIDE.txt`)

## Rust Crate Dependencies
See `docs/DEPENDENCIES.md` for every crate dependency and its purpose.
