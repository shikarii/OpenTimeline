#!/usr/bin/env bash
# Smoke test for FOE services.
# Requires: ingestion-api and feed-api running, infrastructure up.

set -euo pipefail

INGESTION_URL="${INGESTION_URL:-http://localhost:8080}"
FEED_URL="${FEED_URL:-http://localhost:8081}"

PASS=0
FAIL=0
SKIP=0

run_test() {
    local name="$1"
    shift
    printf "%-50s " "$name"
    if "$@"; then
        echo "PASS"
        PASS=$((PASS + 1))
    else
        echo "FAIL"
        FAIL=$((FAIL + 1))
    fi
}

skip_test() {
    printf "%-50s SKIP\n" "$1"
    SKIP=$((SKIP + 1))
}

# --- Health checks ---

test_ingestion_healthz() {
    local status
    status=$(curl -s -o /dev/null -w '%{http_code}' "$INGESTION_URL/healthz")
    [ "$status" = "200" ]
}

test_feed_healthz() {
    local status
    status=$(curl -s -o /dev/null -w '%{http_code}' "$FEED_URL/healthz")
    [ "$status" = "200" ]
}

# --- Ingestion ---

test_create_post() {
    local status
    status=$(curl -s -o /dev/null -w '%{http_code}' \
        -X POST "$INGESTION_URL/v1/posts" \
        -H "Content-Type: application/json" \
        -d '{
            "author_id": "00000000-0000-0000-0000-000000000001",
            "content": "Hello from smoke test",
            "idempotency_key": "smoke-test-post-1"
        }')
    [ "$status" = "201" ]
}

# --- Feed ---

test_get_feed() {
    local status
    status=$(curl -s -o /dev/null -w '%{http_code}' \
        "$FEED_URL/v1/feed?user_id=00000000-0000-0000-0000-000000000002")
    [ "$status" = "200" ]
}

echo "=== FOE Smoke Tests ==="
echo ""

run_test "ingestion-api /healthz" test_ingestion_healthz
run_test "feed-api /healthz" test_feed_healthz
run_test "POST /v1/posts" test_create_post
run_test "GET /v1/feed" test_get_feed

echo ""
echo "=== Results: $PASS passed, $FAIL failed, $SKIP skipped ==="

[ "$FAIL" -eq 0 ]
