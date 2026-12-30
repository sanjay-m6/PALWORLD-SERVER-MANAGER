//! Asynchronous backend initialization executed off the UI thread.

use std::sync::Arc;
use std::time::Instant;

use psm_core::events::EventBus;
use psm_core::models::Server;
use psm_database::DatabaseInfo;
use psm_platform::AppPaths;
use psm_services::ServiceHub;

/// Snapshot returned after backend initialization succeeds.
#[derive(Clone)]
pub struct InitSuccess {
    pub hub: Arc<ServiceHub>,
    pub db_info: DatabaseInfo,
    pub servers: Vec<Server>,
    pub init_elapsed_ms: u128,
}

impl std::fmt::Debug for InitSuccess {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InitSuccess")
            .field("db_path", &self.db_info.path)
            .field("server_count", &self.servers.len())
            .field("init_elapsed_ms", &self.init_elapsed_ms)
            .finish()
    }
}

/// Resolves Tauri-compatible paths, opens SQLite safely (without replacing corrupt files),
/// initializes all native services, starts background workers (unless safe mode), and
/// loads the real server inventory from the database.
pub async fn initialize_backend(events: EventBus, safe_mode: bool) -> Result<InitSuccess, String> {
    let started = Instant::now();

    let paths = match std::env::var_os("PSM_DATA_DIR_OVERRIDE") {
        Some(override_dir) => AppPaths::from_root(override_dir),
        None => AppPaths::resolve().map_err(|e| e.to_string())?,
    };

    let init_paths = paths.clone();
    let init_events = events.clone();

    let (hub, db_info, servers) = tokio::task::spawn_blocking(move || -> Result<_, String> {
        let hub = ServiceHub::initialize(init_paths, init_events, safe_mode)
            .map_err(|e| e.to_string())?;
        let (db_info, servers) = {
            let db = hub
                .db
                .lock()
                .map_err(|e| format!("Database lock error: {e}"))?;
            let info = db.info().map_err(|e| e.to_string())?;
            let servers = db.get_all_servers()?;
            (info, servers)
        };
        Ok((hub, db_info, servers))
    })
    .await
    .map_err(|e| format!("Initialization task failed: {e}"))??;

    hub.start_background_services().await;

    let init_elapsed_ms = started.elapsed().as_millis();
    tracing::info!(
        db_path = %db_info.path.display(),
        servers = servers.len(),
        init_elapsed_ms,
        safe_mode,
        "Backend initialization complete"
    );

    Ok(InitSuccess {
        hub,
        db_info,
        servers,
        init_elapsed_ms,
    })
}
