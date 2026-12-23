//! Dioxus 0.7 browser dashboard comparing main-thread and Web Worker WASM execution.

pub mod components;
pub mod error;
pub mod state;
pub mod workers;

use wasm_bindgen::prelude::wasm_bindgen;

pub use workers::wasmworker_tasks::wasmworker_count_chunk;
pub use workers::wasmworker_tasks::wasmworker_fetch_httpbin;

/// Explicit browser entry point called from `web/index.html`.
///
/// Exported as a named function rather than `#[wasm_bindgen(start)]` so worker threads
/// spawned by `wasmworker` can initialize this module without launching the Dioxus UI.
#[wasm_bindgen]
pub fn start_app() {
    let config = tracing_wasm::WASMLayerConfigBuilder::new()
        .set_max_level(tracing::Level::INFO)
        .build();
    tracing_wasm::set_as_global_default_with_config(config);
    tracing::info!("launching dioxus wasm parallelism dashboard");
    dioxus::launch(components::App);
}
