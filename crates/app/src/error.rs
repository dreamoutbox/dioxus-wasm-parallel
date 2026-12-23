use shared::SharedError;
use thiserror::Error;

/// Errors surfaced while initializing workers or running dashboard benchmarks.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AppError {
    /// Validation failure from shared workload types.
    #[error("shared validation error: {0}")]
    Shared(#[from] SharedError),
    /// Worker initialization, RPC, or termination failure.
    #[error("worker error: {0}")]
    Worker(String),
    /// JSON serialization or deserialization failure across worker boundaries.
    #[error("serialization error: {0}")]
    Serialization(String),
    /// HTTP fetch or response-body read failure.
    #[error("network error: {0}")]
    Network(String),
    /// Missing or failing browser Web API (`window`, `performance`, `Worker`, etc.).
    #[error("browser API error: {0}")]
    BrowserApi(String),
}
