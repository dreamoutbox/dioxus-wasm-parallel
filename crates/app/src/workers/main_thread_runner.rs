use shared::compute::ComputeRequest;
use shared::compute::ComputeResult;
use shared::compute::prime_counter;
use shared::httpbin::HttpbinRequest;
use shared::httpbin::HttpbinResult;

use crate::error::AppError;
use crate::workers::httpbin_fetch;
use crate::workers::timing;

/// Executes prime counting synchronously on the UI thread as the freeze-inducing baseline.
pub fn run_compute_main_thread(req: &ComputeRequest) -> Result<(ComputeResult, f64), AppError> {
    tracing::debug!(
        upper_bound = req.upper_bound,
        chunk_count = req.chunk_count,
        "starting main-thread compute"
    );
    let started_ms = timing::now_ms();
    let result = prime_counter::compute_sequential(req)?;
    let elapsed_ms = (timing::now_ms() - started_ms).max(0.0);
    tracing::debug!(elapsed_ms, prime_count = result.prime_count, "finished main-thread compute");
    Ok((result, elapsed_ms))
}

/// Fetches an httpbin endpoint asynchronously on the main browser event loop.
pub async fn run_httpbin_main_thread(
    req: &HttpbinRequest,
) -> Result<(HttpbinResult, f64), AppError> {
    let started_ms = timing::now_ms();
    let result = httpbin_fetch::fetch_httpbin(req)
        .await
        .map_err(AppError::Network)?;
    let elapsed_ms = (timing::now_ms() - started_ms).max(0.0);
    Ok((result, elapsed_ms))
}
