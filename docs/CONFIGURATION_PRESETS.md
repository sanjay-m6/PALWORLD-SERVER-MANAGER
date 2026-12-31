# Gameplay Presets (Phase 6)

## Preset Options (`GameplayPreset`)
Backed by `psm_services::config_generator::ConfigGenerator::from_preset`:
- **Casual** — 2× XP, higher capture rate, zero death penalty, no raids.
- **Balanced** (default) — Standard official dedicated server rates.
- **Performance** — Conservative spawns, lower drop limits, 16-player default cap (game-side entity caps only; zero forced RAM trimming).
- **PvP** — Competitive player-vs-player with item and gear drops.
- **Hardcore** — 0.5× XP, harsher survival rates, raids, and full death penalty.
- **Custom** — Manual edits to Max Players (`1`–`128`), EXP rate, capture rate, gather rate, and difficulty label.

## Safety & Preservation Rules
- Switching away from a customized draft (`custom_modified == true`) displays a solid confirmation overlay (`"Replace custom gameplay settings?"`) and preserves credentials, directory, and ports.
- No `PalWorldSettings.ini` or `Engine.ini` files are written during registration; the selected preset and metadata are stored in SQLite `servers.preset` and `servers.config_json` for future configuration editing.
- Existing server imports skip the Gameplay step so imported configurations remain untouched.
