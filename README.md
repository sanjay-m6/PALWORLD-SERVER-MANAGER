# Palworld Server Manager

> **Native Rust Rework (`2.0.0-alpha.1` — Phase 1 Foundation)**
>
> The legacy Tauri 2 + React 19 release is preserved in Git at tag **`v1.11.0`** (`800c7fe`).
> This branch is migrating the entire application to a **100% native Rust** desktop stack powered by **Iced 0.14 + WGPU**, with no Tauri, React, Node.js, or WebView runtime.

## Quick Start (Development)

Requirements:
- Rust stable toolchain (`rust-toolchain.toml` pins `stable` with `rustfmt` and `clippy`)
- Platform graphics drivers compatible with WGPU (DirectX 12 / Vulkan / Metal)

```bash
cargo run -p psm-desktop
```

Run in safe mode (skips scheduler, Discord bot auto-start, and server auto-start):

```bash
cargo run -p psm-desktop -- --safe-mode
```

Build a release binary:

```bash
cargo build --release -p psm-desktop
```

## Verification

```bash
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Architecture & Docs

- [AGENTS.md](AGENTS.md) — Permanent engineering rules
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — Native Cargo workspace & dependency boundaries
- [docs/PHASE_STATUS.md](docs/PHASE_STATUS.md) — Current migration progress
- [docs/ROADMAP.md](docs/ROADMAP.md) — 20-phase rework roadmap
- [docs/COMMAND_MAPPING.md](docs/COMMAND_MAPPING.md) — All 114 legacy commands mapped
- [docs/EVENT_MAPPING.md](docs/EVENT_MAPPING.md) — Legacy Tauri events → typed `AppEvent`
- [docs/DATABASE_COMPATIBILITY.md](docs/DATABASE_COMPATIBILITY.md) — `palworld_manager.db` paths & recovery

## License

Apache-2.0 — see [LICENSE](LICENSE). Copyright © 2026 Sanjay.
