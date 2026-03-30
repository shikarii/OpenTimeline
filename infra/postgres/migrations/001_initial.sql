-- Initial schema for Feed Orchestration Engine

CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- Posts table (system of record)
CREATE TABLE posts (
    id              UUID PRIMARY KEY,
    author_id       UUID NOT NULL,
    content         TEXT NOT NULL,
    published_at_ms BIGINT NOT NULL,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_posts_author_id ON posts (author_id);
CREATE INDEX idx_posts_published_at ON posts (published_at_ms DESC);

-- Follow relationships
CREATE TABLE follows (
    follower_id UUID NOT NULL,
    followee_id UUID NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (follower_id, followee_id)
);

CREATE INDEX idx_follows_followee ON follows (followee_id);

-- Idempotency keys for exactly-once processing
CREATE TABLE idempotency_keys (
    key       TEXT PRIMARY KEY,
    event_id  UUID NOT NULL,
    processed_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Auto-expire old idempotency keys (optional, via pg_cron or application)
CREATE INDEX idx_idempotency_keys_processed_at ON idempotency_keys (processed_at);
