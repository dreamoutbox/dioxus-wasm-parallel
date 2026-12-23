use gloo_net::http::Request;
use shared::httpbin::HttpbinRequest;
use shared::httpbin::HttpbinResult;
use shared::httpbin::httpbin_summary;

/// Fetches an httpbin endpoint via `gloo_net` and summarizes the response bytes.
///
/// Shared by the main-thread runner and the `wasmworker` channel task so both perform
/// identical request construction, error formatting, and FNV-1a summarization.
pub(crate) async fn fetch_httpbin(request: &HttpbinRequest) -> Result<HttpbinResult, String> {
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
