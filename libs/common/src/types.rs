//! Shared domain types used across services.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A user-visible post in the system.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Post {
    /// Unique post identifier (UUID v7).
    pub id: Uuid,
    /// Author's user identifier.
    pub author_id: Uuid,
    /// Post content body.
    pub content: String,
    /// Millisecond-precision Unix timestamp.
    pub published_at_ms: i64,
}

/// A follow relationship between two users.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Follow {
    /// The user who initiated the follow.
    pub follower_id: Uuid,
    /// The user being followed.
    pub followee_id: Uuid,
}

/// Opaque cursor for feed pagination.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeedCursor {
    /// Score of the last item returned.
    pub last_score: f64,
    /// Post ID of the last item returned.
    pub last_post_id: Uuid,
}
