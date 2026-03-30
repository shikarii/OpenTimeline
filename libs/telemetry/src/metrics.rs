//! Prometheus metrics registry and helpers.

use prometheus::{Encoder, Registry, TextEncoder};

/// Create a new Prometheus registry.
pub fn init_metrics() -> Registry {
    Registry::new()
}

/// Encode the given registry into Prometheus text format.
pub fn encode_metrics(registry: &Registry) -> String {
    let encoder = TextEncoder::new();
    let metric_families = registry.gather();
    let mut buffer = Vec::new();
    encoder.encode(&metric_families, &mut buffer).ok();
    String::from_utf8(buffer).unwrap_or_default()
}
