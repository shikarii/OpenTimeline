//! Service configuration schema.

use figment::{
    providers::{Env, Format, Yaml},
    Figment,
};
use serde::Deserialize;

/// Root configuration for any FOE service.
#[derive(Debug, Deserialize)]
pub struct ServiceConfig {
    /// HTTP server listen address.
    pub listen_addr: String,
    /// PostgreSQL connection string.
    pub database_url: String,
    /// Redis connection string.
    pub redis_url: String,
    /// Kafka/Redpanda broker list.
    pub kafka_brokers: String,
}

impl ServiceConfig {
    /// Load config from YAML file path + environment overrides.
    ///
    /// Environment variables are prefixed with `FOE_` and use `__` as
    /// the nesting separator (e.g., `FOE_LISTEN_ADDR`).
    pub fn load(path: &str) -> Result<Self, Box<figment::Error>> {
        Figment::new()
            .merge(Yaml::file(path))
            .merge(Env::prefixed("FOE_").split("__"))
            .extract()
            .map_err(Box::new)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn loads_from_yaml() {
        let dir = std::env::temp_dir().join("foe-config-test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test.yaml");
        let mut f = std::fs::File::create(&path).unwrap();
        writeln!(
            f,
            "listen_addr: '0.0.0.0:8080'\ndatabase_url: 'postgres://localhost/foe'\nredis_url: 'redis://localhost'\nkafka_brokers: 'localhost:9092'"
        )
        .unwrap();

        let cfg = ServiceConfig::load(path.to_str().unwrap()).unwrap();
        assert_eq!(cfg.listen_addr, "0.0.0.0:8080");
        std::fs::remove_dir_all(&dir).ok();
    }
}
