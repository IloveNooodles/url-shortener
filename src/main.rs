use tracing_subscriber::EnvFilter;

use axum::{
    Json, Router,
    http::StatusCode,
    routing::{get, post},
};
use tracing::{debug, error, info, instrument, warn};

mod config;
mod database;
mod handler;
mod middleware;
mod models;
mod repository;
mod schema;
mod usecase;

#[tokio::main]
async fn main() {
    let app_config = config::load_config();

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .with_target(false) // Hides the internal module path (keeps logs clean)
        .with_thread_ids(false) // Can turn on if debugging multi-threaded issues
        .init();

    let mut db = database::connect_database(&app_config);
    let mut r = repository::Repository::new(&mut db);

    let shorten_routes = Router::new()
        .route("/{url}", get(handler::get_url))
        .route("/data/shorten", post(handler::create_url));

    let api_routes = Router::new().nest("/v1", shorten_routes);

    let app = Router::new()
        .route("/health", get(handler::health_check))
        .nest("/api", api_routes);

    let listener =
        tokio::net::TcpListener::bind(format!("{}:{}", app_config.app_host, app_config.app_port))
            .await
            .unwrap();

    debug!(
        "Start applications at port {}",
        listener.local_addr().unwrap()
    );

    let _ = axum::serve(listener, app).await;
}
