use thiserror::Error;

/// Errors returned by shared workload validation and request construction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum SharedError {
    /// Upper bound must be at least 2 because no primes exist below 2.
    #[error("upper bound must be at least 2, got {0}")]
    InvalidUpperBound(u64),
    /// Chunk count must be positive to partition work.
    #[error("chunk count must be at least 1, got {0}")]
    InvalidChunkCount(u32),
    /// HTTP base URL cannot be empty or whitespace-only.
    #[error("httpbin base URL must not be empty")]
    EmptyBaseUrl,
}
