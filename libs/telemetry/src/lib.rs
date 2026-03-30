//! Telemetry initialization: structured logging, Prometheus metrics, tracing.

pub mod logging;
pub mod metrics;

pub use logging::init_logging;
pub use metrics::init_metrics;
