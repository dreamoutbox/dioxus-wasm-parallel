use serde::{Deserialize, Serialize};

/// Contiguous inclusive integer range `[start, end]` processed as one task unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComputeChunk {
    /// First integer to test (inclusive).
    pub start: u64,
    /// Last integer to test (inclusive).
    pub end: u64,
}
