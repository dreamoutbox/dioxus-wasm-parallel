//! Dioxus UI components composing the parallelism comparison dashboard.

pub mod app;
pub mod frame_monitor;
pub mod run_peak_tracker;
pub mod runner_card;
pub mod workload_controls;

pub use app::App;
pub use run_peak_tracker::RunPeakTracker;
