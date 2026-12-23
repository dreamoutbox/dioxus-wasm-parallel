use crate::compute::ComputeRequest;
use crate::compute::prime_counter;
use crate::error::SharedError;

#[test]
fn counts_known_prime_totals() {
    let req_100 = ComputeRequest {
        upper_bound: 100,
        chunk_count: 1,
    };
    let result_100 = prime_counter::compute_sequential(&req_100).unwrap();
    assert_eq!(result_100.prime_count, 25);

    let req_10k = ComputeRequest {
        upper_bound: 10_000,
        chunk_count: 8,
    };
    let result_10k = prime_counter::compute_sequential(&req_10k).unwrap();
    assert_eq!(result_10k.prime_count, 1_229);
}

#[test]
fn chunk_partitioning_is_invariant() {
    let base_request = ComputeRequest {
        upper_bound: 20_000,
        chunk_count: 1,
    };
    let baseline = prime_counter::compute_sequential(&base_request).unwrap();

    for chunk_count in [4_u32, 17, 64] {
        let request = ComputeRequest {
            upper_bound: 20_000,
            chunk_count,
        };
        let chunks = prime_counter::split_chunks(&request).unwrap();
        let actual_len = u32::try_from(chunks.len()).unwrap();
        // Reverse order proves checksum merging is order-independent.
        let mut partials: Vec<_> = chunks
            .into_iter()
            .map(prime_counter::count_primes_in_chunk)
            .collect();
        partials.reverse();
        let merged = prime_counter::merge_chunk_results(&request, actual_len, partials);
        assert_eq!(merged.prime_count, baseline.prime_count);
        assert_eq!(merged.checksum, baseline.checksum);
        assert_eq!(merged.chunk_count, chunk_count);
    }
}

#[test]
fn clamps_chunk_count_when_larger_than_range() {
    let request = ComputeRequest {
        upper_bound: 5,
        chunk_count: 100,
    };
    let chunks = prime_counter::split_chunks(&request).unwrap();
    assert_eq!(chunks.len(), 4);
    assert_eq!(chunks[0].start, 2);
    assert_eq!(chunks[3].end, 5);
}

#[test]
fn rejects_invalid_inputs() {
    let low_bound = ComputeRequest {
        upper_bound: 1,
        chunk_count: 4,
    };
    assert_eq!(
        prime_counter::split_chunks(&low_bound),
        Err(SharedError::InvalidUpperBound(1))
    );

    let zero_chunks = ComputeRequest {
        upper_bound: 100,
        chunk_count: 0,
    };
    assert_eq!(
        prime_counter::split_chunks(&zero_chunks),
        Err(SharedError::InvalidChunkCount(0))
    );
}
