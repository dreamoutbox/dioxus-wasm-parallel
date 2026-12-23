//! Execution runners for the main thread and each Web Worker backend.

pub mod gloo_runner;
pub mod httpbin_channel_event;
pub mod httpbin_fetch;
pub mod main_thread_runner;
pub mod rayon_runner;
pub mod timing;
pub mod wasmworker_runner;
pub mod wasmworker_tasks;

pub use httpbin_channel_event::HttpbinChannelEvent;
pub use rayon_runner::RayonBridge;
