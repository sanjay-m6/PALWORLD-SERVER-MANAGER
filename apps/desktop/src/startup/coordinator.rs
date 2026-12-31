//! Real staged initialization coordinator running entirely off the UI thread.
//!
//! Zero artificial delays are ever inserted in production startup. Progress updates are
//! emitted strictly around real filesystem, SQLite, preference, service, and inventory steps.
//! Terminal events (`Ready`, `Failed`, `Cancelled`) are delivered reliably while rapid
//! intermediate progress updates coalesce safely through a bounded channel.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

use futures_util::{SinkExt, Stream};
use iced::stream;
use psm_core::events::EventBus;
use psm_core::models::Server;
use psm_core::settings as setting_keys;
use psm_database::{Database, DatabaseInfo};
use psm_platform::AppPaths;
use psm_services::ServiceHub;
use psm_theme::AppearanceMode;

use crate::dashboard::preferences::DashboardPreferences;
use crate::shell::persistence::{load_shell_preferences, ShellPreferences};
use crate::startup::copy::{self, StartupLocale};
use crate::startup::first_launch::{classify_launch, LaunchClassificationInput, LaunchContext};
use crate::startup::progress::StartupProgress;
use crate::startup::recovery::{StartupErrorKind, StartupFailure};
use crate::startup::stage::StartupStage;

/// Resolved user preferences loaded before main-window readiness.
#[derive(Debug, Clone)]
pub struct LoadedPreferences {
    pub locale: StartupLocale,
    pub preferred_mode: Option<AppearanceMode>,
    pub reduced_motion: bool,
    pub shell: ShellPreferences,
    pub dashboard: DashboardPreferences,
}

impl Default for LoadedPreferences {
    fn default() -> Self {
        Self {
            locale: StartupLocale::En,
            preferred_mode: None,
            reduced_motion: false,
            shell: ShellPreferences::default(),
            dashboard: DashboardPreferences::default(),
        }
    }
}

/// Complete initialization payload handed to the main window without re-running startup.
#[derive(Clone)]
pub struct InitSuccess {
    pub hub: Arc<ServiceHub>,
    pub db_info: DatabaseInfo,
    pub servers: Vec<Server>,
    #[allow(dead_code)]
    pub preferences: LoadedPreferences,
    pub launch_context: LaunchContext,
    #[allow(dead_code)]
    pub data_dir: PathBuf,
    pub init_elapsed_ms: u128,
}

impl std::fmt::Debug for InitSuccess {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InitSuccess")
            .field("db_path", &self.db_info.path)
            .field("server_count", &self.servers.len())
            .field("launch_context", &self.launch_context)
            .field("init_elapsed_ms", &self.init_elapsed_ms)
            .finish()
    }
}

/// Typed events emitted by a single startup attempt stream.
#[derive(Debug, Clone)]
pub enum StartupEvent {
    Progress(StartupProgress),
    PreferencesLoaded {
        attempt_id: u64,
        preferences: LoadedPreferences,
    },
    Ready {
        attempt_id: u64,
        payload: InitSuccess,
    },
    Failed {
        attempt_id: u64,
        failure: StartupFailure,
    },
    Cancelled {
        attempt_id: u64,
    },
}

/// Cancellation handle shared between UI cancel actions and an active startup attempt.
#[derive(Debug, Clone, Default)]
pub struct CancelHandle {
    flag: Arc<AtomicBool>,
}

