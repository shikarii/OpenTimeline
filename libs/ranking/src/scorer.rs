//! Scoring algorithm for feed entries.

use time::OffsetDateTime;

/// Computes ranking scores for feed entries.
///
/// V1 uses a simple recency-based score (Unix timestamp in millis).
/// Future versions will incorporate affinity and engagement signals.
pub struct RankingScorer;

impl RankingScorer {
    /// Score a post based on its publication timestamp.
    ///
    /// Returns the millisecond Unix timestamp as the score,
    /// so newer posts always rank higher.
    pub fn score_by_recency(published_at_ms: i64) -> f64 {
        published_at_ms as f64
    }

    /// Score a post using the current time (for newly created posts).
    pub fn score_now() -> f64 {
        let now = OffsetDateTime::now_utc();
        (now.unix_timestamp_nanos() / 1_000_000) as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recency_score_preserves_order() {
        let older = RankingScorer::score_by_recency(1_000_000);
        let newer = RankingScorer::score_by_recency(2_000_000);
        assert!(newer > older);
    }

    #[test]
    fn score_now_is_positive() {
        let score = RankingScorer::score_now();
        assert!(score > 0.0);
    }
}
