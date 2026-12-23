use serde::{Deserialize, Serialize};

/// Summarized httpbin response produced inside a worker or on the main thread.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HttpbinResult {
    /// Fully resolved URL that was fetched.
    pub url: String,
    /// HTTP response status code.
    pub status: u16,
    /// Exact payload length in bytes.
    pub body_bytes: usize,
    /// FNV-1a 64-bit checksum over the raw response body.
    pub fnv1a_checksum: u64,
    /// Parsed JSON `"origin"` field when present.
    pub origin: Option<String>,
    /// Safe human-readable preview (UTF-8 snippet or hex prefix for binary payloads).
    pub preview: String,
}
