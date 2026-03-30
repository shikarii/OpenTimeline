//! Structured JSON logging setup.

use tracing_subscriber::{fmt, EnvFilter};

/// Initialize the global tracing subscriber with JSON output.
///
/// Respects `RUST_LOG` for filter configuration.
pub fn init_logging() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    fmt()
        .json()
        .with_env_filter(filter)
        .with_target(true)
        .with_thread_ids(true)
        .init();
}
