use serde::{Deserialize, Serialize};

/// Input parameters for a chunked prime-counting run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComputeRequest {
    /// Inclusive upper bound `N` for checking primes in `[2, N]`.
    pub upper_bound: u64,
    /// Target number of contiguous sub-ranges to split the work into.
    pub chunk_count: u32,
}
