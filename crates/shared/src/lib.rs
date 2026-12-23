//! Pure domain types and deterministic workloads shared by all WASM targets.

pub mod compute;
pub mod error;
pub mod httpbin;
pub mod runner_kind;

pub use error::SharedError;
pub use runner_kind::RunnerKind;
