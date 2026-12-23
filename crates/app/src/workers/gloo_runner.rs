use gloo_worker::Spawnable;
use gloo_worker_bin::GlooTaskRequest;
use gloo_worker_bin::GlooTaskResponse;
use gloo_worker_bin::GlooTaskWorker;
use shared::compute::ComputeRequest;
use shared::compute::ComputeResult;
use shared::httpbin::HttpbinRequest;
use shared::httpbin::HttpbinResult;

use crate::error::AppError;
use crate::workers::timing;

const GLOO_WORKER_LOADER_PATH: &str = "/web/gloo-worker-loader.js";

/// Spawns a oneshot `gloo-worker` instance to compute primes off the UI thread.
pub async fn run_compute_gloo(req: &ComputeRequest) -> Result<(ComputeResult, f64), AppError> {
    let (response, elapsed_ms) = spawn_and_run(GlooTaskRequest::Compute(*req)).await?;
    match response {
        GlooTaskResponse::Compute(result) => {
            let compute_result = result.map_err(AppError::Worker)?;
            Ok((compute_result, elapsed_ms))
        }
        GlooTaskResponse::FetchHttpbin(_) => Err(AppError::Worker(
            "unexpected httpbin response from gloo-worker compute task".to_owned(),
        )),
    }
}

/// Spawns a oneshot `gloo-worker` instance to fetch an httpbin endpoint off the UI thread.
pub async fn run_httpbin_gloo(req: &HttpbinRequest) -> Result<(HttpbinResult, f64), AppError> {
    // Request must be owned inside the serialized worker message.
    let (response, elapsed_ms) = spawn_and_run(GlooTaskRequest::FetchHttpbin(req.clone())).await?;
    match response {
        GlooTaskResponse::FetchHttpbin(result) => {
            let httpbin_result = result.map_err(AppError::Network)?;
            Ok((httpbin_result, elapsed_ms))
        }
        GlooTaskResponse::Compute(_) => Err(AppError::Worker(
            "unexpected compute response from gloo-worker httpbin task".to_owned(),
        )),
    }
}

async fn spawn_and_run(request: GlooTaskRequest) -> Result<(GlooTaskResponse, f64), AppError> {
    tracing::debug!(loader = GLOO_WORKER_LOADER_PATH, "spawning gloo-worker oneshot task");
    let started_ms = timing::now_ms();
    let mut bridge = GlooTaskWorker::spawner()
        .as_module(true)
        .with_loader(true)
        .spawn(GLOO_WORKER_LOADER_PATH);
    let response = bridge.run(request).await;
    let elapsed_ms = (timing::now_ms() - started_ms).max(0.0);
    Ok((response, elapsed_ms))
}
