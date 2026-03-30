//! Time-sortable ID generation using UUID v7.
//!
//! Encapsulated behind a function so the underlying strategy
//! can be swapped to Snowflake IDs later without changing callers.

use uuid::Uuid;

/// Generates a new time-sortable unique identifier.
pub fn new_id() -> Uuid {
    Uuid::now_v7()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_monotonically_increasing() {
        let a = new_id();
        let b = new_id();
        assert!(b > a, "UUID v7 IDs should be monotonically increasing");
    }
}
