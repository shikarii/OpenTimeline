//! Redis connection pool setup.

use redis::aio::ConnectionManager;
use redis::Client;

/// Storage error for Redis operations.
#[derive(Debug, thiserror::Error)]
pub enum RedisError {
    /// Redis client error.
    #[error("redis: {0}")]
    Connection(#[from] redis::RedisError),
}

/// Create a Redis connection manager (multiplexed, reconnecting).
pub async fn create_redis_pool(redis_url: &str) -> Result<ConnectionManager, RedisError> {
    let client = Client::open(redis_url)?;
    let manager = ConnectionManager::new(client).await?;
    Ok(manager)
}
