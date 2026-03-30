//! Reconstruction Worker — rebuilds user timelines from the social graph and posts.

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    telemetry::init_logging();
    tracing::info!("starting reconstruction-worker");

    let config = foe_config::ServiceConfig::load(
        &std::env::var("FOE_CONFIG").unwrap_or_else(|_| "config.yaml".into()),
    )?;

    let pg_pool = storage::create_pg_pool(&config.database_url).await?;
    let redis = storage::create_redis_pool(&config.redis_url).await?;
    let timeline_cache = timeline::TimelineCache::new(redis);
    let follow_store = graph::FollowStore::new(pg_pool.clone());

    tracing::info!("reconstruction-worker ready, waiting for rebuild requests");

    // V1: simple loop that can be triggered via a signal or message.
    // For now, just keep the process alive. Actual reconstruction
    // will be driven by events or admin API in a future iteration.
    tokio::signal::ctrl_c().await?;
    tracing::info!("shutting down reconstruction-worker");

    // Suppress unused warnings — these will be used when reconstruction logic is added
    let _ = (timeline_cache, follow_store, pg_pool);

    Ok(())
}
