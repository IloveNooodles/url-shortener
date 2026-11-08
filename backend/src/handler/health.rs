use tracing::info;

pub async fn check() -> &'static str {
    info!("application healthy");
    "Healthy"
}
