//! Async wizard message handler managing validation attempts, RFD folder selection,
//! bounded port allocation, read-only import, transactional DB registration, and Dashboard sync.

use std::time::Instant;

use iced::Task;
use psm_platform::dialogs::{FileDialogs, NativeFileDialogs};
use psm_services::directory_validation::{assess_directory, suggest_server_directory};
use psm_services::server_import::detect_and_parse_installation;
use psm_services::server_registration::{
    assess_ports, register_server_db_only, suggest_available_ports, test_remote_endpoint,
    LocalPortProbe, RemoteTestStatus,
};
use psm_services::server_service;

use crate::message::Message;
use crate::navigation::{Route, ServerSection};
use crate::server_wizard::message::WizardMessage;
use crate::server_wizard::state::{
    parse_port, GameplayPreset, RegistrationOutcome, WizardMode, WizardState, WizardStep,
};
use crate::server_wizard::validation::validate_step;
use crate::shell::ShellMessage;
use crate::state::AppState;

pub fn handle_wizard_message(
    state: &mut AppState,
    msg: WizardMessage,
    now: Instant,
) -> Task<Message> {
    match msg {
        WizardMessage::SelectMode(next_mode) => {
            if state.wizard.draft.mode == next_mode {
                return Task::none();
            }
            if state.wizard.draft.has_meaningful_edits() {
                state.wizard.pending_method_switch = Some(next_mode);
                return Task::none();
            }
            apply_mode_switch(&mut state.wizard, next_mode, &state.servers);
            Task::none()
        }
        WizardMessage::ConfirmMethodSwitch => {
            if let Some(next_mode) = state.wizard.pending_method_switch.take() {
                apply_mode_switch(&mut state.wizard, next_mode, &state.servers);
            }
            Task::none()
        }
        WizardMessage::CancelMethodSwitch => {
            state.wizard.pending_method_switch = None;
            Task::none()
        }
        WizardMessage::Back => {
            if let Some(prev) = state.wizard.prev_step() {
                state.wizard.step = prev;
                state.wizard.step_error = None;
            }
            Task::none()
        }
        WizardMessage::Continue => {
            if let Err(err) = validate_step(&state.wizard, &state.servers) {
                state.wizard.step_error = Some(err);
                return Task::none();
            }
            state.wizard.step_error = None;
            let next = state.wizard.next_step();
            if let Some(next_step) = next {
                state.wizard.step = next_step;
                // Auto-suggest a free folder name once on entering Directory if untouched.
                if next_step == WizardStep::Directory
                    && !state.wizard.draft.path_manually_edited
                    && state.wizard.draft.install_path.trim().is_empty()
                {
                    let suggested =
                        suggest_server_directory(&state.wizard.draft.display_name, None);
                    state.wizard.draft.install_path = suggested.to_string_lossy().to_string();
                    return spawn_validate_directory(state);
                }
                if next_step == WizardStep::Network {
                    return spawn_validate_ports(state);
                }
            }
            Task::none()
        }
        WizardMessage::JumpToStep(target) => {
            let seq = state.wizard.draft.mode.steps();
            if seq.contains(&target)
                && !matches!(
                    state.wizard.step,
                    WizardStep::Registering | WizardStep::Completed
                )
            {
                state.wizard.step = target;
                state.wizard.step_error = None;
            }
            Task::none()
        }
        WizardMessage::RequestCancel(target) => {
            if state.wizard.is_dirty() {
                state.wizard.discard_target = Some(target);
                Task::none()
            } else {
                state.wizard.reset();
                state.shell.history.guard.clear();
                Task::done(Message::Shell(ShellMessage::Navigate(target)))
            }
        }
        WizardMessage::ConfirmDiscard => {
            let target = state
                .wizard
                .discard_target
                .take()
                .unwrap_or(Route::Dashboard);
            state.wizard.reset();
            state.shell.history.guard.clear();
            Task::done(Message::Shell(ShellMessage::Navigate(target)))
        }
        WizardMessage::CancelDiscard => {
            state.wizard.discard_target = None;
            Task::none()
        }
        WizardMessage::DisplayNameChanged(v) => {
            state.wizard.draft.display_name = v;
            state.wizard.step_error = None;
            if state.wizard.draft.mode == WizardMode::CreateLocal
                && !state.wizard.draft.path_manually_edited
                && !state.wizard.draft.display_name.trim().is_empty()
            {
                let suggested = suggest_server_directory(&state.wizard.draft.display_name, None);
                state.wizard.draft.install_path = suggested.to_string_lossy().to_string();
                state.wizard.dir_assessment = None;
            }
            sync_dirty_guard(state);
            Task::none()
        }
        WizardMessage::DescriptionChanged(v) => {
            state.wizard.draft.description = v;
            sync_dirty_guard(state);
            Task::none()
        }
        WizardMessage::SelectArtwork(idx) => {
            state.wizard.draft.artwork_index = idx;
            sync_dirty_guard(state);
            Task::none()
        }
        WizardMessage::InstallPathChanged(v) => {
            state.wizard.draft.install_path = v;
            state.wizard.draft.path_manually_edited = true;
            state.wizard.dir_assessment = None;
            state.wizard.import_result = None;
            state.wizard.step_error = None;
            sync_dirty_guard(state);
            Task::none()
        }
        WizardMessage::ClearInstallPath => {
            state.wizard.draft.install_path.clear();
            state.wizard.draft.path_manually_edited = true;
            state.wizard.dir_assessment = None;
            state.wizard.import_result = None;
            sync_dirty_guard(state);
            Task::none()
        }
        WizardMessage::BrowseFolder => {
            let title = if state.wizard.draft.mode == WizardMode::ImportExisting {
                "Select Existing Palworld Server Directory"
            } else {
                "Select Installation Directory"
            };
            Task::perform(
                async move {
                    tokio::task::spawn_blocking(move || NativeFileDialogs.pick_folder(title))
                        .await
                        .ok()
                        .flatten()
                },
                |p| Message::Wizard(WizardMessage::FolderPicked(p)),
            )
        }
        WizardMessage::FolderPicked(Some(path)) => {
            state.wizard.draft.install_path = path.to_string_lossy().to_string();
            state.wizard.draft.path_manually_edited = true;
            state.wizard.step_error = None;
            sync_dirty_guard(state);
            if state.wizard.draft.mode == WizardMode::ImportExisting {
                spawn_detect_installation(state)
            } else {
                spawn_validate_directory(state)
            }
        }
        WizardMessage::FolderPicked(None) => Task::none(),
        WizardMessage::ValidateDirectory => spawn_validate_directory(state),
        WizardMessage::DirectoryValidated { attempt_id, result } => {
            if attempt_id != state.wizard.dir_attempt_id {
                return Task::none();
            }
            state.wizard.dir_checking = false;
            state.wizard.dir_assessment = Some(result);
            Task::none()
        }
        WizardMessage::DetectInstallation => spawn_detect_installation(state),
        WizardMessage::InstallationDetected { attempt_id, result } => {
            if attempt_id != state.wizard.import_attempt_id {
                return Task::none();
            }
            state.wizard.import_scanning = false;
            if result.detection.can_import() {
                // Populate manager registration draft without touching any file on disk.
                state.wizard.draft.install_path = result.install_root.to_string_lossy().to_string();
                if let Some(ref name) = result.server_name {
                    state.wizard.draft.display_name = name.clone();
                } else if state.wizard.draft.display_name.trim().is_empty() {
                    state.wizard.draft.display_name = result
                        .install_root
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| "Imported Server".to_string());
                }
                if let Some(ref desc) = result.description {
                    state.wizard.draft.description = desc.clone();
                }
                if let Some(p) = result.game_port {
                    state.wizard.draft.game_port_raw = p.to_string();
                }
                if let Some(p) = result.query_port {
                    state.wizard.draft.query_port_raw = p.to_string();
                }
                if let Some(b) = result.rcon_enabled {
                    state.wizard.draft.rcon_enabled = b;
                }
                if let Some(p) = result.rcon_port {
                    state.wizard.draft.rcon_port_raw = p.to_string();
                }
                if let Some(b) = result.rest_api_enabled {
                    state.wizard.draft.rest_api_enabled = b;
                }
                if let Some(p) = result.rest_api_port {
                    state.wizard.draft.rest_api_port_raw = p.to_string();
                }
                if let Some(n) = result.max_players {
                    state.wizard.draft.max_players_raw = n.to_string();
                }
                if let Some(ref pw) = result.admin_password {
                    state.wizard.draft.admin_password = pw.clone();
                }
                if let Some(ref pw) = result.server_password {
                    state.wizard.draft.server_password = pw.clone();
                }
                if let Some(ref branch) = result.branch {
                    state.wizard.draft.branch = branch.clone();
                    state.wizard.draft.branch_detected_unknown = false;
                } else {
                    state.wizard.draft.branch = "public".to_string();
                    state.wizard.draft.branch_detected_unknown = true;
                }
                sync_dirty_guard(state);
            }
            state.wizard.import_result = Some(result);
            Task::none()
        }
        WizardMessage::OpenExistingServer(server_id) => {
            state.wizard.reset();
            state.shell.history.guard.clear();
            Task::done(Message::Shell(ShellMessage::Navigate(
                Route::ServerDetail {
                    server_id,
                    section: ServerSection::Overview,
                },
            )))
        }
        WizardMessage::BranchChanged(branch) => {
            state.wizard.draft.branch = branch;
            state.wizard.draft.branch_detected_unknown = false;
            sync_dirty_guard(state);
            Task::none()
        }
        WizardMessage::HostChanged(host) => {
            state.wizard.draft.host = host;
            state.wizard.remote_test_status = RemoteTestStatus::NotTested;
            state.wizard.step_error = None;
            sync_dirty_guard(state);
            Task::none()
        }
        WizardMessage::GamePortChanged(v) => {
            state.wizard.draft.game_port_raw = v;
            state.wizard.port_assessment = None;
            state.wizard.step_error = None;
            sync_dirty_guard(state);
            Task::none()
        }
        WizardMessage::QueryPortChanged(v) => {
            state.wizard.draft.query_port_raw = v;
            state.wizard.port_assessment = None;
            state.wizard.step_error = None;
            sync_dirty_guard(state);
            Task::none()
        }
        WizardMessage::RconEnabledToggled(en) => {
            state.wizard.draft.rcon_enabled = en;
            state.wizard.port_assessment = None;
            sync_dirty_guard(state);
            Task::none()
        }
        WizardMessage::RconPortChanged(v) => {
            state.wizard.draft.rcon_port_raw = v;
            state.wizard.port_assessment = None;
            state.wizard.step_error = None;
            sync_dirty_guard(state);
            Task::none()
        }
        WizardMessage::RestApiEnabledToggled(en) => {
            state.wizard.draft.rest_api_enabled = en;
            state.wizard.port_assessment = None;
            state.wizard.remote_test_status = RemoteTestStatus::NotTested;
            sync_dirty_guard(state);
            Task::none()
        }
        WizardMessage::RestApiPortChanged(v) => {
            state.wizard.draft.rest_api_port_raw = v;
            state.wizard.port_assessment = None;
            state.wizard.remote_test_status = RemoteTestStatus::NotTested;
            state.wizard.step_error = None;
            sync_dirty_guard(state);
            Task::none()
        }
        WizardMessage::ValidatePorts => spawn_validate_ports(state),
        WizardMessage::PortsValidated { attempt_id, result } => {
            if attempt_id != state.wizard.port_attempt_id {
                return Task::none();
            }
            state.wizard.ports_checking = false;
            state.wizard.port_assessment = Some(result);
            Task::none()
        }
        WizardMessage::AutoAllocatePorts => {
            let is_remote = state.wizard.draft.mode == WizardMode::RegisterRemote;
            let servers = state.servers.clone();
            state.wizard.ports_checking = true;
            Task::perform(
                async move {
                    tokio::task::spawn_blocking(move || {
                        suggest_available_ports(is_remote, &servers, &LocalPortProbe)
                    })
                    .await
                    .ok()
                    .flatten()
                },
                |ports| Message::Wizard(WizardMessage::PortsAllocated(ports)),
            )
        }
        WizardMessage::PortsAllocated(Some(ports)) => {
            state.wizard.ports_checking = false;
            state.wizard.draft.game_port_raw = ports.game_port.to_string();
            state.wizard.draft.query_port_raw = ports.query_port.to_string();
            state.wizard.draft.rcon_port_raw = ports.rcon_port.to_string();
            state.wizard.draft.rest_api_port_raw = ports.rest_api_port.to_string();
            state.wizard.status_notice = Some("Suggested available ports applied.".to_string());
            spawn_validate_ports(state)
        }
        WizardMessage::PortsAllocated(None) => {
            state.wizard.ports_checking = false;
            state.wizard.step_error =
                Some("No free port combination was found within the safe scan range.".to_string());
            Task::none()
        }
        WizardMessage::ApplyPortSuggestion { role, port } => {
            match role {
                "Game Port" => state.wizard.draft.game_port_raw = port.to_string(),
                "Query Port" => state.wizard.draft.query_port_raw = port.to_string(),
                "RCON Port" => state.wizard.draft.rcon_port_raw = port.to_string(),
                "REST API Port" => state.wizard.draft.rest_api_port_raw = port.to_string(),
                _ => {}
            }
            spawn_validate_ports(state)
        }
        WizardMessage::SelectPreset(preset) => {
            if state.wizard.draft.custom_modified && preset != GameplayPreset::Custom {
                state.wizard.pending_preset_overwrite = Some(preset);
                return Task::none();
            }
            apply_preset(&mut state.wizard.draft, preset);
            sync_dirty_guard(state);
            Task::none()
        }
        WizardMessage::ConfirmPresetOverwrite => {
            if let Some(p) = state.wizard.pending_preset_overwrite.take() {
                apply_preset(&mut state.wizard.draft, p);
                sync_dirty_guard(state);
            }
            Task::none()
        }
        WizardMessage::CancelPresetOverwrite => {
            state.wizard.pending_preset_overwrite = None;
            Task::none()
        }
        WizardMessage::CustomExpRateChanged(v) => {
            state.wizard.draft.custom_exp_rate = v;
            state.wizard.draft.preset = GameplayPreset::Custom;
            state.wizard.draft.custom_modified = true;
            sync_dirty_guard(state);
            Task::none()
        }
        WizardMessage::CustomCaptureRateChanged(v) => {
            state.wizard.draft.custom_capture_rate = v;
            state.wizard.draft.preset = GameplayPreset::Custom;
            state.wizard.draft.custom_modified = true;
            sync_dirty_guard(state);
            Task::none()
        }
        WizardMessage::CustomGatherRateChanged(v) => {
            state.wizard.draft.custom_gather_rate = v;
            state.wizard.draft.preset = GameplayPreset::Custom;
            state.wizard.draft.custom_modified = true;
            sync_dirty_guard(state);
            Task::none()
        }
        WizardMessage::CustomDifficultyChanged(v) => {
            state.wizard.draft.custom_difficulty = v;
            state.wizard.draft.preset = GameplayPreset::Custom;
            state.wizard.draft.custom_modified = true;
            sync_dirty_guard(state);
            Task::none()
        }
        WizardMessage::MaxPlayersChanged(v) => {
            state.wizard.draft.max_players_raw = v;
            state.wizard.step_error = None;
            sync_dirty_guard(state);
            Task::none()
        }
        WizardMessage::AdminPasswordChanged(v) => {
            state.wizard.draft.admin_password = v;
            state.wizard.remote_test_status = RemoteTestStatus::NotTested;
            sync_dirty_guard(state);
            Task::none()
        }
        WizardMessage::ToggleAdminPasswordReveal => {
            state.wizard.draft.admin_password_revealed =
                !state.wizard.draft.admin_password_revealed;
            Task::none()
        }
        WizardMessage::ServerPasswordChanged(v) => {
            state.wizard.draft.server_password = v;
            sync_dirty_guard(state);
            Task::none()
        }
        WizardMessage::ToggleServerPasswordReveal => {
            state.wizard.draft.server_password_revealed =
                !state.wizard.draft.server_password_revealed;
            Task::none()
        }
        WizardMessage::PublicToggled(v) => {
            state.wizard.draft.is_public = v;
            sync_dirty_guard(state);
            Task::none()
        }
        WizardMessage::AutoStartToggled(v) => {
            state.wizard.draft.auto_start = v;
            sync_dirty_guard(state);
            Task::none()
        }
        WizardMessage::AutoRestartToggled(v) => {
            state.wizard.draft.auto_restart = v;
            sync_dirty_guard(state);
            Task::none()
        }
        WizardMessage::RunAsAdminToggled(v) => {
            state.wizard.draft.run_as_admin = v;
            sync_dirty_guard(state);
            Task::none()
        }
        WizardMessage::OptimizeRamToggled(v) => {
            state.wizard.draft.optimize_ram = v;
            sync_dirty_guard(state);
            Task::none()
        }
        WizardMessage::TestRemoteConnection => {
            state.wizard.remote_attempt_id += 1;
            let attempt_id = state.wizard.remote_attempt_id;
            state.wizard.remote_testing = true;
            let host = state.wizard.draft.host.clone();
            let rest_enabled = state.wizard.draft.rest_api_enabled;
            let rest_port = parse_port(&state.wizard.draft.rest_api_port_raw).unwrap_or(8212);
            let admin_pw = state.wizard.draft.admin_password.clone();
            Task::perform(
                async move { test_remote_endpoint(&host, rest_enabled, rest_port, &admin_pw).await },
                move |status| {
                    Message::Wizard(WizardMessage::RemoteConnectionTested { attempt_id, status })
                },
            )
        }
        WizardMessage::CancelRemoteTest => {
            state.wizard.remote_attempt_id += 1;
            state.wizard.remote_testing = false;
            Task::none()
        }
        WizardMessage::RemoteConnectionTested { attempt_id, status } => {
            if attempt_id != state.wizard.remote_attempt_id {
                return Task::none();
            }
            state.wizard.remote_testing = false;
            state.wizard.remote_test_status = status;
            Task::none()
        }
        WizardMessage::SubmitRegistration => {
            if state.wizard.submitting || state.wizard.step == WizardStep::Completed {
                return Task::none();
            }
            if let Err(err) = validate_step(&state.wizard, &state.servers) {
                state.wizard.registration_error = Some(err);
                return Task::none();
            }
            let Some(hub) = state.hub.clone() else {
                state.wizard.registration_error =
                    Some("Backend service hub is not initialized.".to_string());
                return Task::none();
            };
            state.wizard.submitting = true;
            state.wizard.registration_error = None;
            state.wizard.step = WizardStep::Registering;
            let readiness = state.wizard.resolved_readiness();
            let spec = state.wizard.draft.build_registration_spec(readiness);
            let remote_verified = matches!(
                state.wizard.remote_test_status,
                RemoteTestStatus::Connected(_)
            );
            Task::perform(
                async move { register_server_db_only(&hub, spec, remote_verified).await },
                |res| Message::Wizard(WizardMessage::RegistrationFinished(res)),
            )
        }
        WizardMessage::RegistrationFinished(result) => {
            state.wizard.submitting = false;
            match result {
                Ok(server) => {
                    let server_id = server.id;
                    // Merge committed record immediately so inventory stays accurate even if refresh fails.
                    if let Some(existing) = state.servers.iter_mut().find(|s| s.id == server_id) {
                        *existing = server.clone();
                    } else {
                        state.servers.push(server.clone());
                    }
                    let readiness = state.wizard.resolved_readiness();
                    let remote_verified = matches!(
                        state.wizard.remote_test_status,
                        RemoteTestStatus::Connected(_)
                    );
                    state.wizard.outcome = Some(RegistrationOutcome {
                        server,
                        mode: state.wizard.draft.mode,
                        readiness,
                        remote_verified,
                        sync_warning: None,
                    });
                    state.wizard.step = WizardStep::Completed;
                    state.shell.history.guard.clear();

                    let refresh_task =
                        crate::dashboard::update::schedule_immediate_refresh(state, true, now);
                    if let Some(hub) = state.hub.clone() {
                        let sync_task = Task::perform(
                            async move { server_service::get_servers(&hub).await },
                            move |res| {
                                Message::Wizard(WizardMessage::InventorySynced {
                                    server_id,
                                    result: res,
                                })
                            },
                        );
                        return Task::batch([refresh_task, sync_task]);
                    }
                    refresh_task
                }
                Err(err) => {
                    state.wizard.step = WizardStep::FinalReview;
                    state.wizard.registration_error = Some(err);
                    Task::none()
                }
            }
        }
        WizardMessage::InventorySynced {
            server_id: _,
            result,
        } => {
            match result {
                Ok(servers) => {
                    state.servers = servers;
                    state.dashboard.prune_removed_servers(&state.servers);
                    if let Some(ref mut outcome) = state.wizard.outcome {
                        outcome.sync_warning = None;
                    }
                }
                Err(err) => {
                    // Registration ALREADY committed — record recoverable sync warning only.
                    if let Some(ref mut outcome) = state.wizard.outcome {
                        outcome.sync_warning = Some(format!(
                            "Server was saved, but refreshing the full inventory failed: {err}"
                        ));
                    }
                }
            }
            Task::none()
        }
        WizardMessage::RetryInventorySync => {
            let Some(hub) = state.hub.clone() else {
                return Task::none();
            };
            let server_id = state
                .wizard
                .outcome
                .as_ref()
                .map(|o| o.server.id)
                .unwrap_or(0);
            Task::perform(
                async move { server_service::get_servers(&hub).await },
                move |res| {
                    Message::Wizard(WizardMessage::InventorySynced {
                        server_id,
                        result: res,
                    })
                },
            )
        }
        WizardMessage::FinishToDashboard => {
            state.wizard.reset();
            state.shell.history.guard.clear();
            let nav = Task::done(Message::Shell(ShellMessage::Navigate(Route::Dashboard)));
            let refresh = crate::dashboard::update::schedule_immediate_refresh(state, true, now);
            Task::batch([nav, refresh])
        }
        WizardMessage::FinishToServer(server_id) => {
            state.wizard.reset();
            state.shell.history.guard.clear();
            Task::done(Message::Shell(ShellMessage::Navigate(
                Route::ServerDetail {
                    server_id,
                    section: ServerSection::Overview,
                },
            )))
        }
    }
}

