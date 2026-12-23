use serde::{Deserialize, Serialize};

/// Partial prime-counting output for a single [`super::ComputeChunk`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChunkResult {
    /// Number of primes found in the chunk.
    pub prime_count: u64,
    /// Order-independent wrapping checksum over discovered primes.
    pub checksum: u64,
}
