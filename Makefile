.PHONY: build test check fmt clippy clean loc infra-up infra-down

build:
	cargo build --workspace

release:
	cargo build --workspace --release

test:
	cargo test --workspace

check: fmt clippy test loc

fmt:
	cargo fmt --all -- --check

clippy:
	cargo clippy --workspace --all-targets -- -D warnings

loc:
	bash tools/check-loc.sh

clean:
	cargo clean

# Infrastructure
infra-up:
	docker compose up -d

infra-down:
	docker compose down -v

# Run individual services (requires infra-up first)
run-ingestion:
	cargo run -p ingestion-api

run-feed:
	cargo run -p feed-api

run-fanout:
	cargo run -p fanout-worker

run-reconstruction:
	cargo run -p reconstruction-worker
