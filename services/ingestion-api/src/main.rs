//! Ingestion API — accepts new posts and follow events, publishes to Redpanda.

use axum::{routing::post, Router};

mod handlers;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    telemetry::init_logging();
    tracing::info!("starting ingestion-api");

    let config = foe_config::ServiceConfig::load(
        &std::env::var("FOE_CONFIG").unwrap_or_else(|_| "config.yaml".into()),
    )?;

    let pg_pool = storage::create_pg_pool(&config.database_url).await?;
    let _redis = storage::create_redis_pool(&config.redis_url).await?;
    let producer = events::EventProducer::new(&config.kafka_brokers, "foe.events")?;
    let idemp = idempotency::IdempotencyStore::new(pg_pool.clone());

    let state = handlers::AppState {
        pg_pool,
        producer,
        idempotency: idemp,
    };

    let app = Router::new()
        .route("/v1/posts", post(handlers::create_post))
        .route("/v1/follows", post(handlers::create_follow))
        .route("/healthz", axum::routing::get(handlers::healthz))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(&config.listen_addr).await?;
    tracing::info!(addr = %config.listen_addr, "listening");
    axum::serve(listener, app).await?;
    Ok(())
}
