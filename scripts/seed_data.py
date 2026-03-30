#!/usr/bin/env python3
"""Seed the FOE database with sample users, follows, and posts."""

import argparse
import psycopg2
import uuid
import time
import random

def main():
    parser = argparse.ArgumentParser(description="Seed FOE database")
    parser.add_argument("--db", default="postgres://foe:foe_dev@localhost:5432/foe")
    parser.add_argument("--users", type=int, default=10)
    parser.add_argument("--posts-per-user", type=int, default=5)
    parser.add_argument("--follows-per-user", type=int, default=3)
    args = parser.parse_args()

    conn = psycopg2.connect(args.db)
    cur = conn.cursor()

    # Generate user IDs
    user_ids = [uuid.uuid4() for _ in range(args.users)]
    print(f"Creating {args.users} users with {args.posts_per_user} posts each...")

    # Insert posts
    now_ms = int(time.time() * 1000)
    for i, user_id in enumerate(user_ids):
        for j in range(args.posts_per_user):
            post_id = uuid.uuid4()
            ts = now_ms - random.randint(0, 86400000)  # up to 24h ago
            cur.execute(
                "INSERT INTO posts (id, author_id, content, published_at_ms) VALUES (%s, %s, %s, %s)",
                (str(post_id), str(user_id), f"Post {j+1} from user {i+1}", ts),
            )

    # Insert follows (each user follows N random others)
    for user_id in user_ids:
        targets = random.sample([u for u in user_ids if u != user_id], min(args.follows_per_user, len(user_ids) - 1))
        for target in targets:
            cur.execute(
                "INSERT INTO follows (follower_id, followee_id) VALUES (%s, %s) ON CONFLICT DO NOTHING",
                (str(user_id), str(target)),
            )

    conn.commit()
    cur.close()
    conn.close()

    print(f"Seeded {args.users} users, {args.users * args.posts_per_user} posts, ~{args.users * args.follows_per_user} follows")
    print(f"Sample user IDs: {[str(u) for u in user_ids[:3]]}")

if __name__ == "__main__":
    main()
