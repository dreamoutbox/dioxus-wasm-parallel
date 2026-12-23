use gloo_net::http::Request;
use shared::compute::prime_counter;
use shared::httpbin::{HttpbinRequest, HttpbinResult, httpbin_summary};

use crate::GlooTaskRequest;
use crate::GlooTaskResponse;

/// Oneshot `gloo-worker` entry point handling compute and httpbin fetch tasks off the UI thread.
#[gloo_worker::oneshot::oneshot]
pub async fn GlooTaskWorker(request: GlooTaskRequest) -> GlooTaskResponse {
    match request {
        GlooTaskRequest::Compute(compute_request) => {
            let result = prime_counter::compute_sequential(&compute_request)
                .map_err(|err| err.to_string());
            GlooTaskResponse::Compute(result)
        }
        GlooTaskRequest::FetchHttpbin(httpbin_request) => {
            GlooTaskResponse::FetchHttpbin(fetch_httpbin(&httpbin_request).await)
        }
    }
}

async fn fetch_httpbin(request: &HttpbinRequest) -> Result<HttpbinResult, String> {
    let url = request.full_url().map_err(|err| err.to_string())?;
    let response = Request::get(&url)
        .send()
        .await
        .map_err(|err| format!("request to {url} failed: {err}"))?;
    let status = response.status();
    let bytes = response
        .binary()
        .await
        .map_err(|err| format!("failed to read response body from {url}: {err}"))?;
    Ok(httpbin_summary::build_httpbin_result(url, status, &bytes))
}