fn spawn_validate_directory(state: &mut AppState) -> Task<Message> {
    state.wizard.dir_attempt_id += 1;
    let attempt_id = state.wizard.dir_attempt_id;
    state.wizard.dir_checking = true;
    let path = state.wizard.draft.install_path.clone();
    let servers = state.servers.clone();
    Task::perform(
        async move {
            tokio::task::spawn_blocking(move || assess_directory(&path, &servers))
                .await
                .unwrap_or_else(
                    |e| psm_services::directory_validation::DirectoryAssessment {
                        raw_input: String::new(),
                        normalized: std::path::PathBuf::new(),
                        status:
                            psm_services::directory_validation::DirectoryStatus::PermissionDenied,
                        exists: false,
                        is_dir: false,
                        is_empty: None,
                        has_palworld_indicators: false,
                        overlapping_server: None,
                        disk_available_bytes: None,
                        message: format!("Validation task failed: {e}"),
                        permission_uncertain: true,
                    },
                )
        },
        move |result| Message::Wizard(WizardMessage::DirectoryValidated { attempt_id, result }),
    )
}

fn spawn_detect_installation(state: &mut AppState) -> Task<Message> {
    state.wizard.import_attempt_id += 1;
    let attempt_id = state.wizard.import_attempt_id;
    state.wizard.import_scanning = true;
    let path = state.wizard.draft.install_path.clone();
    let servers = state.servers.clone();
    Task::perform(
        async move {
            tokio::task::spawn_blocking(move || detect_and_parse_installation(&path, &servers))
                .await
                .unwrap_or_else(|e| {
                    psm_services::server_import::ImportedConfiguration::empty(
                        std::path::PathBuf::new(),
                        format!("Inspection task failed: {e}"),
                    )
                })
        },
        move |result| Message::Wizard(WizardMessage::InstallationDetected { attempt_id, result }),
    )
}

