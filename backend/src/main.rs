use axum::{
    Router,
    routing::{get, post},
};
use tower::ServiceBuilder;
use tracing::debug;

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
    let app_state = state::AppState {
        db_pool: database::connect_database(&app_config),
    };

    middleware::tracing_subscriber::init();

    let shorten_routes = Router::new()
        .route("/shorten", get(handler::shortener::list_url))
        .route("/shorten", post(handler::shortener::create_url));

    let api_routes = Router::new().nest("/v1", shorten_routes);

    // App
    let app = Router::new()
        .route("/health", get(handler::health::check))
        .nest("/api", api_routes)
        .route("/{short_code}", get(handler::shortener::get_url))
        .layer(
            ServiceBuilder::new()
                .layer(middleware::trace::layer())
                .layer(middleware::cors::layer()),
        )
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
