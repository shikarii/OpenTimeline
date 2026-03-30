//! Redis ZSET-backed timeline operations.

use redis::aio::ConnectionManager;
use redis::AsyncCommands;
use uuid::Uuid;

/// Maximum entries kept per user timeline.
const MAX_TIMELINE_SIZE: isize = 800;

/// Timeline cache error.
#[derive(Debug, thiserror::Error)]
pub enum TimelineError {
    /// Redis operation failed.
    #[error("redis: {0}")]
    Redis(#[from] redis::RedisError),
}

/// Manages per-user feed timelines in Redis sorted sets.
///
/// Key format: `feed:user:{user_id}`
/// Member: post_id (string), Score: timestamp (f64 millis).
#[derive(Clone)]
pub struct TimelineCache {
    redis: ConnectionManager,
}

impl TimelineCache {
    /// Create a new timeline cache.
    pub fn new(redis: ConnectionManager) -> Self {
        Self { redis }
    }

    /// Add a post to a user's timeline and trim to max size.
    pub async fn add_post(
        &self,
        user_id: Uuid,
        post_id: Uuid,
        score: f64,
    ) -> Result<(), TimelineError> {
        let key = Self::key(user_id);
        let mut conn = self.redis.clone();
        let _: () = conn.zadd(&key, post_id.to_string(), score).await?;
        let _: () = conn
            .zremrangebyrank(&key, 0, -(MAX_TIMELINE_SIZE + 1))
            .await?;
        Ok(())
    }

    /// Remove a post from a user's timeline.
    pub async fn remove_post(&self, user_id: Uuid, post_id: Uuid) -> Result<(), TimelineError> {
        let key = Self::key(user_id);
        let mut conn = self.redis.clone();
        let _: () = conn.zrem(&key, post_id.to_string()).await?;
        Ok(())
    }

    /// Fetch a page of timeline entries (descending score).
    ///
    /// Returns `(post_id, score)` pairs.
    pub async fn get_page(
        &self,
        user_id: Uuid,
        cursor_score: f64,
        limit: usize,
    ) -> Result<Vec<(String, f64)>, TimelineError> {
        let key = Self::key(user_id);
        let mut conn = self.redis.clone();
        let results: Vec<(String, f64)> = conn
            .zrevrangebyscore_limit_withscores(&key, cursor_score, "-inf", 0, limit as isize)
            .await?;
        Ok(results)
    }

    fn key(user_id: Uuid) -> String {
        format!("feed:user:{user_id}")
    }
}
