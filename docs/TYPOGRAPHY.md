# Typography & Multilingual Coverage

## Bundled Local Fonts
Registered once before frame 1 via `iced::application::font(...)` from `psm_ui::assets::bundled_fonts()` (zero runtime network access):

| Family | Version | Weights Bundled | Location | License |
| --- | --- | --- | --- | --- |
| Inter | v4.1 | Regular (400), Medium (500), SemiBold (600), Bold (700) | `assets/fonts/inter/` | OFL-1.1 (`assets/licenses/OFL-INTER.txt`) |
| JetBrains Mono | v2.304 | Regular (400), Medium (500), SemiBold (600) | `assets/fonts/jetbrains-mono/` | OFL-1.1 (`assets/licenses/OFL-JETBRAINS-MONO.txt`) |

## Typography Roles (`psm_theme::TypographyRole`)

| Role | Family | Size | Weight | Line Height |
| --- | --- | ---: | --- | ---: |
| `DisplayLarge` | Inter | 36px | Bold (700) | 1.20 |
| `Display` | Inter | 32px | Bold (700) | 1.22 |
| `PageTitle` | Inter | 26px | Semibold (600)* | 1.28 |
| `SectionTitle` | Inter | 20px | Semibold (600) | 1.32 |
| `CardTitle` | Inter | 16px | Semibold (600) | 1.38 |
| `BodyLarge` | Inter | 16px | Normal (400) | 1.50 |
| `Body` | Inter | 14px | Normal (400) | 1.45 |
| `BodySmall` | Inter | 13px | Normal (400) | 1.42 |
| `Label` | Inter | 13px | Medium (500) | 1.38 |
| `Button` | Inter | 14px | Medium (500) | 1.20 |
| `Caption` | Inter | 12px | Normal (400) | 1.35 |
| `Monospace` | JetBrains Mono | 13px | Normal (400) | 1.45 |
| `Console` | JetBrains Mono | 13px | Normal (400) | 1.50 |
| `Metric` | Inter | 28px | Semibold (600) | 1.15 |
| `Badge` | Inter | 11px | Medium (500) | 1.20 |

\* `iced_core::font::Weight` exposes `Normal` (400), `Medium` (500), `Semibold` (600), and `Bold` (700), with no `650` step.

## Multilingual Coverage (Verified in `04-typography.png`)

| Language | Glyph Source | Visual Verification (Windows 11) |
| --- | --- | --- |
| English (`en`), Spanish (`es`), German (`de`), Italian (`it`), Russian (`ru`) | Bundled Inter v4.1 | Clean Latin & Cyrillic glyphs |
| Chinese Simplified (`zh`) | OS fallback (`Microsoft YaHei` on Windows; `Noto` on Linux) | Clean CJK glyphs, zero tofu boxes |
| Tamil (`ta`) | OS fallback (`Nirmala UI` on Windows; `Noto` on Linux) | Clean Tamil glyphs, zero tofu boxes |
