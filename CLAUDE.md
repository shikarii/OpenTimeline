# OpenTimeline

Feed Orchestration Engine (FOE) — high-throughput social feed pipeline. Rust monorepo with Redpanda event streaming, PostgreSQL persistence, and Redis timeline caching.

## Packages

| Crate | Description | LOC Limit |
|-------|-------------|-----------|
| `services/ingestion-api` | Accepts posts and follows, publishes to Redpanda | 400 lines/file |
| `services/feed-api` | Serves user timelines with cursor pagination | 400 lines/file |
| `services/fanout-worker` | Fans out posts to follower timelines | 400 lines/file |
| `services/reconstruction-worker` | Rebuilds timelines from source of truth | 400 lines/file |
| `libs/common` | Shared types, errors, ID generation | 300 lines/file |
| `libs/contracts` | Protobuf-generated types | 300 lines/file |
| `libs/foe-config` | Figment-based config loading | 300 lines/file |
| `libs/telemetry` | Logging, metrics, tracing | 300 lines/file |
| `libs/storage` | PostgreSQL and Redis connection pools | 300 lines/file |
| `libs/graph` | Social graph (follow/unfollow) | 300 lines/file |
| `libs/timeline` | Redis ZSET timeline cache | 300 lines/file |
| `libs/events` | Kafka/Redpanda producer and consumer | 300 lines/file |
| `libs/ranking` | Feed scoring algorithms | 300 lines/file |
| `libs/idempotency` | Exactly-once processing via PostgreSQL | 300 lines/file |

## Commands

```bash
cargo fmt --all -- --check     # formatting
cargo clippy --workspace --all-targets -- -D warnings  # lints
cargo test --workspace         # all tests
cargo build --workspace --release  # release build
make check                     # fmt + clippy + test + loc
bash tools/check-loc.sh        # LOC enforcement
```

## Rules

- **LOC limits enforced in CI with ZERO exceptions** — no allowlists
- Read `AGENTS.md` before modifying any crate
- Never push to `develop` or `main` directly — feature branch + PR only
- No `.unwrap()` in library or production code — use proper error handling
- All public APIs must have doc comments
- Prefer `thiserror` for error types, `anyhow` only in binaries

## Architecture

- **Fanout-on-write** for non-celebrity users
- **Redpanda** as the event bus (Kafka-compatible)
- **PostgreSQL** as the system of record for posts, follows, idempotency
- **Redis ZSETs** for per-user timeline caching (key: `feed:user:{user_id}`)
- **UUID v7** for time-sortable IDs (encapsulated for future Snowflake swap)
- **Cursor-based pagination** with opaque base64-encoded cursors
- Timeline trimmed to 800 entries max per user
- Kafka partitioned by `actor_id` for per-user ordering

## Before Starting a Task

1. Which crate and module?
2. Read `AGENTS.md` (root and any inner `AGENTS.md` in the crate)
3. `cargo check` to verify starting state
4. Stay under LOC limits — split if approaching 90%

## Token Optimization Rules

Agents working on this codebase must minimize token usage:

- **Lazy-load context**: Read only files relevant to the current task
- **Plan-first**: Break large features into explicit task lists before writing code
- **First-pass correctness**: Include I/O examples and pre/post conditions in prompts
- **No blind retries**: On error, include the exact error message in the fix prompt
- **Selective retrieval**: Read specific functions, not entire files, when possible
