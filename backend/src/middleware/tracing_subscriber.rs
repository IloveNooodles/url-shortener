use tracing_subscriber::EnvFilter;

pub fn init() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .with_target(false) // Hides the internal module path (keeps logs clean)
        .with_thread_ids(false) // Can turn on if debugging multi-threaded issues
        .init();
}
