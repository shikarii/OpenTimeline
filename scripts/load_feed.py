#!/usr/bin/env python3
"""Load test for the FOE feed API."""

import argparse
import requests
import time
import uuid
import concurrent.futures
import statistics

def fetch_feed(feed_url, user_id):
    start = time.monotonic()
    r = requests.get(f"{feed_url}/v1/feed", params={"user_id": str(user_id), "limit": 20})
    elapsed = (time.monotonic() - start) * 1000  # ms
    return r.status_code, elapsed

def main():
    parser = argparse.ArgumentParser(description="Load test FOE feed API")
    parser.add_argument("--url", default="http://localhost:8081")
    parser.add_argument("--users", type=int, default=100, help="Number of unique user IDs")
    parser.add_argument("--requests", type=int, default=1000, help="Total requests")
    parser.add_argument("--concurrency", type=int, default=10)
    args = parser.parse_args()

    user_ids = [uuid.uuid4() for _ in range(args.users)]
    results = []

    print(f"Running {args.requests} requests with concurrency {args.concurrency}...")
    start = time.monotonic()

    with concurrent.futures.ThreadPoolExecutor(max_workers=args.concurrency) as pool:
        futures = []
        for i in range(args.requests):
            uid = user_ids[i % len(user_ids)]
            futures.append(pool.submit(fetch_feed, args.url, uid))

        for f in concurrent.futures.as_completed(futures):
            status, elapsed = f.result()
            results.append((status, elapsed))

    total_time = time.monotonic() - start
    latencies = [r[1] for r in results]
    errors = sum(1 for r in results if r[0] != 200)

    latencies.sort()
    print(f"\nResults ({len(results)} requests in {total_time:.1f}s):")
    print(f"  RPS:    {len(results) / total_time:.0f}")
    print(f"  p50:    {latencies[len(latencies)//2]:.1f}ms")
    print(f"  p95:    {latencies[int(len(latencies)*0.95)]:.1f}ms")
    print(f"  p99:    {latencies[int(len(latencies)*0.99)]:.1f}ms")
    print(f"  mean:   {statistics.mean(latencies):.1f}ms")
    print(f"  errors: {errors}")

if __name__ == "__main__":
    main()
