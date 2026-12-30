# Color System & Appearance Modes

Five appearance modes are defined in `psm_theme::AppearanceMode`:
1. `DarkGlass` — preferred dark mode with translucent surfaces over the Level 2 cached backdrop.
2. `DarkOpaqueFallback` — solid dark surfaces (used automatically in `--safe-mode`).
3. `LightGlass` — light frosted theme with translucent surfaces.
4. `LightOpaque` — solid light surfaces.
5. `HighContrast` — maximum-contrast opaque dark mode with bright yellow focus rings.

## Base Palettes

| Token | Dark (`dark::*`) | Light (`light::*`) |
| --- | --- | --- |
| Application background | `#090E17` | `#F1F5F9` |
| Secondary background | `#101824` | `#E8EEF5` |
| Surface | `#192536` | `#FFFFFF` |
| Elevated surface | `#223044` | `#F8FAFC` |
| Selected surface | `#153B4D` | `#D9F3FA` |
| Primary accent | `#32D4F5` | `#007D96` |
| Secondary accent | `#818CF8` | `#5548C8` |
| Success | `#34D399` | `#047857` |
| Warning | `#FBBF24` | `#A16207` |
| Danger | `#FB7185` | `#BE123C` |
| Primary text | `#F3F6FB` | `#101828` |
| Secondary text | `#A2AEC0` | `#475569` |
| Muted text | `#8492A8` | `#64748B` |

## Semantic Roles & Contrast
`SemanticColors` exposes 26 roles (`background`, `background_secondary`, `surface`, `surface_elevated`, `surface_interactive`, `surface_selected`, `surface_disabled`, `text_primary`, `text_secondary`, `text_muted`, `text_disabled`, `accent`, `accent_hover`, `accent_pressed`, `accent_foreground`, `accent_secondary`, `border_subtle`, `border_default`, `border_strong`, `focus_ring`, `success`, `warning`, `danger`, `information`, `overlay_scrim`, `shadow`).

`readable_on()` automatically chooses dark foreground text (`#07131A`) on bright cyan `#32D4F5` buttons instead of white, verified by `semantic::tests::dark_cyan_uses_dark_foreground_not_white` and `semantic::tests::all_five_modes_meet_body_text_contrast` (≥ 4.5:1 composited).
