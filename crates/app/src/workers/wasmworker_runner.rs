use futures::future;
use shared::compute::ComputeRequest;
use shared::compute::ComputeResult;
use shared::compute::prime_counter;
use shared::httpbin::HttpbinRequest;
use shared::httpbin::HttpbinResult;
use wasmworker::WebWorker;
use wasmworker::WorkerPoolOptions;
use wasmworker::webworker;
use wasmworker::webworker_channel;

use crate::error::AppError;
use crate::workers::HttpbinChannelEvent;
use crate::workers::timing;
use crate::workers::wasmworker_tasks::wasmworker_count_chunk;
use crate::workers::wasmworker_tasks::wasmworker_fetch_httpbin;

const WASMWORKER_SCRIPT_PATH: &str = "/pkg/app/app.js";
const MIN_WORKERS: usize = 2;
const DEFAULT_WORKERS: usize = 4;
const MAX_WORKERS: usize = 8;

/// Computes a bounded worker pool size from `navigator.hardwareConcurrency`.
#[must_use]
pub fn desired_worker_count() -> usize {
    let detected = web_sys::window()
        .map(|window| window.navigator().hardware_concurrency())
        .filter(|count| count.is_finite() && *count >= 1.0)
        .map_or(DEFAULT_WORKERS, |count| count as usize);
    detected.clamp(MIN_WORKERS, MAX_WORKERS)
}

/// Resolves the absolute script URL so `blob:`-backed workers can import the ES module.
fn worker_script_url() -> String {
    let origin = web_sys::window()
        .and_then(|window| window.location().origin().ok())
        .unwrap_or_default();
    format!("{origin}{WASMWORKER_SCRIPT_PATH}")
}

/// Initializes the global `wasmworker` pool pointing at this crate's ES-module glue script.
///
/// If the pool was already initialized (for example across remounts), logs and returns `Ok`
/// with the desired worker count so the UI remains usable.
pub async fn init_wasmworker_pool() -> Result<usize, AppError> {
    let worker_count = desired_worker_count();
    let script_url = worker_script_url();
    let mut options = WorkerPoolOptions::new();
    options.num_workers = Some(worker_count);
    tracing::debug!(worker_count, path = %script_url, "initializing wasmworker pool");
    options.path = Some(script_url);
    if let Err(err) = wasmworker::init_worker_pool(options).await {
        tracing::debug!(?err, "wasmworker pool already initialized");
    }
    Ok(worker_count)
}

/// Fans prime-counting chunks across the `wasmworker` pool concurrently and merges partial results.
pub async fn run_compute_wasmworker(req: &ComputeRequest) -> Result<(ComputeResult, f64), AppError> {
    let chunks = prime_counter::split_chunks(req)?;
    let actual_chunk_count = u32::try_from(chunks.len())
        .map_err(|err| AppError::Worker(format!("chunk count overflow: {err}")))?;

    tracing::debug!(
        upper_bound = req.upper_bound,
        chunks = actual_chunk_count,
        "dispatching compute chunks to wasmworker pool"
    );

    let started_ms = timing::now_ms();
    let pool = wasmworker::worker_pool().await;
    let task_futures = chunks
        .iter()
        .map(|chunk| pool.run(webworker!(wasmworker_count_chunk), chunk));
    let partials = future::join_all(task_futures).await;
    let result = prime_counter::merge_chunk_results(req, actual_chunk_count, partials);
    let elapsed_ms = (timing::now_ms() - started_ms).max(0.0);

    tracing::debug!(elapsed_ms, prime_count = result.prime_count, "finished wasmworker compute");
    Ok((result, elapsed_ms))
}

/// Runs an httpbin fetch inside a dedicated `wasmworker` instance and streams status updates.
pub async fn run_httpbin_wasmworker(
    req: &HttpbinRequest,
    mut on_status: impl FnMut(String),
) -> Result<(HttpbinResult, f64), AppError> {
    let started_ms = timing::now_ms();
    on_status("Spawning wasmworker channel...".to_owned());

    let script_url = worker_script_url();
    let worker = WebWorker::with_path(Some(&script_url), None, None)
        .await
        .map_err(|err| AppError::Worker(format!("failed to spawn wasmworker: {err:?}")))?;

    let task = worker
        .run_channel(webworker_channel!(wasmworker_fetch_httpbin), req)
        .await;

    let mut streamed_result: Option<Result<HttpbinResult, String>> = None;
    while let Some(event) = task.recv::<HttpbinChannelEvent>().await {
        match event {
            HttpbinChannelEvent::Status(message) => {
                tracing::debug!(%message, "wasmworker channel status");
                on_status(message);
            }
            HttpbinChannelEvent::Finished(result) => {
                streamed_result = Some(result);
                break;
            }
        }
    }

    let final_result = match streamed_result {
        Some(result) => result,
        None => task.result().await,
    };
    let elapsed_ms = (timing::now_ms() - started_ms).max(0.0);

    let summary = final_result.map_err(AppError::Network)?;
    Ok((summary, elapsed_ms))
}
