# Dioxus Cross-Platform + Web Threading — Knowledge Notes

## Cross-platform Rust UI
- **Dioxus** — single Rust codebase → web (WASM), desktop (native webview, no Electron), mobile (iOS/Android), TUI. React-like API (`#[component]`, RSX, hooks).
  - `cargo install dioxus-cli`, `dx new my-app`, `dx serve --platform {web,desktop,mobile}`
  - Web is the best-supported target; mobile is weakest (webview or experimental WGPU/Blitz).
- Alternatives: **Tauri** (web+desktop solid, mobile less mature), **egui** (immediate-mode, not HTML-based), **Slint** (declarative, non-HTML native look), **Leptos** (web-only, pair with Tauri for desktop).

## Web target threading model
- Dioxus on web runs on the browser's **single main JS thread** — same as any WASM app. No OS threads on `wasm32-unknown-unknown`.
- `spawn`/`use_future` = cooperative async concurrency, not parallelism. Fine for I/O, **not** for CPU-bound compute — blocks main thread → frozen/unresponsive UI, dropped frames.
- Fix: push heavy compute off the main thread into a **Web Worker**, message-pass results back into Dioxus state/signals.

## Solutions compared

| Crate | Needs SharedArrayBuffer (COOP/COEP) | Model | Notes |
|---|---|---|---|
| `wasm-bindgen-rayon` | Yes | True shared-memory data-parallelism (`par_iter`) | Needs nightly `-Z build-std`; best for CPU-bound parallel workloads; blocked on hosts without custom headers |
| `wasmworker` | No | Worker / worker pool, round-robin or load-based dispatch, `par_map` iterator ext | Low boilerplate, actively maintained (0.4.0, Mar 2026), postcard serialization by default |
| `gloo-worker` | No | Single worker, manual message-passing (`Worker` trait, `WorkerBridge`) | Requires a separate compiled worker binary + extra `wasm-pack` build step; integrates cleanly with Dioxus `spawn`/`.await` |

### Decision rule
- Workload is parallel + shared-memory-shaped, host supports custom headers (e.g. Cloudflare Pages) → `wasm-bindgen-rayon`
- Workload is "offload this chunk," or host is GitHub Pages (no COOP/COEP) → `wasmworker` (or `gloo-worker` if Yew-adjacent)

## Hosting header support
- **Cloudflare Pages**: supports custom headers via a `_headers` file in build output. Can set COOP/COEP directly:
  ```
  /*
    Cross-Origin-Opener-Policy: same-origin
    Cross-Origin-Embedder-Policy: require-corp
  ```
- **GitHub Pages**: does **not** support custom response headers (no ETA). Workaround: `coi-serviceworker` emulates COOP/COEP client-side — works best in Chromium, inconsistent in Firefox, unreliable in Safari. Treat as a hack, not a primary-target solution.

## Code patterns

### `wasm-bindgen-rayon`
```rust
pub use wasm_bindgen_rayon::init_thread_pool;
use rayon::prelude::*;

#[wasm_bindgen]
pub fn heavy_sum(data: Vec<u64>) -> u64 {
    data.par_iter().map(|n| expensive(*n)).sum()
}
```
```js
await init();
await initThreadPool(navigator.hardwareConcurrency);
```
Build: `RUSTFLAGS='-C target-feature=+atomics,+bulk-memory,+mutable-globals' rustup run nightly wasm-pack build --target web -- -Z build-std=panic_abort,std`

**Dioxus integration**: bridge via `document::eval` (JS interop), since the thread pool init is JS-driven — no direct Rust-to-Rust call path.

### `wasmworker`
```rust
#[webworker_fn]
pub fn expensive(input: Input) -> Output { Output((0..input.0).sum()) }

pub async fn run_many(items: Vec<u64>) -> Vec<u64> {
    items.into_iter().par_map(|n| (0..n).sum::<u64>()).await.collect()
}
```
**Dioxus integration**: call directly inside `spawn { ... }`, `.await` the result, `.set()` into a signal. No eval needed.

### `gloo-worker`
```rust
// separate bin target, e.g. src/bin/compute_worker.rs
impl Worker for ComputeWorker {
    type Input = Input;
    type Output = Output;
    fn received(&mut self, scope: &WorkerScope<Self>, msg: Self::Input, id: HandlerId) {
        scope.respond(id, Output((0..msg.0).sum()));
    }
}
```
```rust
// Dioxus component
let bridge = use_signal(|| ComputeWorker::spawner().spawn("/compute_worker.js"));
spawn(async move {
    let out: Output = bridge.read().send(Input(5_000_000)).await;
    result.set(Some(out.0));
});
```
Caveat: requires its own `wasm-pack build --target no-modules` step beyond `dx build`. `WorkerBridge` is `!Send` — hold at component scope, don't share across unrelated async boundaries.
