# Local SVG Icon Library

## Source & Licensing
- **Upstream:** Lucide v1.96.0 (https://github.com/lucide-icons/lucide)
- **License:** ISC (`assets/licenses/ISC-LUCIDE.txt`)
- **Storage:** 83 curated SVG files embedded via `include_bytes!` from `assets/icons/lucide/` (indexed in `assets/icons/lucide/manifest.json`).
- **Caching:** `psm_ui::Icon::handle()` parses and stores each `iced::widget::svg::Handle` once in a `OnceLock<HashMap<Icon, svg::Handle>>` — zero reparsing on redraw.

## Optical Sizes (`psm_ui::IconSize`)
- `Xs` 12px · `Sm` 14px (compact actions) · `Md` 16px (buttons/status) · `Lg` 18px · `Xl` 20px (navigation) · `Xxl` 24px · `EmptyState` 40px · `Hero` 48px.

## Renamed Upstream Icons & Ergonomic Aliases
Lucide v1.96.0 renamed several older icon filenames; `psm_ui::Icon` stores the real upstream variants and provides const aliases:
- `Icon::Dashboard` → `Icon::LayoutDashboard` (`layout-dashboard.svg`)
- `Icon::AlertTriangle` → `Icon::TriangleExclamationPoint` (`triangle-exclamation-point.svg`)
- `Icon::HelpCircle` → `Icon::CircleQuestionMark` (`circle-question-mark.svg`)
- `Icon::Trash2` → `Icon::Trash` (`trash.svg`)
- `Icon::Unlock` → `Icon::LockOpen` (`lock-open.svg`)
- `Icon::Filter` → `Icon::Funnel` (`funnel.svg`)
- `Icon::CircleWarning` → `Icon::CircleExclamationPoint` (`circle-exclamation-point.svg`)

Additional security/info icons bundled: `shield-exclamation-point.svg`, `shield-x.svg`, `info.svg`.

## Automated Validation
`psm_ui::assets::icons::tests::every_registered_icon_contains_valid_svg_markup` verifies all 83 embedded files contain valid UTF-8 `<svg>...</svg>` markup and build handles cleanly.
