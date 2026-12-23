use shared::RunnerKind;

use crate::state::ComputeRunRecord;
use crate::state::HttpbinRunRecord;
use crate::state::TaskStatus;

/// Complete display state for one execution backend card.
#[derive(Debug, Clone, PartialEq)]
pub struct RunnerCardState {
    /// Backend represented by this card.
    pub kind: RunnerKind,
    /// Whether the backend is ready to accept new runs.
    pub ready: bool,
    /// Short readiness summary shown in the card badge.
    pub ready_label: String,
    /// Status of the compute benchmark.
    pub compute_status: TaskStatus,
    /// Most recent successful compute measurement, if any.
    pub compute_record: Option<ComputeRunRecord>,
    /// Status of the httpbin fetch benchmark.
    pub httpbin_status: TaskStatus,
    /// Most recent successful httpbin measurement, if any.
    pub httpbin_record: Option<HttpbinRunRecord>,
}

impl RunnerCardState {
    /// Builds the initial card state for `kind` before async worker initialization completes.
    #[must_use]
    pub fn new(kind: RunnerKind, ready: bool, ready_label: String) -> Self {
        Self {
            kind,
            ready,
            ready_label,
            compute_status: TaskStatus::Idle,
            compute_record: None,
            httpbin_status: TaskStatus::Idle,
            httpbin_record: None,
        }
    }

    /// Returns `true` when either the compute or httpbin task is currently executing.
    #[must_use]
    pub fn is_running(&self) -> bool {
        matches!(self.compute_status, TaskStatus::Running(_))
            || matches!(self.httpbin_status, TaskStatus::Running(_))
    }

    /// Returns `true` when either task ended in an error state.
    #[must_use]
    pub fn has_error(&self) -> bool {
        matches!(self.compute_status, TaskStatus::Error(_))
            || matches!(self.httpbin_status, TaskStatus::Error(_))
    }
}
