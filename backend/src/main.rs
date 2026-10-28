use axum::{
    Router,
    routing::{get, post},
};
use http::Method;
use tower::ServiceBuilder;
use tower_http::{cors::Any, cors::CorsLayer, trace::TraceLayer};
use tracing::debug;
use tracing_subscriber::EnvFilter;

mod config;
mod database;
mod error;
mod handler;
mod middleware;
mod models;
mod repository;
mod schema;
mod state;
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

    let app_state = state::AppState {
        db_pool: database::connect_database(&app_config),
    };

    let shorten_routes = Router::new()
        .route("/shorten", get(handler::list_url))
        .route("/shorten", post(handler::create_url));

    let api_routes = Router::new().nest("/v1", shorten_routes);

    // middleware
    let cors = CorsLayer::new()
        // allow `GET` and `POST` when accessing the resource
        .allow_methods([Method::GET, Method::POST])
        // allow requests from any origin
        .allow_origin(Any)
        .allow_headers(Any);

    let trace = TraceLayer::new_for_http();

    // App
    let app = Router::new()
        .route("/health", get(handler::health_check))
        .nest("/api", api_routes)
        .route("/{short_code}", get(handler::get_url))
        .layer(ServiceBuilder::new().layer(trace).layer(cors))
        .with_state(app_state);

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
