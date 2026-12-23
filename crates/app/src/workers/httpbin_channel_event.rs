use serde::{Deserialize, Serialize};
use shared::httpbin::HttpbinResult;

/// Messages streamed from the `wasmworker` channel task back to the UI thread.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum HttpbinChannelEvent {
    /// Intermediate progress update emitted while fetching the endpoint.
    Status(String),
    /// Terminal event carrying the summarized response or a formatted error.
    Finished(Result<HttpbinResult, String>),
}
