use shared::compute::ChunkResult;
use shared::compute::ComputeChunk;
use shared::compute::prime_counter;
use shared::httpbin::HttpbinRequest;
use shared::httpbin::HttpbinResult;
use wasmworker::Channel;
use wasmworker::webworker_channel_fn;
use wasmworker::webworker_fn;

use crate::workers::HttpbinChannelEvent;
use crate::workers::httpbin_fetch;

/// Counts primes for a single chunk inside a `wasmworker` pool thread.
#[webworker_fn]
pub fn wasmworker_count_chunk(chunk: ComputeChunk) -> ChunkResult {
    prime_counter::count_primes_in_chunk(chunk)
}

/// Fetches an httpbin endpoint inside a `wasmworker` thread and streams lifecycle updates.
#[webworker_channel_fn]
pub async fn wasmworker_fetch_httpbin(
    req: HttpbinRequest,
    channel: Channel,
) -> Result<HttpbinResult, String> {
    let url = match req.full_url() {
        Ok(url) => url,
        Err(err) => {
            let message = err.to_string();
            channel.send(&HttpbinChannelEvent::Finished(Err(message.clone())));
            return Err(message);
        }
    };

    channel.send(&HttpbinChannelEvent::Status(format!(
        "Worker fetching {url}..."
    )));

    let result = httpbin_fetch::fetch_httpbin(&req).await;
    match &result {
        Ok(summary) => {
            channel.send(&HttpbinChannelEvent::Status(format!(
                "Worker received HTTP {} ({} bytes)",
                summary.status, summary.body_bytes
            )));
        }
        Err(err) => {
            channel.send(&HttpbinChannelEvent::Status(format!(
                "Worker request failed: {err}"
            )));
        }
    }

    // Clone is required because the event is streamed over the channel and also returned.
    channel.send(&HttpbinChannelEvent::Finished(result.clone()));
    result
}
