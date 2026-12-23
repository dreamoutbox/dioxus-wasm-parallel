//! Standalone `cdylib` worker executing parallel Rayon workloads in WebAssembly.

mod rayon_compute;
mod rayon_httpbin;

use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

pub use wasm_bindgen_rayon::init_thread_pool;

/// Runs chunked prime counting across the initialized Rayon thread pool.
///
/// `request_json` must be a JSON-encoded `ComputeRequest`. Returns a JSON-encoded `ComputeResult`.
#[wasm_bindgen]
pub fn compute_parallel(request_json: &str) -> Result<String, JsValue> {
    rayon_compute::run_compute_parallel(request_json).map_err(|err| JsValue::from_str(&err))
}

/// Fetches an httpbin endpoint and runs a read-only Rayon byte fold over the response body.
///
/// `request_json` must be a JSON-encoded `HttpbinRequest`. Returns a JSON-encoded `HttpbinResult`.
#[wasm_bindgen]
pub async fn fetch_httpbin(request_json: &str) -> Result<String, JsValue> {
    rayon_httpbin::run_fetch_httpbin(request_json)
        .await
        .map_err(|err| JsValue::from_str(&err))
}
