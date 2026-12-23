use serde::{Deserialize, Serialize};
use shared::compute::ComputeResult;
use shared::httpbin::HttpbinResult;

/// Output message returned by [`crate::GlooTaskWorker`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GlooTaskResponse {
    /// Outcome of a prime-counting request, with errors formatted as strings for worker IPC.
    Compute(Result<ComputeResult, String>),
    /// Outcome of an httpbin fetch request, with errors formatted as strings for worker IPC.
    FetchHttpbin(Result<HttpbinResult, String>),
}
