//! Shared error types used across the FOE workspace.

use thiserror::Error;

/// Top-level error type for domain operations.
#[derive(Debug, Error)]
pub enum FoeError {
    /// A required resource was not found.
    #[error("not found: {0}")]
    NotFound(String),

    /// The request conflicts with current state.
    #[error("conflict: {0}")]
    Conflict(String),

    /// Input validation failed.
    #[error("validation: {0}")]
    Validation(String),

    /// An internal / infrastructure error occurred.
    #[error("internal: {0}")]
    Internal(String),
}
