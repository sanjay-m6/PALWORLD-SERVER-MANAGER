# Liquid Glass & Frosted Surface Rendering

## Honest Capability Hierarchy
Iced 0.14.0 (`iced_core::window::settings::windows::PlatformSpecific`) does **not** expose Windows 11 Mica/Acrylic OS backdrop blur (`drag_and_drop`, `skip_taskbar`, `undecorated_shadow`, and `corner_preference` only). **Level 1 live OS/GPU backdrop blur is NOT claimed.**

`psm_theme::MaterialCapability` reports the active rendering level honestly in both code and the UI:

| Level | Enum Variant | Behavior |
| --- | --- | --- |
| Level 2 | `Level2CachedBackdrop` | Downsampled `assets/backgrounds/pal1.jpeg` (`320×180`) blurred once off the UI thread via `imageops::fast_blur(12.0)` (`tokio::task::spawn_blocking`), cached in a `OnceLock<Option<Handle>>`, and layered behind translucent tinted panels (`0` per-frame GPU blur passes). |
| Level 3 | `Level3TranslucentTint` | Layered alpha-tinted surfaces with hairline borders and soft shadows before the cached backdrop finishes loading or when no backdrop image is available. |
| Level 4 | `Level4OpaqueFallback` | Zero-transparency solid surfaces used automatically in `--safe-mode`, `DarkOpaqueFallback`, `LightOpaque`, `HighContrast`, and `reduced_transparency`. |

## Material Variants (`psm_theme::MaterialVariant`)
`WindowBackground`, `SidebarGlass`, `ToolbarGlass`, `ContentSurface`, `ElevatedCard`, `FloatingPanel`, `ModalGlass`, `DropdownGlass`, `TooltipSurface`, `OpaqueSurface`.

All glass materials degrade gracefully to clean opaque surfaces with zero unreadable text or missing borders when blur/transparency are disabled.
