use shared::compute::ComputeResult;

/// Completed prime-counting measurement for a single backend.
#[derive(Debug, Clone, PartialEq)]
pub struct ComputeRunRecord {
    /// Prime count, checksum, and run parameters returned by the backend.
    pub result: ComputeResult,
    /// Wall-clock duration measured for the run in milliseconds.
    pub elapsed_ms: f64,
    /// Largest main-thread `requestAnimationFrame` gap observed during the run.
    pub peak_frame_gap_ms: f64,
}