fn spawn_validate_ports(state: &mut AppState) -> Task<Message> {
    let Some(ports) = state.wizard.draft.parsed_ports() else {
        state.wizard.port_assessment = None;
        return Task::none();
    };
    state.wizard.port_attempt_id += 1;
    let attempt_id = state.wizard.port_attempt_id;
    state.wizard.ports_checking = true;
    let is_remote = state.wizard.draft.mode == WizardMode::RegisterRemote;
    let rcon = state.wizard.draft.rcon_enabled;
    let rest = state.wizard.draft.rest_api_enabled;
    let servers = state.servers.clone();
    Task::perform(
        async move {
            tokio::task::spawn_blocking(move || {
                assess_ports(&ports, is_remote, rcon, rest, &servers, &LocalPortProbe)
            })
            .await
            .ok()
        },
        move |opt| match opt {
            Some(result) => Message::Wizard(WizardMessage::PortsValidated { attempt_id, result }),
            None => Message::Wizard(WizardMessage::PortsValidated {
                attempt_id,
                result: assess_ports(
                    &psm_core::models::ServerPorts {
                        game_port: 8211,
                        query_port: 27015,
                        rcon_port: 25575,
                        rest_api_port: 8212,
                    },
                    is_remote,
                    rcon,
                    rest,
                    &[],
                    &LocalPortProbe,
                ),
            }),
        },
    )
}

