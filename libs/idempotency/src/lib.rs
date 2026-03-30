//! Idempotency key persistence for exactly-once processing.

pub mod store;

pub use store::IdempotencyStore;