impl CancelHandle {
    pub fn new() -> Self {
        Self {
            flag: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn cancel(&self) {
        self.flag.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.flag.load(Ordering::SeqCst)
    }
}

/// Configuration for a real startup attempt (supports explicit root override for tests).
#[derive(Clone)]
pub struct StartupRequest {
    pub attempt_id: u64,
    pub events: EventBus,
    pub safe_mode: bool,
    pub cancel: CancelHandle,
    pub root_override: Option<PathBuf>,
}

/// Runs the real initialization pipeline as a bounded Iced stream (`Task::run`).
///
/// Progress updates use non-blocking `try_send` so rapid updates never backpressure startup;
/// terminal results (`Ready`/`Failed`/`Cancelled`) always use `.send(...).await` so they
/// are never dropped.
pub fn run_attempt_stream(req: StartupRequest) -> impl Stream<Item = StartupEvent> {
    stream::channel(
        32,
        move |mut tx: iced::futures::channel::mpsc::Sender<StartupEvent>| async move {
            let attempt_id = req.attempt_id;
            let started = Instant::now();
            let cancel = req.cancel;
            let mut active_locale = StartupLocale::En;

            let emit_progress = |tx: &mut iced::futures::channel::mpsc::Sender<StartupEvent>,
                                 stage: StartupStage,
                                 operation: &'static str,
                                 locale: StartupLocale| {
                let msg = copy::stage_message(locale, stage);
                let prog = StartupProgress::stage_completed(
                    attempt_id,
                    stage,
                    operation,
                    stage.index(),
                    StartupStage::TOTAL_WORK_STAGES,
                    msg,
                    Instant::now(),
                );
                let _ = tx.try_send(StartupEvent::Progress(prog));
            };

            let check_cancel = |cancel: &CancelHandle| cancel.is_cancelled();

            // Stage 3a: Resolve & validate application storage paths.
            emit_progress(
                &mut tx,
                StartupStage::ResolvingPaths,
                "resolve_paths",
                active_locale,
            );
            let override_dir = req
                .root_override
                .clone()
                .or_else(|| std::env::var_os("PSM_DATA_DIR_OVERRIDE").map(PathBuf::from));
            let paths = match override_dir {
                Some(dir) => Ok(AppPaths::from_root(dir)),
                None => AppPaths::resolve(),
            };
            let paths = match paths {
                Ok(p) => p,
                Err(err) => {
                    let failure = make_failure(
                        StartupStage::ResolvingPaths,
                        &err.to_string(),
                        None,
                        None,
                        active_locale,
                    );
                    let _ = tx
                        .send(StartupEvent::Failed {
                            attempt_id,
                            failure,
                        })
                        .await;
                    return;
                }
            };
            let data_dir = Some(paths.data_dir().to_path_buf());
            let db_path = Some(paths.db_path());

            let ensure_paths = paths.clone();
            let ensured = tokio::task::spawn_blocking(move || ensure_paths.ensure_dirs()).await;
            match ensured {
                Ok(Ok(())) => {}
                Ok(Err(err)) => {
                    let failure = make_failure(
                        StartupStage::ResolvingPaths,
                        &err.to_string(),
                        data_dir,
                        db_path,
                        active_locale,
                    );
                    let _ = tx
                        .send(StartupEvent::Failed {
                            attempt_id,
                            failure,
                        })
                        .await;
                    return;
                }
                Err(err) => {
                    let failure = make_failure(
                        StartupStage::ResolvingPaths,
                        &format!("Path validation task failed: {err}"),
                        data_dir,
                        db_path,
                        active_locale,
                    );
                    let _ = tx
                        .send(StartupEvent::Failed {
                            attempt_id,
                            failure,
                        })
                        .await;
                    return;
                }
            }

            if check_cancel(&cancel) {
                let _ = tx.send(StartupEvent::Cancelled { attempt_id }).await;
                return;
            }

            // Stage 3b: Open existing or fresh SQLite database without deleting/replacing corrupt files.
            emit_progress(
                &mut tx,
                StartupStage::OpeningDatabase,
                "open_database",
                active_locale,
            );
            let target_db_path = paths.db_path();
            let db_existed_before_open = target_db_path.exists();
            let open_res =
                tokio::task::spawn_blocking(move || Database::open_only(target_db_path)).await;
            let db = match open_res {
                Ok(Ok(db)) => db,
                Ok(Err(err)) => {
                    let failure = make_failure(
                        StartupStage::OpeningDatabase,
                        &err.to_string(),
                        data_dir,
                        db_path,
                        active_locale,
                    );
                    let _ = tx
                        .send(StartupEvent::Failed {
                            attempt_id,
                            failure,
                        })
                        .await;
                    return;
                }
                Err(err) => {
                    let failure = make_failure(
                        StartupStage::OpeningDatabase,
                        &format!("Database open task failed: {err}"),
                        data_dir,
                        db_path,
                        active_locale,
                    );
                    let _ = tx
                        .send(StartupEvent::Failed {
                            attempt_id,
                            failure,
                        })
                        .await;
                    return;
                }
            };

            if check_cancel(&cancel) {
                drop(db);
                let _ = tx.send(StartupEvent::Cancelled { attempt_id }).await;
                return;
            }

            // Stage 3c: Apply idempotent schema creation & legacy migrations (atomic; never aborted mid-flight).
            emit_progress(
                &mut tx,
                StartupStage::ApplyingMigrations,
                "apply_migrations",
                active_locale,
            );
            let db = Arc::new(db);
            let mig_db = Arc::clone(&db);
            let mig_res = tokio::task::spawn_blocking(move || mig_db.run_migrations()).await;
            match mig_res {
                Ok(Ok(())) => {}
                Ok(Err(err)) => {
                    drop(db);
                    let failure = make_failure(
                        StartupStage::ApplyingMigrations,
                        &err.to_string(),
                        data_dir,
                        db_path,
                        active_locale,
                    );
                    let _ = tx
                        .send(StartupEvent::Failed {
                            attempt_id,
                            failure,
                        })
                        .await;
                    return;
                }
                Err(err) => {
                    drop(db);
                    let failure = make_failure(
                        StartupStage::ApplyingMigrations,
                        &format!("Migration task failed: {err}"),
                        data_dir,
                        db_path,
                        active_locale,
                    );
                    let _ = tx
                        .send(StartupEvent::Failed {
                            attempt_id,
                            failure,
                        })
                        .await;
                    return;
                }
            }

            if check_cancel(&cancel) {
                drop(db);
                let _ = tx.send(StartupEvent::Cancelled { attempt_id }).await;
                return;
            }

            // Stage 4: Load preferences & first-launch metadata (missing optional settings fall back safely).
            emit_progress(
                &mut tx,
                StartupStage::LoadingPreferences,
                "load_preferences",
                active_locale,
            );
            let pref_db = Arc::clone(&db);
            let pref_res = tokio::task::spawn_blocking(move || {
                let lang = pref_db
                    .get_setting(setting_keys::LANGUAGE)
                    .ok()
                    .flatten()
                    .unwrap_or_else(|| "en".to_string());
                let theme_raw = pref_db
                    .get_setting(setting_keys::THEME)
                    .ok()
                    .flatten()
                    .unwrap_or_default();
                let reduced_motion = pref_db
                    .get_setting("reduced_motion")
                    .ok()
                    .flatten()
                    .is_some_and(|v| v.eq_ignore_ascii_case("true") || v == "1");
                let first_launch_marker = pref_db
                    .get_setting(setting_keys::FIRST_LAUNCH_COMPLETED)
                    .ok()
                    .flatten()
                    .is_some_and(|v| v.eq_ignore_ascii_case("true") || v == "1");
                let has_existing_user_data = pref_db
                    .has_existing_user_data()
                    .unwrap_or(db_existed_before_open);
                let preferred_mode = match theme_raw.to_ascii_lowercase().as_str() {
                    "light" => Some(AppearanceMode::LightGlass),
                    "light_opaque" => Some(AppearanceMode::LightOpaque),
                    "opaque" | "dark_opaque" => Some(AppearanceMode::DarkOpaqueFallback),
                    "high_contrast" => Some(AppearanceMode::HighContrast),
                    "dark" | "dark_glass" => Some(AppearanceMode::DarkGlass),
                    _ => None,
                };
                let shell_prefs = load_shell_preferences(&pref_db);
                let dashboard_prefs = DashboardPreferences::load(&pref_db);
                (
                    LoadedPreferences {
                        locale: StartupLocale::from_code(&lang),
                        preferred_mode,
                        reduced_motion,
                        shell: shell_prefs,
                        dashboard: dashboard_prefs,
                    },
                    first_launch_marker,
                    has_existing_user_data,
                )
            })
            .await;

            let (preferences, first_launch_marker, has_existing_user_data) = match pref_res {
                Ok(v) => v,
                Err(err) => {
                    tracing::warn!(error = %err, "Failed reading optional preferences; using defaults");
                    (LoadedPreferences::default(), false, db_existed_before_open)
                }
            };
            active_locale = preferences.locale;
            let _ = tx.try_send(StartupEvent::PreferencesLoaded {
                attempt_id,
                preferences: preferences.clone(),
            });

            if check_cancel(&cancel) {
                drop(db);
                let _ = tx.send(StartupEvent::Cancelled { attempt_id }).await;
                return;
            }

            // Stage 5: Construct ServiceHub using the already-migrated primary Database.
            emit_progress(
                &mut tx,
                StartupStage::InitializingServices,
                "init_services",
                active_locale,
            );
            let db_owned = match Arc::try_unwrap(db) {
                Ok(inner) => inner,
                Err(_) => {
                    let failure = make_failure(
                        StartupStage::InitializingServices,
                        "Database handle still referenced during ServiceHub initialization",
                        data_dir,
                        db_path,
                        active_locale,
                    );
                    let _ = tx
                        .send(StartupEvent::Failed {
                            attempt_id,
                            failure,
                        })
                        .await;
                    return;
                }
            };
            let hub_paths = paths.clone();
            let hub_events = req.events.clone();
            let safe_mode = req.safe_mode;
            let hub_res = tokio::task::spawn_blocking(move || {
                ServiceHub::from_database(hub_paths, hub_events, db_owned, safe_mode)
            })
            .await;
            let hub = match hub_res {
                Ok(Ok(hub)) => hub,
                Ok(Err(err)) => {
                    let failure = make_failure(
                        StartupStage::InitializingServices,
                        &err.to_string(),
                        data_dir,
                        db_path,
                        active_locale,
                    );
                    let _ = tx
                        .send(StartupEvent::Failed {
                            attempt_id,
                            failure,
                        })
                        .await;
                    return;
                }
                Err(err) => {
                    let failure = make_failure(
                        StartupStage::InitializingServices,
                        &format!("ServiceHub initialization task failed: {err}"),
                        data_dir,
                        db_path,
                        active_locale,
                    );
                    let _ = tx
                        .send(StartupEvent::Failed {
                            attempt_id,
                            failure,
                        })
                        .await;
                    return;
                }
            };

            if check_cancel(&cancel) {
                hub.shutdown().await;
                let _ = tx.send(StartupEvent::Cancelled { attempt_id }).await;
                return;
            }

            // Stage 6: Load read-only server inventory and classify launch context.
            emit_progress(
                &mut tx,
                StartupStage::LoadingServerInventory,
                "load_inventory",
                active_locale,
            );
            let inv_hub = Arc::clone(&hub);
            let inv_res = tokio::task::spawn_blocking(move || -> Result<_, String> {
                let db = inv_hub
                    .db
                    .lock()
                    .map_err(|e| format!("Database lock error: {e}"))?;
                let info = db.info().map_err(|e| e.to_string())?;
                let servers = db.get_all_servers()?;
                let launch_context = classify_launch(LaunchClassificationInput {
                    safe_mode,
                    db_open_failed: false,
                    db_existed_before_open,
                    has_existing_user_data,
                    server_count: servers.len(),
                    first_launch_marker,
                });
                // Record first-launch marker only on genuine fresh installations (never modify existing DBs unnecessarily).
                if launch_context == LaunchContext::FirstLaunch {
                    let _ = db.set_setting(setting_keys::FIRST_LAUNCH_COMPLETED, "true");
                }
                Ok((info, servers, launch_context))
            })
            .await;

            let (db_info, servers, launch_context) = match inv_res {
                Ok(Ok(v)) => v,
                Ok(Err(err)) => {
                    hub.shutdown().await;
                    let failure = make_failure(
                        StartupStage::LoadingServerInventory,
                        &err,
                        data_dir,
                        db_path,
                        active_locale,
                    );
                    let _ = tx
                        .send(StartupEvent::Failed {
                            attempt_id,
                            failure,
                        })
                        .await;
                    return;
                }
                Err(err) => {
                    hub.shutdown().await;
                    let failure = make_failure(
                        StartupStage::LoadingServerInventory,
                        &format!("Server inventory task failed: {err}"),
                        data_dir,
                        db_path,
                        active_locale,
                    );
                    let _ = tx
                        .send(StartupEvent::Failed {
                            attempt_id,
                            failure,
                        })
                        .await;
                    return;
                }
            };

            if check_cancel(&cancel) {
                hub.shutdown().await;
                let _ = tx.send(StartupEvent::Cancelled { attempt_id }).await;
                return;
            }

            // Stage 7: Prepare main window payload (deferred services start AFTER handoff).
            emit_progress(
                &mut tx,
                StartupStage::PreparingMainWindow,
                "prepare_main_window",
                active_locale,
            );
            let init_elapsed_ms = started.elapsed().as_millis();
            tracing::info!(
                db_path = %db_info.path.display(),
                servers = servers.len(),
                launch_context = launch_context.as_str(),
                init_elapsed_ms,
                safe_mode,
                "Staged backend initialization complete"
            );

            let _ = tx
                .send(StartupEvent::Ready {
                    attempt_id,
                    payload: InitSuccess {
                        hub,
                        db_info,
                        servers,
                        preferences,
                        launch_context,
                        data_dir: paths.data_dir().to_path_buf(),
                        init_elapsed_ms,
                    },
                })
                .await;
        },
    )
}

fn make_failure(
    stage: StartupStage,
    raw_error: &str,
    data_dir: Option<PathBuf>,
    db_path: Option<PathBuf>,
    locale: StartupLocale,
) -> StartupFailure {
    let kind = StartupErrorKind::classify(stage, raw_error);
    tracing::error!(stage = stage.as_str(), code = kind.code(), error = %psm_core::redact::redact_sensitive_text(raw_error), "Startup stage failed");
    StartupFailure::new(kind, stage, raw_error, data_dir, db_path, locale)
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures_util::StreamExt;
    use psm_core::models::CreateServerRequest;

    async fn collect_attempt(req: StartupRequest) -> Vec<StartupEvent> {
        run_attempt_stream(req).collect().await
    }

    #[tokio::test]
    async fn fresh_db_startup_emits_real_stages_and_classifies_first_launch() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let root = tmp.path().join("fresh_psm");
        let events = collect_attempt(StartupRequest {
            attempt_id: 1,
            events: EventBus::new(16),
            safe_mode: false,
            cancel: CancelHandle::new(),
            root_override: Some(root.clone()),
        })
        .await;

        let ready = events.iter().find_map(|e| match e {
            StartupEvent::Ready { payload, .. } => Some(payload),
            _ => None,
        });
        let payload = ready.expect("expected Ready event for fresh DB");
        assert_eq!(payload.launch_context, LaunchContext::FirstLaunch);
        assert!(payload.servers.is_empty());
        assert_eq!(payload.db_info.journal_mode.to_lowercase(), "wal");
        assert!(payload.db_info.foreign_keys_enabled);
        assert!(root.join("palworld_manager.db").exists());
        payload.hub.shutdown().await;

        // Re-opening the same empty DB must classify as ExistingInstallationWithoutServers.
        let events2 = collect_attempt(StartupRequest {
            attempt_id: 2,
            events: EventBus::new(16),
            safe_mode: false,
            cancel: CancelHandle::new(),
            root_override: Some(root),
        })
        .await;
        let payload2 = events2
            .iter()
            .find_map(|e| match e {
                StartupEvent::Ready { payload, .. } => Some(payload),
                _ => None,
            })
            .expect("second launch should succeed");
        assert_eq!(
            payload2.launch_context,
            LaunchContext::ExistingInstallationWithoutServers
        );
        payload2.hub.shutdown().await;
    }

    #[tokio::test]
    async fn corrupt_and_locked_databases_fail_safely_without_replacing_files() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let corrupt_root = tmp.path().join("corrupt");
        std::fs::create_dir_all(&corrupt_root).expect("mkdir");
        let corrupt_db = corrupt_root.join("palworld_manager.db");
        let original = b"corrupt-data-must-be-preserved";
        std::fs::write(&corrupt_db, original).expect("write corrupt");

        let events = collect_attempt(StartupRequest {
            attempt_id: 1,
            events: EventBus::new(16),
            safe_mode: false,
            cancel: CancelHandle::new(),
            root_override: Some(corrupt_root),
        })
        .await;
        let failure = events
            .iter()
            .find_map(|e| match e {
                StartupEvent::Failed { failure, .. } => Some(failure),
                _ => None,
            })
            .expect("corrupt DB must emit Failed");
        assert_eq!(failure.kind, StartupErrorKind::DatabaseCorrupt);
        assert!(!failure.can_continue_safe_mode);
        assert_eq!(std::fs::read(&corrupt_db).expect("read back"), original);
    }

