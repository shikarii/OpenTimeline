//! HTTP request handlers for the ingestion API.

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::Json;
use prost_types::Timestamp;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Shared application state.
#[derive(Clone)]
pub struct AppState {
    pub pg_pool: sqlx::PgPool,
    pub producer: events::EventProducer,
    pub idempotency: idempotency::IdempotencyStore,
}

/// Request body for creating a post.
#[derive(Deserialize)]
pub struct CreatePostRequest {
    pub author_id: Uuid,
    pub content: String,
    pub idempotency_key: String,
}

/// Request body for creating a follow.
#[derive(Deserialize)]
pub struct CreateFollowRequest {
    pub follower_id: Uuid,
    pub followee_id: Uuid,
    pub action: FollowAction,
    pub idempotency_key: String,
}

/// Follow action type.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FollowAction {
    Follow,
    Unfollow,
}

/// Generic API response.
#[derive(Serialize)]
pub struct ApiResponse {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Create a new post.
pub async fn create_post(
    State(state): State<AppState>,
    Json(req): Json<CreatePostRequest>,
) -> impl IntoResponse {
    let event_id = common::id::new_id();

    // Idempotency check
    match state
        .idempotency
        .mark_processed(&req.idempotency_key, event_id)
        .await
    {
        Ok(true) => {}
        Ok(false) => {
            return (
                StatusCode::OK,
                Json(ApiResponse {
                    ok: true,
                    id: None,
                    error: Some("duplicate idempotency key".into()),
                }),
            );
        }
        Err(e) => {
            tracing::error!(error = %e, "idempotency check failed");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse {
                    ok: false,
                    id: None,
                    error: Some("internal error".into()),
                }),
            );
        }
    }

    let post_id = common::id::new_id();
    let now_ms = time::OffsetDateTime::now_utc().unix_timestamp_nanos() / 1_000_000;

    // Persist post to PostgreSQL
    let insert_result = sqlx::query(
        "INSERT INTO posts (id, author_id, content, published_at_ms) VALUES ($1, $2, $3, $4)",
    )
    .bind(post_id)
    .bind(req.author_id)
    .bind(&req.content)
    .bind(now_ms as i64)
    .execute(&state.pg_pool)
    .await;

    if let Err(e) = insert_result {
        tracing::error!(error = %e, "failed to insert post");
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                ok: false,
                id: None,
                error: Some("internal error".into()),
            }),
        );
    }

    // Publish event to Redpanda
    let event = contracts::events::FeedEvent {
        event_id: event_id.to_string(),
        idempotency_key: req.idempotency_key,
        created_at: Some(Timestamp {
            seconds: (now_ms / 1000) as i64,
            nanos: ((now_ms % 1000) * 1_000_000) as i32,
        }),
        payload: Some(contracts::events::feed_event::Payload::PostCreated(
            contracts::events::PostCreated {
                post_id: post_id.to_string(),
                author_id: req.author_id.to_string(),
                content: req.content,
                published_at: Some(Timestamp {
                    seconds: (now_ms / 1000) as i64,
                    nanos: ((now_ms % 1000) * 1_000_000) as i32,
                }),
            },
        )),
    };

    if let Err(e) = state
        .producer
        .publish(&req.author_id.to_string(), &event)
        .await
    {
        tracing::error!(error = %e, "failed to publish post event");
    }

    (
        StatusCode::CREATED,
        Json(ApiResponse {
            ok: true,
            id: Some(post_id.to_string()),
            error: None,
        }),
    )
}

/// Create or remove a follow relationship.
pub async fn create_follow(
    State(state): State<AppState>,
    Json(req): Json<CreateFollowRequest>,
) -> impl IntoResponse {
    let event_id = common::id::new_id();

    match state
        .idempotency
        .mark_processed(&req.idempotency_key, event_id)
        .await
    {
        Ok(true) => {}
        Ok(false) => {
            return (
                StatusCode::OK,
                Json(ApiResponse {
                    ok: true,
                    id: None,
                    error: None,
                }),
            );
        }
        Err(e) => {
            tracing::error!(error = %e, "idempotency check failed");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse {
                    ok: false,
                    id: None,
                    error: Some("internal error".into()),
                }),
            );
        }
    }

    let action = match req.action {
        FollowAction::Follow => {
            let result = sqlx::query(
                "INSERT INTO follows (follower_id, followee_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
            )
            .bind(req.follower_id)
            .bind(req.followee_id)
            .execute(&state.pg_pool)
            .await;
            if let Err(e) = result {
                tracing::error!(error = %e, "failed to insert follow");
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ApiResponse {
                        ok: false,
                        id: None,
                        error: Some("internal error".into()),
                    }),
                );
            }
            contracts::events::follow_changed::Action::Follow
        }
        FollowAction::Unfollow => {
            let result =
                sqlx::query("DELETE FROM follows WHERE follower_id = $1 AND followee_id = $2")
                    .bind(req.follower_id)
                    .bind(req.followee_id)
                    .execute(&state.pg_pool)
                    .await;
            if let Err(e) = result {
                tracing::error!(error = %e, "failed to delete follow");
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ApiResponse {
                        ok: false,
                        id: None,
                        error: Some("internal error".into()),
                    }),
                );
            }
            contracts::events::follow_changed::Action::Unfollow
        }
    };

    let now_ms = time::OffsetDateTime::now_utc().unix_timestamp_nanos() / 1_000_000;
    let event = contracts::events::FeedEvent {
        event_id: event_id.to_string(),
        idempotency_key: req.idempotency_key,
        created_at: Some(Timestamp {
            seconds: (now_ms / 1000) as i64,
            nanos: ((now_ms % 1000) * 1_000_000) as i32,
        }),
        payload: Some(contracts::events::feed_event::Payload::FollowChanged(
            contracts::events::FollowChanged {
                follower_id: req.follower_id.to_string(),
                followee_id: req.followee_id.to_string(),
                action: action.into(),
            },
        )),
    };

    if let Err(e) = state
        .producer
        .publish(&req.follower_id.to_string(), &event)
        .await
    {
        tracing::error!(error = %e, "failed to publish follow event");
    }

    (
        StatusCode::OK,
        Json(ApiResponse {
            ok: true,
            id: None,
            error: None,
        }),
    )
}

/// Health check endpoint.
pub async fn healthz() -> impl IntoResponse {
    Json(serde_json::json!({"ok": true}))
}
