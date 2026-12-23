use serde::{Deserialize, Serialize};
use shared::compute::ComputeRequest;
use shared::httpbin::HttpbinRequest;

/// Input message dispatched to [`crate::GlooTaskWorker`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GlooTaskRequest {
    /// Run the deterministic prime-counting workload sequentially inside the worker.
    Compute(ComputeRequest),
    /// Fetch an httpbin endpoint from inside the worker and summarize the payload.
    FetchHttpbin(HttpbinRequest),
}