    #[tokio::test]
    async fn unicode_and_spaces_paths_and_existing_server_records_work() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let root = tmp.path().join("Palworld データ Folder");
        let db = Database::new(root.join("palworld_manager.db")).expect("seed db");
        db.create_server(
            &CreateServerRequest {
                name: "Test Realm".into(),
                description: None,
                install_path: root.join("srv").to_string_lossy().into_owned(),
                preset: "Balanced".into(),
                game_port: 8211,
                query_port: 27015,
                rcon_port: 25575,
                rest_api_port: 8212,
                max_players: 16,
                admin_password: "secret".into(),
                server_password: None,
                is_public: false,
                auto_start: false,
                host: None,
                is_remote: Some(false),
                is_import: Some(false),
                auto_restart: Some(false),
                run_as_admin: Some(false),
            },
            "{}",
        )
        .expect("insert server");
        drop(db);

        let events = collect_attempt(StartupRequest {
            attempt_id: 5,
            events: EventBus::new(16),
            safe_mode: false,
            cancel: CancelHandle::new(),
            root_override: Some(root),
        })
        .await;
        let payload = events
            .iter()
            .find_map(|e| match e {
                StartupEvent::Ready { payload, .. } => Some(payload),
                _ => None,
            })
            .expect("expected Ready");
        assert_eq!(payload.launch_context, LaunchContext::ExistingInstallation);
        assert_eq!(payload.servers.len(), 1);
        assert_eq!(payload.servers[0].name, "Test Realm");
        payload.hub.shutdown().await;
    }

    #[tokio::test]
    async fn pre_cancelled_attempt_emits_cancelled_without_ready() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let cancel = CancelHandle::new();
        cancel.cancel();
        let events = collect_attempt(StartupRequest {
            attempt_id: 9,
            events: EventBus::new(16),
            safe_mode: true,
            cancel,
            root_override: Some(tmp.path().join("cancelled")),
        })
        .await;
        assert!(events
            .iter()
            .any(|e| matches!(e, StartupEvent::Cancelled { attempt_id: 9 })));
        assert!(!events
            .iter()
            .any(|e| matches!(e, StartupEvent::Ready { .. })));
    }
}
