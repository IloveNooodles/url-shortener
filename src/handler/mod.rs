use tracing::{debug, error, info, instrument, warn};

pub async fn health_check() -> &'static str {
    info!("application healthy");
    "Healthy"
}

pub async fn get_url() -> &'static str {
    info!("get url is called");
    "get url"
}

pub async fn create_url() -> &'static str {
    info!("create url is called");
    "create url"
}
