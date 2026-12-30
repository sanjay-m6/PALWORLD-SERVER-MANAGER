# UI Guidelines — Liquid Glass + Fluent Native Design

## Visual Identity Tokens (`crates/theme`)

| Token | Value | Usage |
| --- | --- | --- |
| Background | `#0B1019` | Primary window canvas |
| Secondary background | `#111925` | Navigation rails, headers, recessed areas |
| Surface | `#182331` | Cards, panels, interactive containers |
| Primary accent | `#38D5F5` | Focus rings, primary actions, active states |
| Secondary accent | `#818CF8` | Secondary highlights, metadata accents |
| Success | `#34D399` | Healthy / connected / online states |
| Warning | `#FBBF24` | Safe mode, pending phases, caution states |
| Error / Danger | `#F87171` | Failed init, errors, destructive actions |
| Primary text | `#F4F7FB` | Titles and body text |
| Secondary text | `#A0AEC0` | Labels, hints, metadata |

## Geometry & Spacing
- Spacing follows a **4px / 8px** grid (`4, 8, 12, 16, 20, 24, 32, 40`).
- Corner radii: window `16px`, panel `14px`, button `9px`, badge `999px` (pill).
- Borders: subtle translucent `1px` edge strokes that maintain clear contrast.

## Typography
- Primary UI font: `Inter` (planned local bundle in Phase 2; system sans fallback in Phase 1).
- Console / paths / identifiers: `JetBrains Mono` (planned local bundle in Phase 2; system monospace fallback in Phase 1).
- No remote Google Fonts or runtime CDN downloads.

## Iconography
- Planned local icon set: `Lucide` SVG icons (Phase 2).
- No emoji as production navigation icons.
- No mixed icon libraries.

## Glass & Opaque Fallbacks
- Translucent surface fills must preserve readable foreground contrast (`>= 4.5:1` target for body copy).
- `AppearanceMode::DarkOpaqueFallback` provides zero-blur solid surfaces for lower-cost rendering or constrained GPU drivers.

## Animation Durations (Reserved Tokens for Phase 2+)
- Button hover: `120ms`
- Button press: `80ms`
- Dropdown: `150ms`
- Sidebar expansion: `220ms`
- Tab transition: `180ms`
- Modal opening: `200ms`
- Notification: `240ms`
- Page transition: `220ms`
- Splash transition: `300ms`
- Chart transition: `350ms`
- Animations must halt redraws completely when idle.

## Responsive & DPI Requirements
- Initial window: `1400 × 900` logical pixels, centered.
- Minimum supported size: `1024 × 640` logical pixels (updated from legacy `1200 × 700`).
- Use scrollable containers and flexible column/row layouts to adapt cleanly at smaller dimensions and high-DPI scaling (`perMonitorV2`).
- Phase 1 uses standard native window decorations; custom frameless title bar moves to Phase 4.
