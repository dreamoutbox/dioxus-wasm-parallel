use shared::httpbin::HttpbinResult;

/// Completed httpbin fetch measurement for a single backend.
#[derive(Debug, Clone, PartialEq)]
pub struct HttpbinRunRecord {
    /// Status, payload summary, checksum, and preview returned by the backend.
    pub result: HttpbinResult,
    /// Wall-clock duration measured for the run in milliseconds.
    pub elapsed_ms: f64,
    /// Largest main-thread `requestAnimationFrame` gap observed during the run.
    pub peak_frame_gap_ms: f64,
}
