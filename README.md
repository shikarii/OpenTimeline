# OpenTimeline

**Feed Orchestration Engine (FOE)** — a high-throughput social feed pipeline built in Rust.

## Architecture

- **Ingestion API** — accepts posts and follow events via REST, publishes to Redpanda
- **Feed API** — serves user timelines with cursor-based pagination from Redis
- **Fanout Worker** — consumes events, fans out posts to follower timelines (write path)
- **Reconstruction Worker** — rebuilds timelines from PostgreSQL (cold-start / repair)

### Infrastructure

| Component | Purpose |
|-----------|---------|
| PostgreSQL 16 | System of record (posts, follows, idempotency) |
| Redis 7 | Timeline cache (ZSET per user) |
| Redpanda | Event streaming (Kafka-compatible) |

## Quick Start

```bash
# Start infrastructure
docker compose up -d

# Run a service (from project root)
cargo run -p ingestion-api

# Run all quality checks
make check
```

## Development

```bash
cargo fmt --all -- --check     # formatting
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
bash tools/check-loc.sh        # LOC enforcement
```

## Project Structure

```
services/
  ingestion-api/       POST /v1/posts, POST /v1/follows
  feed-api/            GET /v1/feed?user_id=...&cursor=...
  fanout-worker/       Consumes foe.events topic
  reconstruction-worker/  Rebuilds timelines on demand
libs/
  common/              Types, errors, UUID v7 ID generation
  contracts/           Protobuf-generated types
  foe-config/          Figment YAML + env config
  telemetry/           JSON logging, Prometheus metrics
  storage/             PostgreSQL + Redis connection pools
  graph/               Follow relationship queries
  timeline/            Redis ZSET timeline cache
  events/              Kafka producer + consumer
  ranking/             Feed scoring (recency-based v1)
  idempotency/         Exactly-once processing
```

## License

MIT
