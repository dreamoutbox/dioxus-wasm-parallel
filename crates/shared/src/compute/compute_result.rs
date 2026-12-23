use serde::{Deserialize, Serialize};

/// Final merged prime-counting output returned by every execution backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComputeResult {
    /// Total number of primes in `[2, upper_bound]`.
    pub prime_count: u64,
    /// Order-independent checksum allowing cross-backend verification.
    pub checksum: u64,
    /// Echoed inclusive upper bound used for the run.
    pub upper_bound: u64,
    /// Actual number of chunks processed.
    pub chunk_count: u32,
}
