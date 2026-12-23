/// Live main-thread animation frame metrics maintained by the responsiveness monitor.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FrameMetrics {
    /// Instantaneous frames per second derived from the latest frame gap.
    pub fps: f64,
    /// Elapsed milliseconds between the last two `requestAnimationFrame` callbacks.
    pub last_gap_ms: f64,
    /// Largest frame gap recorded since initialization or the last manual reset.
    pub peak_gap_ms: f64,
    /// Number of frame gaps exceeding the freeze threshold (100 ms).
    pub freeze_count: u32,
    /// Monotonically increasing frame counter.
    pub tick: u64,
}
