use std::hint;

use gloo_net::http::Request;
use rayon::prelude::{ParallelIterator, ParallelSlice};
use shared::httpbin::HttpbinRequest;
use shared::httpbin::HttpbinResult;
use shared::httpbin::httpbin_summary;

/// Chunk size in bytes used for the read-only Rayon post-processing fold.
const POST_PROCESS_CHUNK_BYTES: usize = 1024;

/// Parses a JSON [`HttpbinRequest`], fetches the response, runs a read-only Rayon byte fold,
/// and returns a JSON-serialized [`HttpbinResult`].
pub(crate) async fn run_fetch_httpbin(request_json: &str) -> Result<String, String> {
    let request: HttpbinRequest =
        serde_json::from_str(request_json).map_err(|err| format!("invalid httpbin request: {err}"))?;
    let url = request.full_url().map_err(|err| err.to_string())?;

    let response = Request::get(&url)
        .send()
        .await
        .map_err(|err| format!("httpbin request failed: {err}"))?;
    let status = response.status();
    let bytes = response
        .binary()
        .await
        .map_err(|err| format!("failed to read httpbin response body: {err}"))?;

    // Keep the parallel byte fold observable without mutating the fetched payload.
    hint::black_box(parallel_byte_fold(&bytes));

    let result: HttpbinResult = httpbin_summary::build_httpbin_result(url, status, &bytes);
    serde_json::to_string(&result).map_err(|err| format!("failed to serialize httpbin result: {err}"))
}

/// Computes an associative XOR and wrapping-sum fold across `bytes` using Rayon chunks.
fn parallel_byte_fold(bytes: &[u8]) -> (u8, u64) {
    bytes
        .par_chunks(POST_PROCESS_CHUNK_BYTES)
        .map(|chunk| {
            let mut xor_value = 0_u8;
            let mut sum_value = 0_u64;
            for byte in chunk {
                xor_value ^= *byte;
                sum_value = sum_value.wrapping_add(u64::from(*byte));
            }
            (xor_value, sum_value)
        })
        .reduce(
            || (0_u8, 0_u64),
            |(left_xor, left_sum), (right_xor, right_sum)| {
                (left_xor ^ right_xor, left_sum.wrapping_add(right_sum))
            },
        )
}
