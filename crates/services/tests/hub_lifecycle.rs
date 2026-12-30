//! Integration tests for `ServiceHub` initialization, real DB retrieval, safe mode,
//! EventBus delivery, and graceful shutdown (using synthetic temp fixtures only).

use psm_core::events::EventBus;
use psm_core::models::CreateServerRequest;
use psm_core::AppEvent;
use psm_platform::AppPaths;
use psm_services::ServiceHub;

#[tokio::test]
async fn hub_initializes_reads_real_servers_and_shuts_down_gracefully() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let paths = AppPaths::from_root(tmp.path().join("com.palworld.servermanager"));
    let events = EventBus::new(32);
    let mut rx = events.subscribe();

    let hub = ServiceHub::initialize(paths.clone(), events, true).expect("hub init");
    assert!(hub.is_safe_mode());
    assert!(paths.db_path().exists());

    // Seed one real server row into the temporary database.
    let created_id = {
        let db = hub.db.lock().expect("db lock");
        db.create_server(
            &CreateServerRequest {
                name: "Fixture Alpha".to_string(),
                description: Some("Synthetic test fixture".to_string()),
                install_path: tmp.path().join("srv").to_string_lossy().to_string(),
                preset: "Balanced".to_string(),
                game_port: 8211,
                query_port: 27015,
                rcon_port: 25575,
                rest_api_port: 8212,
                max_players: 16,
                admin_password: "secret-test-password".to_string(),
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
        .expect("create server")
    };

    hub.start_background_services().await;

    let servers = hub
        .db
        .lock()
        .expect("db lock")
        .get_all_servers()
        .expect("get servers");
    assert_eq!(servers.len(), 1);
    assert_eq!(servers[0].id, created_id);
    assert_eq!(servers[0].name, "Fixture Alpha");

    hub.shutdown().await;
    assert!(
        *hub.shutdown_signal().borrow(),
        "shutdown signal should flip true"
    );

    let received = rx.recv().await.expect("shutdown event emitted");
    assert!(matches!(received, AppEvent::ShutdownRequested));
}

#[tokio::test]
async fn hub_fails_loudly_without_replacing_corrupt_database() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let root = tmp.path().join("com.palworld.servermanager");
    let paths = AppPaths::from_root(&root);
    paths.ensure_dirs().expect("ensure dirs");

    let original = b"corrupted-bytes-do-not-delete";
    std::fs::write(paths.db_path(), original).expect("write corrupt fixture");

    let res = ServiceHub::initialize(paths.clone(), EventBus::new(16), true);
    assert!(res.is_err(), "corrupt DB must surface initialization error");
    assert_eq!(std::fs::read(paths.db_path()).expect("read back"), original);
}

#[tokio::test]
async fn deferred_services_start_at_most_once_and_skip_after_shutdown() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let paths = AppPaths::from_root(tmp.path().join("com.palworld.servermanager"));
    let hub = ServiceHub::initialize(paths, EventBus::new(16), true).expect("hub init");
    assert!(!hub.background_started());

    hub.start_deferred_services().await;
    assert!(hub.background_started());
    // Repeating call must be a safe no-op.
    hub.start_deferred_services().await;
    assert!(hub.background_started());
    hub.shutdown().await;

    // A second hub already shut down must refuse to start deferred workers.
    let tmp2 = tempfile::tempdir().expect("tempdir 2");
    let paths2 = AppPaths::from_root(tmp2.path().join("com.palworld.servermanager"));
    let hub2 = ServiceHub::initialize(paths2, EventBus::new(16), true).expect("hub2 init");
    hub2.shutdown().await;
    hub2.start_deferred_services().await;
    assert!(!hub2.background_started());
}
