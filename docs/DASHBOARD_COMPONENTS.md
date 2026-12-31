# Dashboard Components & Visual Specifications (Phase 5)

## Reusable `psm-ui` Additions

| Export | Location | Purpose |
|---|---|---|
| `area_line_chart(...)` | `crates/ui/src/components/data/charts.rs` | Anti-aliased Iced `canvas` area chart with translucent fill, horizontal grid lines, axis labels, `None` gap breaks (never bridges missed/sleep samples), live endpoint dot, and pointer hover crosshair inspection. |
| `cached_server_card_artwork(server_id)` | `crates/ui/src/assets/images.rs` | Lazy cached `400×120` RGBA banners cropped (`crop_top_frac = 0.22`) from local `pal1.jpeg`..`pal5.jpeg` with dark readability scrim, deterministically selected by `server_id.unsigned_abs() % 5`. Caches at most 5 handles process-wide. |

## Dashboard Layout Tokens (`apps/desktop/src/dashboard::config`)

| Token | Value | Notes |
|---|---|---|
| `STAT_CARD_MIN_HEIGHT` | `112.0` px | Fixed aligned height across all four overview cards. |
| `SERVER_CARD_MIN_WIDTH` | `300.0` px | Scaled upward by `text_scale` for accessibility. |
| `SERVER_CARD_MAX_WIDTH` | `420.0` px | Reference upper bound for readability. |
| `SERVER_CARD_ART_HEIGHT` | `104.0` px | Cropped local Palworld header with top/bottom dark scrim. |
| `SERVER_CARD_RADIUS` | `14.0` px | Card corner radius matching Phase 5 spec. |
| `CHART_HEIGHT` | `196.0` px | CPU and memory utilization chart canvas height. |
| `CARD_GAP` | `16.0` px | Horizontal and vertical grid gap. |
| `SECTION_GAP` | `24.0` px | Vertical spacing between major dashboard sections. |
| `LIST_PAGE_SIZE` | `25` rows | Pagination window for List view (`100`–`250`+ fleets). |
| Grid render cap | `48` cards | Guides large fleets to paginated List view. |

## Overlay Opacity Contract

Due to WGPU `Bgra8UnormSrgb` linear-space alpha blending letting white background text ghost through translucent floating panels, all Phase 5 floating overlays (`ConfirmServerDialog`, server context menu, Dashboard Preferences popover) render with solid `a = 1.0` `surface_elevated` fills and crisp borders.

## Status Pill Contrast Over Artwork

When server artwork banners are active (including `LightGlass` and `DarkGlass`), `status_indicator` sits inside a rounded pill container backed by `with_alpha(c.background_secondary, 0.90)` so text/icon contrast remains legible across all five Palworld assets. In `HighContrast` and `SafeMode` (`DarkOpaqueFallback`), artwork is disabled and plain semantic surfaces are rendered.

## Safety Restrictions on Actions

- No destructive one-click operations (`Delete`, `Wipe`, `Force Kill`, `Reset Config`) appear on server cards, list rows, or the context menu.
- `Stop` and `Restart` always route through `ConfirmServerDialog` displaying the server name and known connected player disconnect warning.
- `Start` is blocked if the server is remote, busy, updating, or installing.
