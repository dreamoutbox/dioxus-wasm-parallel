//! Deterministic prime-counting compute workload.

pub mod chunk_result;
pub mod compute_chunk;
pub mod compute_request;
pub mod compute_result;
pub mod prime_counter;
pub mod workload_preset;

#[cfg(test)]
mod prime_counter_test;

pub use chunk_result::ChunkResult;
pub use compute_chunk::ComputeChunk;
pub use compute_request::ComputeRequest;
pub use compute_result::ComputeResult;
pub use workload_preset::WorkloadPreset;