fn apply_mode_switch(
    wizard: &mut WizardState,
    next_mode: WizardMode,
    _servers: &[psm_core::models::Server],
) {
    wizard.draft.mode = next_mode;
    wizard.step_error = None;
    wizard.dir_assessment = None;
    wizard.import_result = None;
    wizard.port_assessment = None;
    wizard.remote_test_status = RemoteTestStatus::NotTested;
    if next_mode == WizardMode::RegisterRemote {
        wizard.draft.host = String::new();
    } else if wizard.draft.host.is_empty() {
        wizard.draft.host = "127.0.0.1".to_string();
    }
}

fn apply_preset(draft: &mut crate::server_wizard::state::WizardDraft, preset: GameplayPreset) {
    draft.preset = preset;
    draft.custom_modified = false;
    let cfg = psm_services::config_generator::ConfigGenerator::from_preset(preset.label());
    draft.custom_exp_rate = format!("{:.1}", cfg.exp_rate);
    draft.custom_capture_rate = format!("{:.1}", cfg.pal_capture_rate);
    draft.custom_gather_rate = format!("{:.1}", cfg.collection_drop_rate);
    draft.custom_difficulty = cfg.difficulty;
    if preset != GameplayPreset::Custom {
        draft.max_players_raw = cfg.server_player_max_num.to_string();
    }
}

