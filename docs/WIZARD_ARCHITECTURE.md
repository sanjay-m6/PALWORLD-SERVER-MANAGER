# Wizard Architecture (Phase 6)

## Module Layout
- Logic & state: `apps/desktop/src/server_wizard/`
  - `mod.rs` — module exports & centralized `config` layout tokens (`MAX_CONTENT_WIDTH`, `STEPPER_WIDTH`, `FOOTER_HEIGHT`, `STEP_INDICATOR_SIZE`, `FIELD_GAP`, `SECTION_GAP`, `METHOD_CARD_RADIUS`).
  - `state.rs` — `WizardMode`, `WizardStep`, `GameplayPreset`, `SanitizedDraftSnapshot`, `WizardDraft`, `RegistrationOutcome`, `WizardState`.
  - `message.rs` — typed `WizardMessage` enum.
  - `validation.rs` — pure display-name, host (IPv4/IPv6/hostname rejecting unspecified IPs), step gating, and `collect_review_issues`.
  - `update.rs` — async RFD folder picker (`NativeFileDialogs`), attempt-ID stale-result rejection, read-only import dispatch, bounded port assessment/allocation, confirmations, DB-only submission, inventory sync recovery.
  - `preview/{mod.rs,specs.rs}` — isolated `#[cfg(feature = "wizard-preview")]` harness & 30 synthetic capture specs.
- Views: `apps/desktop/src/views/server_wizard/`
  - `mod.rs` — layout container, pinned `68px` footer, solid (`a = 1.0`) confirmation overlays.
  - `stepper.rs`, `method.rs`, `identity.rs`, `directory.rs`, `import_views.rs`, `branch_network.rs`, `gameplay_security.rs`, `remote.rs`, `review.rs`, `completion.rs`.
- Services: `crates/services/src/{directory_validation,server_import,server_registration}.rs` + `ini_parser.rs` fix.
- Database: `crates/database/src/servers.rs` (`RegistrationDbError`, `Database::register_server_tx`).

## Async & State Safety
- Uses monotonic attempt IDs (`dir_attempt_id`, `import_attempt_id`, `port_attempt_id`, `remote_attempt_id`) so late background results never overwrite newer inputs.
- Runs all filesystem inspection, INI parsing, port probing, and SQLite transactions off the UI thread (`tokio::task::spawn_blocking` / async timeout).
- Reuses the single `ServiceHub` and `AppState::servers`; zero duplicate DB pools or `sysinfo::System` instances.
- Zero external crates added; single `wgpu v27.0.1`, `winit v0.30.13`, `sysinfo v0.38.4`.

## Shell Scroll Integration
`apps/desktop/src/views/shell/mod.rs` omits its outer `scrollable` specifically when `Route::CreateServer` is active so the wizard owns independent inner scroll areas while keeping its `68px` footer pinned and reachable at `1024×640`.
