/// Lifecycle status of an individual compute or httpbin task inside a runner card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaskStatus {
    /// No task is currently running and no error is active.
    Idle,
    /// Task is in flight with a human-readable progress message.
    Running(String),
    /// Most recent task run completed successfully.
    Done,
    /// Most recent task run failed with the contained diagnostic message.
    Error(String),
}