fn sync_dirty_guard(state: &mut AppState) {
    if state.wizard.is_dirty() {
        state
            .shell
            .history
            .guard
            .mark_dirty("Server creation wizard has unsaved changes.");
    } else {
        state.shell.history.guard.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitized_draft_excludes_passwords_and_tracks_mode_sequences() {
        let mut s = WizardState::default();
        s.draft.display_name = "Test".into();
        s.draft.admin_password = "SuperSecretPassword!".into();
        s.draft.server_password = "JoinPassword!".into();
        let snap_dbg = format!("{:?}", s.draft.to_sanitized_snapshot());
        assert!(!snap_dbg.contains("SuperSecretPassword!"));
        assert!(!snap_dbg.contains("JoinPassword!"));

        assert_eq!(WizardMode::CreateLocal.steps().len(), 8);
        assert_eq!(WizardMode::ImportExisting.steps().len(), 7);
        assert_eq!(WizardMode::RegisterRemote.steps().len(), 4);
        assert!(WizardMode::RegisterRemote
            .steps()
            .iter()
            .all(|&st| st != WizardStep::Directory));
    }

    #[test]
    fn stale_async_directory_result_is_rejected() {
        let mut app = AppState::new(false);
        app.wizard.dir_attempt_id = 5;
        let stale = psm_services::directory_validation::DirectoryAssessment {
            raw_input: "old".into(),
            normalized: std::path::PathBuf::from("old"),
            status: psm_services::directory_validation::DirectoryStatus::AbsentReady,
            exists: false,
            is_dir: false,
            is_empty: None,
            has_palworld_indicators: false,
            overlapping_server: None,
            disk_available_bytes: None,
            message: "stale".into(),
            permission_uncertain: true,
        };
        let _ = handle_wizard_message(
            &mut app,
            WizardMessage::DirectoryValidated {
                attempt_id: 4,
                result: stale,
            },
            Instant::now(),
        );
        assert!(app.wizard.dir_assessment.is_none());
    }
}
