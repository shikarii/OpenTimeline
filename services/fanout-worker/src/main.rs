//! Fanout Worker — consumes events and fans out posts to follower timelines.

use prost::Message;
use ranking::RankingScorer;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    telemetry::init_logging();
    tracing::info!("starting fanout-worker");

    let config = foe_config::ServiceConfig::load(
        &std::env::var("FOE_CONFIG").unwrap_or_else(|_| "config.yaml".into()),
    )?;

    let pg_pool = storage::create_pg_pool(&config.database_url).await?;
    let redis = storage::create_redis_pool(&config.redis_url).await?;
    let timeline_cache = timeline::TimelineCache::new(redis);
    let follow_store = graph::FollowStore::new(pg_pool);

    let consumer =
        events::EventConsumer::new(&config.kafka_brokers, "fanout-worker", &["foe.events"])?;

    tracing::info!("consuming events");

    consumer
        .run(|payload| {
            let event = contracts::events::FeedEvent::decode(payload).map_err(|_| {
                events::consumer::ConsumerError::Kafka(
                    rdkafka::error::KafkaError::MessageConsumption(
                        rdkafka::types::RDKafkaErrorCode::Application,
                    ),
                )
            })?;

            let rt = tokio::runtime::Handle::current();
            rt.block_on(async {
                handle_event(&event, &follow_store, &timeline_cache).await;
            });

            Ok(())
        })
        .await?;

    Ok(())
}

async fn handle_event(
    event: &contracts::events::FeedEvent,
    follow_store: &graph::FollowStore,
    timeline_cache: &timeline::TimelineCache,
) {
    use contracts::events::feed_event::Payload;

    let Some(ref payload) = event.payload else {
        tracing::warn!(event_id = %event.event_id, "event has no payload");
        return;
    };

    match payload {
        Payload::PostCreated(post) => {
            let author_id: uuid::Uuid = match post.author_id.parse() {
                Ok(id) => id,
                Err(e) => {
                    tracing::error!(error = %e, "invalid author_id");
                    return;
                }
            };
            let post_id: uuid::Uuid = match post.post_id.parse() {
                Ok(id) => id,
                Err(e) => {
                    tracing::error!(error = %e, "invalid post_id");
                    return;
                }
            };

            let score = post
                .published_at
                .as_ref()
                .map(|ts| (ts.seconds * 1000 + ts.nanos as i64 / 1_000_000) as f64)
                .unwrap_or_else(RankingScorer::score_now);

            // Fan out to all followers
            match follow_store.get_followers(author_id).await {
                Ok(followers) => {
                    for follower_id in followers {
                        if let Err(e) = timeline_cache.add_post(follower_id, post_id, score).await {
                            tracing::error!(
                                error = %e,
                                follower = %follower_id,
                                "failed to add post to timeline"
                            );
                        }
                    }
                    tracing::info!(
                        post_id = %post_id,
                        author_id = %author_id,
                        "fanout complete"
                    );
                }
                Err(e) => {
                    tracing::error!(error = %e, "failed to get followers");
                }
            }
        }
        Payload::PostDeleted(post) => {
            let author_id: uuid::Uuid = match post.author_id.parse() {
                Ok(id) => id,
                Err(_) => return,
            };
            let post_id: uuid::Uuid = match post.post_id.parse() {
                Ok(id) => id,
                Err(_) => return,
            };

            if let Ok(followers) = follow_store.get_followers(author_id).await {
                for follower_id in followers {
                    if let Err(e) = timeline_cache.remove_post(follower_id, post_id).await {
                        tracing::error!(error = %e, "failed to remove post from timeline");
                    }
                }
            }
        }
        Payload::FollowChanged(_) => {
            // Future: trigger timeline reconstruction for the follower
            tracing::debug!(event_id = %event.event_id, "follow change received (no-op for now)");
        }
    }
}
