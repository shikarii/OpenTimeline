//! PostgreSQL-backed idempotency key store.

use sqlx::PgPool;
use uuid::Uuid;

/// Idempotency store error.
#[derive(Debug, thiserror::Error)]
pub enum IdempotencyError {
    /// Database error.
    #[error("database: {0}")]
    Database(#[from] sqlx::Error),
}

/// Persists idempotency keys in PostgreSQL for exactly-once semantics.
#[derive(Clone)]
pub struct IdempotencyStore {
    pool: PgPool,
}

impl IdempotencyStore {
    /// Create a new idempotency store.
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Check if an idempotency key has already been processed.
    pub async fn exists(&self, key: &str) -> Result<bool, IdempotencyError> {
        let row = sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT 1 FROM idempotency_keys WHERE key = $1)",
        )
        .bind(key)
        .fetch_one(&self.pool)
        .await?;
        Ok(row)
    }

    /// Mark an idempotency key as processed. Returns `false` if already exists.
    pub async fn mark_processed(
        &self,
        key: &str,
        event_id: Uuid,
    ) -> Result<bool, IdempotencyError> {
        let result = sqlx::query(
            "INSERT INTO idempotency_keys (key, event_id) VALUES ($1, $2) ON CONFLICT (key) DO NOTHING",
        )
        .bind(key)
        .bind(event_id)
        .execute(&self.pool)
        .await?;
        Ok(result.rows_affected() > 0)
    }
}
