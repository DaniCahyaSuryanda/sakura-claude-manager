use axum::{
    routing::{delete, get, post},
    Router,
};
use scm_rust::embedded_ui;
use scm_rust::models::StateResponse;
use scm_rust::pty_manager::PtyManager;
use scm_rust::routes;
use tower_http::cors::CorsLayer;

fn build_app() -> Router {
    let pty_manager = PtyManager::new();
    Router::new()
        .route("/api/projects", get(routes::get_projects))
        .route("/api/state", get(routes::get_state))
        .route("/api/fs-dirs", get(routes::get_fs_dirs))
        .route("/api/browse-folder", post(routes::browse_folder))
        .route("/api/rename", post(routes::rename_session))
        .route(
            "/api/bundles",
            get(routes::get_bundles).post(routes::create_or_update_bundle),
        )
        .route("/api/bundles/:id", delete(routes::delete_bundle))
        .route("/api/notify", post(routes::notify_endpoint))
        .route("/api/status/:id", post(routes::update_status_endpoint))
        .route("/api/launch", post(routes::launch_session))
        .route("/api/term/:id", delete(routes::delete_terminal))
        .with_state(pty_manager)
        .fallback(embedded_ui::static_handler)
        .layer(CorsLayer::permissive())
}

#[tokio::test]
async fn test_full_api_suite() {
    let app = build_app();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("failed to bind ephemeral port");
    let addr = listener.local_addr().expect("failed to get local addr");

    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });

    let client = reqwest::Client::new();
    let base_url = format!("http://{}", addr);

    // 1. Test Static UI Fallback
    let res = client.get(&base_url).send().await.expect("failed GET /");
    assert_eq!(res.status(), 200);
    let html = res.text().await.unwrap();
    assert!(html.contains("Sakura Claude Manager"));
    assert!(html.contains("id=\"panes\""));

    // 2. Test /api/projects
    let res = client
        .get(format!("{}/api/projects", base_url))
        .send()
        .await
        .expect("failed GET /api/projects");
    assert_eq!(res.status(), 200);
    let projects: Vec<serde_json::Value> = res.json().await.unwrap();
    assert!(!projects.is_empty(), "Projects list should not be empty");

    // 3. Test /api/state
    let res = client
        .get(format!("{}/api/state", base_url))
        .send()
        .await
        .expect("failed GET /api/state");
    assert_eq!(res.status(), 200);
    let state: StateResponse = res.json().await.unwrap();
    assert!(!state.default_dir.is_empty());
    assert!(state.aliases.is_object());
    println!("Existing bundles loaded: {}", state.bundles.len());

    // 4. Test /api/fs-dirs
    let res = client
        .get(format!("{}/api/fs-dirs", base_url))
        .send()
        .await
        .expect("failed GET /api/fs-dirs");
    assert_eq!(res.status(), 200);
    let fs_dirs: serde_json::Value = res.json().await.unwrap();
    assert!(fs_dirs["drives"].is_array());
    assert!(fs_dirs["subdirs"].is_array());

    // 5. Test /api/bundles create & delete
    let create_payload = serde_json::json!({
        "name": "Integration Test Bundle",
        "items": [
            { "name": "SCM Rust", "cwd": "F:\\Work Tools\\ClaudeCode\\scm-rust", "session_id": null }
        ]
    });
    let res = client
        .post(format!("{}/api/bundles", base_url))
        .json(&create_payload)
        .send()
        .await
        .expect("failed POST /api/bundles");
    assert_eq!(res.status(), 200);
    let created: serde_json::Value = res.json().await.unwrap();
    assert_eq!(created["ok"], true);
    let bundle_id = created["bundle"]["id"].as_str().unwrap().to_string();

    // Clean up created bundle
    let del_res = client
        .delete(format!("{}/api/bundles/{}", base_url, bundle_id))
        .send()
        .await
        .expect("failed DELETE /api/bundles/:id");
    assert_eq!(del_res.status(), 200);

    // 6. Test /api/rename
    let rename_payload = serde_json::json!({
        "id": "test-rust-session",
        "alias": "My Test Alias"
    });
    let res = client
        .post(format!("{}/api/rename", base_url))
        .json(&rename_payload)
        .send()
        .await
        .expect("failed POST /api/rename");
    assert_eq!(res.status(), 200);
    let rename_res: serde_json::Value = res.json().await.unwrap();
    assert_eq!(rename_res["ok"], true);
    assert_eq!(rename_res["aliases"]["test-rust-session"], "My Test Alias");

    // Clean up alias
    let clean_payload = serde_json::json!({
        "id": "test-rust-session",
        "alias": ""
    });
    let _ = client
        .post(format!("{}/api/rename", base_url))
        .json(&clean_payload)
        .send()
        .await;

    // 7. Test /api/notify
    let notify_payload = serde_json::json!({
        "title": "Rust Integration Test",
        "body": "Checking notification endpoint"
    });
    let res = client
        .post(format!("{}/api/notify", base_url))
        .json(&notify_payload)
        .send()
        .await
        .expect("failed POST /api/notify");
    assert_eq!(res.status(), 200);
    let notify_res: serde_json::Value = res.json().await.unwrap();
    assert_eq!(notify_res["ok"], true);

    println!("All SCM Rust integration tests PASSED successfully!");
}
