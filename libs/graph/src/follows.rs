//! Follow relationship persistence and queries.

use sqlx::PgPool;
use uuid::Uuid;

/// Manages follow relationships in PostgreSQL.
#[derive(Clone)]
pub struct FollowStore {
    pool: PgPool,
}

impl FollowStore {
    /// Create a new follow store.
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Get all user IDs that `follower_id` follows.
    pub async fn get_followees(&self, follower_id: Uuid) -> Result<Vec<Uuid>, sqlx::Error> {
        let rows =
            sqlx::query_scalar::<_, Uuid>("SELECT followee_id FROM follows WHERE follower_id = $1")
                .bind(follower_id)
                .fetch_all(&self.pool)
                .await?;
        Ok(rows)
    }

    /// Get all user IDs that follow `followee_id`.
    pub async fn get_followers(&self, followee_id: Uuid) -> Result<Vec<Uuid>, sqlx::Error> {
        let rows =
            sqlx::query_scalar::<_, Uuid>("SELECT follower_id FROM follows WHERE followee_id = $1")
                .bind(followee_id)
                .fetch_all(&self.pool)
                .await?;
        Ok(rows)
    }

    /// Insert a follow relationship. Idempotent (ON CONFLICT DO NOTHING).
    pub async fn follow(&self, follower_id: Uuid, followee_id: Uuid) -> Result<(), sqlx::Error> {
        sqlx::query(
            "INSERT INTO follows (follower_id, followee_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
        )
        .bind(follower_id)
        .bind(followee_id)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Remove a follow relationship.
    pub async fn unfollow(&self, follower_id: Uuid, followee_id: Uuid) -> Result<(), sqlx::Error> {
        sqlx::query("DELETE FROM follows WHERE follower_id = $1 AND followee_id = $2")
            .bind(follower_id)
            .bind(followee_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}
