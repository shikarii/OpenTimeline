//! Feed API — serves user timelines with cursor-based pagination.

use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::get;
use axum::{Json, Router};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Shared application state.
#[derive(Clone)]
struct AppState {
    _pg_pool: sqlx::PgPool,
    timeline: timeline::TimelineCache,
}

/// Query parameters for the feed endpoint.
#[derive(Deserialize)]
struct FeedQuery {
    user_id: Uuid,
    #[serde(default = "default_limit")]
    limit: usize,
    cursor: Option<String>,
}

fn default_limit() -> usize {
    20
}

/// A single feed item returned to the client.
#[derive(Serialize)]
struct FeedItem {
    post_id: String,
    score: f64,
}

/// Feed response with cursor.
#[derive(Serialize)]
struct FeedResponse {
    items: Vec<FeedItem>,
    next_cursor: Option<String>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    telemetry::init_logging();
    tracing::info!("starting feed-api");

    let config = foe_config::ServiceConfig::load(
        &std::env::var("FOE_CONFIG").unwrap_or_else(|_| "config.yaml".into()),
    )?;

    let pg_pool = storage::create_pg_pool(&config.database_url).await?;
    let redis = storage::create_redis_pool(&config.redis_url).await?;
    let timeline = timeline::TimelineCache::new(redis);

    let state = AppState {
        _pg_pool: pg_pool,
        timeline,
    };

    let app = Router::new()
        .route("/v1/feed", get(get_feed))
        .route("/healthz", get(healthz))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(&config.listen_addr).await?;
    tracing::info!(addr = %config.listen_addr, "listening");
    axum::serve(listener, app).await?;
    Ok(())
}

/// Decode an opaque cursor into (last_score, last_post_id).
fn decode_cursor(cursor: &str) -> Option<(f64, String)> {
    let bytes = URL_SAFE_NO_PAD.decode(cursor).ok()?;
    let s = String::from_utf8(bytes).ok()?;
    let (score_str, post_id) = s.split_once(':')?;
    let score = score_str.parse::<f64>().ok()?;
    Some((score, post_id.to_string()))
}

/// Encode a cursor from the last item's score and post_id.
fn encode_cursor(score: f64, post_id: &str) -> String {
    let raw = format!("{score}:{post_id}");
    URL_SAFE_NO_PAD.encode(raw.as_bytes())
}

/// Get a user's feed with cursor-based pagination.
async fn get_feed(
    State(state): State<AppState>,
    Query(query): Query<FeedQuery>,
) -> impl IntoResponse {
    let cursor_score = query
        .cursor
        .as_deref()
        .and_then(decode_cursor)
        .map(|(s, _)| s)
        .unwrap_or(f64::MAX);

    let limit = query.limit.min(100);

    match state
        .timeline
        .get_page(query.user_id, cursor_score, limit + 1)
        .await
    {
        Ok(entries) => {
            let has_more = entries.len() > limit;
            let items: Vec<FeedItem> = entries
                .iter()
                .take(limit)
                .map(|(post_id, score)| FeedItem {
                    post_id: post_id.clone(),
                    score: *score,
                })
                .collect();

            let next_cursor = if has_more {
                items
                    .last()
                    .map(|item| encode_cursor(item.score, &item.post_id))
            } else {
                None
            };

            (StatusCode::OK, Json(FeedResponse { items, next_cursor }))
        }
        Err(e) => {
            tracing::error!(error = %e, "failed to get feed");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(FeedResponse {
                    items: vec![],
                    next_cursor: None,
                }),
            )
        }
    }
}

/// Health check.
async fn healthz() -> impl IntoResponse {
    Json(serde_json::json!({"ok": true}))
}
