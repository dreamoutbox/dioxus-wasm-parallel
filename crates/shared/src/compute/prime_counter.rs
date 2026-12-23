use crate::compute::ChunkResult;
use crate::compute::ComputeChunk;
use crate::compute::ComputeRequest;
use crate::compute::ComputeResult;
use crate::error::SharedError;

/// Golden-ratio multiplier used so chunk sums stay order-independent and resist folding.
const CHECKSUM_MULTIPLIER: u64 = 0x9E37_79B9_7F4A_7C15;

/// First integer considered when counting primes.
const FIRST_PRIME: u64 = 2;

/// Returns `true` if `candidate` is prime using deterministic `6k +/- 1` trial division.
#[must_use]
pub fn is_prime(candidate: u64) -> bool {
    if candidate < FIRST_PRIME {
        return false;
    }
    if candidate == 2 || candidate == 3 {
        return true;
    }
    if candidate.is_multiple_of(2) || candidate.is_multiple_of(3) {
        return false;
    }

    let mut divisor = 5_u64;
    while divisor.saturating_mul(divisor) <= candidate {
        if candidate.is_multiple_of(divisor) || candidate.is_multiple_of(divisor + 2) {
            return false;
        }
        divisor += 6;
    }
    true
}

/// Splits `[2, request.upper_bound]` into contiguous non-empty [`ComputeChunk`]s.
///
/// Returns [`SharedError`] if `upper_bound < 2` or `chunk_count == 0`.
pub fn split_chunks(request: &ComputeRequest) -> Result<Vec<ComputeChunk>, SharedError> {
    if request.upper_bound < FIRST_PRIME {
        return Err(SharedError::InvalidUpperBound(request.upper_bound));
    }
    if request.chunk_count == 0 {
        return Err(SharedError::InvalidChunkCount(request.chunk_count));
    }

    let total_items = request.upper_bound - FIRST_PRIME + 1;
    let effective_chunks = u64::from(request.chunk_count).min(total_items);
    let base_size = total_items / effective_chunks;
    let remainder = total_items % effective_chunks;

    let capacity = usize::try_from(effective_chunks).unwrap_or(usize::MAX);
    let mut chunks = Vec::with_capacity(capacity);
    let mut cursor = FIRST_PRIME;

    for index in 0..effective_chunks {
        let extra = u64::from(index < remainder);
        let size = base_size + extra;
        let end = cursor + size - 1;
        chunks.push(ComputeChunk { start: cursor, end });
        cursor = end + 1;
    }

    Ok(chunks)
}

/// Counts primes inside `chunk` and returns its partial count and order-independent checksum.
#[must_use]
pub fn count_primes_in_chunk(chunk: ComputeChunk) -> ChunkResult {
    let mut prime_count = 0_u64;
    let mut checksum = 0_u64;

    for value in chunk.start..=chunk.end {
        if is_prime(value) {
            prime_count += 1;
            checksum = checksum.wrapping_add(value.wrapping_mul(CHECKSUM_MULTIPLIER));
        }
    }

    ChunkResult {
        prime_count,
        checksum,
    }
}

/// Combines chunk outputs into a final [`ComputeResult`].
#[must_use]
pub fn merge_chunk_results(
    request: &ComputeRequest,
    actual_chunk_count: u32,
    results: impl IntoIterator<Item = ChunkResult>,
) -> ComputeResult {
    let mut prime_count = 0_u64;
    let mut checksum = 0_u64;

    for chunk_result in results {
        prime_count += chunk_result.prime_count;
        checksum = checksum.wrapping_add(chunk_result.checksum);
    }

    ComputeResult {
        prime_count,
        checksum,
        upper_bound: request.upper_bound,
        chunk_count: actual_chunk_count,
    }
}

/// Executes the full prime-counting workload sequentially on the calling thread.
pub fn compute_sequential(request: &ComputeRequest) -> Result<ComputeResult, SharedError> {
    let chunks = split_chunks(request)?;
    let actual_chunk_count = u32::try_from(chunks.len()).unwrap_or(u32::MAX);
    let partials = chunks.into_iter().map(count_primes_in_chunk);
    Ok(merge_chunk_results(request, actual_chunk_count, partials))
}
