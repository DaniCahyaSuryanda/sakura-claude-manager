mod config;
mod embedded_ui;
mod models;
mod notify;
mod pty_manager;
mod routes;
mod session_manager;
mod tray;
mod ws;

use axum::{
    routing::{delete, get, post},
    Router,
};
use config::get_port;
use pty_manager::PtyManager;
use std::net::SocketAddr;
use tower_http::cors::CorsLayer;

#[tokio::main]
async fn main() {
    let port = get_port();
    let addr = SocketAddr::from(([127, 0, 0, 1], port));

    println!("=======================================================");
    println!("🌸 Sakura Claude Manager (Rust Edition)");
    println!("🚀 Server aktif di: http://127.0.0.1:{}", port);
    println!("=======================================================");

    let pty_manager = PtyManager::new();

    // Start background status notifications monitor
    notify::start_status_monitor();

    // Setup native Windows tray icon
    let (_tray, _running) = tray::setup_tray(port);

    // Build Axum router
    let app = Router::new()
        // API routes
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
        // WebSocket route
        .route("/ws", get(ws::ws_handler))
        .with_state(pty_manager)
        // Static UI fallback
        .fallback(embedded_ui::static_handler)
        .layer(CorsLayer::permissive());

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .unwrap_or_else(|e| panic!("Gagal bind ke port {}: {}", port, e));

    axum::serve(listener, app)
        .await
        .expect("Server runtime error");
}
