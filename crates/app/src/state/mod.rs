//! Reactive UI state types shared across dashboard components.

pub mod compute_run_record;
pub mod frame_metrics;
pub mod httpbin_run_record;
pub mod runner_card_state;
pub mod task_status;

pub use compute_run_record::ComputeRunRecord;
pub use frame_metrics::FrameMetrics;
pub use httpbin_run_record::HttpbinRunRecord;
pub use runner_card_state::RunnerCardState;
pub use task_status::TaskStatus;
