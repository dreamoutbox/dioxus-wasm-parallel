use rayon::prelude::{IntoParallelIterator, ParallelIterator};
use shared::compute::ComputeRequest;
use shared::compute::ComputeResult;
use shared::compute::prime_counter;

/// Parses a JSON [`ComputeRequest`], counts primes in parallel via Rayon, and returns JSON.
///
/// `request_json` must deserialize into [`ComputeRequest`] with a valid upper bound and chunk count.
pub(crate) fn run_compute_parallel(request_json: &str) -> Result<String, String> {
    let request: ComputeRequest =
        serde_json::from_str(request_json).map_err(|err| format!("invalid compute request: {err}"))?;
    let chunks = prime_counter::split_chunks(&request).map_err(|err| err.to_string())?;
    let actual_chunk_count =
        u32::try_from(chunks.len()).map_err(|err| format!("chunk count overflow: {err}"))?;

    let partials: Vec<_> = chunks
        .into_par_iter()
        .map(prime_counter::count_primes_in_chunk)
        .collect();
    let result: ComputeResult =
        prime_counter::merge_chunk_results(&request, actual_chunk_count, partials);

    serde_json::to_string(&result).map_err(|err| format!("failed to serialize compute result: {err}"))
}
