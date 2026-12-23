//! Dedicated `gloo-worker` oneshot worker crate and browser worker binary.

pub mod gloo_task_request;
pub mod gloo_task_response;
pub mod gloo_task_worker;

pub use gloo_task_request::GlooTaskRequest;
pub use gloo_task_response::GlooTaskResponse;
pub use gloo_task_worker::GlooTaskWorker;
