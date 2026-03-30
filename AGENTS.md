# OpenTimeline — Agent Guidelines

## Workspace Layout

```
services/         — 4 binary crates (HTTP APIs and workers)
libs/             — 10 library crates (shared logic)
proto/foe/v1/     — Protobuf contracts
infra/            — Docker configs (postgres, redis, redpanda)
tools/            — CI scripts (check-loc.sh)
scripts/          — Dev utilities (seed, smoke test)
tests/integration/— Integration test crate
```

## Dependency Flow

```
ingestion-api  → common, contracts, foe-config, telemetry, storage, events, idempotency
feed-api       → common, contracts, foe-config, telemetry, storage, timeline, ranking
fanout-worker  → common, contracts, foe-config, telemetry, storage, events, timeline, graph
recon-worker   → common, contracts, foe-config, telemetry, storage, events, timeline, graph, ranking
```

## Code Rules

- No `.unwrap()` in libs — use `?` or explicit error handling
- No `pub` on internals — use `pub(crate)` / `pub(super)`
- Every public type/fn needs a `///` doc comment
- Tests go in the same file or a sibling `_tests.rs` file
- `thiserror` for library errors, `anyhow` only in service binaries
- Keep Protobuf types in `contracts` — never hand-roll wire formats

## LOC Limits (enforced by CI)

| File Type | Limit |
|-----------|-------|
| Regular `.rs` | 400 lines |
| `main.rs` | 150 lines |
| `lib.rs` / `mod.rs` | 100 lines |
| `build.rs` | 200 lines |

If a file approaches 90% of its limit, split it into submodules.

## Key Patterns

- **ID generation**: Always use `common::id::new_id()` (UUID v7)
- **Config loading**: `foe_config::ServiceConfig::load(path)`
- **Event publishing**: Encode with `prost::Message`, publish via `events::EventProducer`
- **Timeline ops**: `timeline::TimelineCache` with ZADD/ZRANGEBYSCORE
- **Idempotency**: Check-then-mark via `idempotency::IdempotencyStore`
- **Error propagation**: Use `?` operator, map external errors to domain errors

## Before Changing Code

1. Read this file and any crate-specific `AGENTS.md`
2. Read the relevant source files
3. Run `cargo check` to verify current state
4. After changes: `cargo fmt`, `cargo clippy`, `cargo test`
5. Verify LOC limits: `bash tools/check-loc.sh`
