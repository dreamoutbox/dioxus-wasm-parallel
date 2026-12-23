# Dioxus WASM Parallelism Demo

A single Dioxus 0.7 web application (`wasm32-unknown-unknown`, Rust 2024 edition) demonstrating how to offload heavy CPU-bound work and async HTTP requests off the browser's main UI thread using three crates side-by-side:

- **`wasm-bindgen-rayon`** — shared-memory multi-core thread pool inside a dedicated coordinator Web Worker
- **`wasmworker`** — managed Web Worker pool with `#[webworker_fn]` fan-out and `#[webworker_channel_fn]` streaming
- **`gloo-worker`** — dedicated `#[oneshot]` Web Worker binary

A sticky `requestAnimationFrame` monitor bar tracks FPS, frame gaps, freeze count (`> 100 ms`), and a tick-driven indicator bar that visibly stops and turns red when the main thread blocks.

## Backends Compared

| Runner | SharedArrayBuffer Required | Multi-core | Transport | Build Toolchain |
|---|---|---|---|---|
| **Main Thread** | No | No (UI thread) | Direct call | Stable |
| **`wasm-bindgen-rayon`** | Yes | Yes (thread pool) | Shared memory + JSON RPC | Nightly (`+atomics`, `-Z build-std`) |
| **`wasmworker`** | No | Yes (worker pool) | `postMessage` (`postcard`) | Stable |
| **`gloo-worker`** | No | No (single worker) | `postMessage` (`postcard`) | Stable |

## Workloads

### Heavy Compute (Prime Counting)
Deterministic `6k +/- 1` trial-division prime counting over `[2, N]`, split into configurable chunks (`8`, `16`, `32`, `64`). Every runner computes the same order-independent checksum so results can be cross-verified against the Main Thread baseline.

Presets: `Light` (`250k`), `Medium` (`900k`), `Heavy` (`1.8M`), `Extreme` (`3.2M`), `Ultra` (`12M`, default), `Freeze` (`25M`), `Severe` (`40M`).

### Httpbin Fetch
Fetches `https://httpbin.org` (base URL configurable in the UI) across `/get`, `/delay/1`, `/delay/2`, `/uuid`, `/headers`, and `/bytes/65536`. Returns HTTP status, elapsed time, payload size, parsed `"origin"` field, FNV-1a 64-bit checksum, and a truncated UTF-8 or hex preview.

## Project Layout

| Path | Purpose |
|---|---|
| `Cargo.toml` | Root workspace (`shared`, `gloo-worker-bin`, `app`); excludes `rayon-worker` so nightly `+atomics` flags stay isolated |
| `crates/shared/` | Pure host-testable domain types, prime counter, and httpbin summary helpers (with unit tests) |
| `crates/gloo-worker-bin/` | Shared `#[oneshot]` worker contract (`rlib`) and standalone worker binary (`bin`) |
| `crates/rayon-worker/` | Standalone nightly `+atomics` `cdylib` re-exporting `init_thread_pool`, `compute_parallel`, and `fetch_httpbin` |
| `crates/app/` | Dioxus 0.7 `cdylib` UI (exports named `start_app()` instead of `fn main()` so `wasmworker` threads do not launch the UI) |
| `web/` | `index.html`, plain `styles.css`, `gloo-worker-loader.js`, `rayon-coordinator.js`, and Cloudflare Pages `_headers` |
| `scripts/` | Executable `build.sh`, `serve.sh` / `serve.py`, and `test.sh` |

## Prerequisites

- Rust stable with target `wasm32-unknown-unknown`
- Rust nightly with component `rust-src` and target `wasm32-unknown-unknown` (for `crates/rayon-worker`)
- `wasm-bindgen-cli` version `0.2.129` (must match `wasm-bindgen = "=0.2.129"` in `Cargo.toml`)
- `cargo-nextest` (for running unit tests)
- `python3` (for the local COOP/COEP static server)

## Quick Start

```sh
# 1. Run shared unit tests and workspace clippy checks
./scripts/test.sh

# 2. Build all three WASM bundles (release) and copy web/ assets to dist/
./scripts/build.sh
# Optional debug build:
./scripts/build.sh --debug

# 3. Serve dist/ locally at http://127.0.0.1:8080 with COOP/COEP headers
./scripts/serve.sh
# Optional custom port:
PORT=3000 ./scripts/serve.sh
```

Open `http://127.0.0.1:8080` and confirm the header displays `crossOriginIsolated: true (SharedArrayBuffer enabled)` and all three worker cards show ready. Click **Run Compute (Blocks UI)** on **Main Thread** with the default **Ultra** preset to observe the indicator bar freeze, then run **Run All 3 Workers: Compute** to verify the UI stays responsive while matching the exact same prime count and checksum.

## Deployment Note

`scripts/build.sh` copies `web/_headers` to `dist/_headers` for hosts such as Cloudflare Pages that apply custom response headers from `_headers`, enabling `SharedArrayBuffer` for `wasm-bindgen-rayon`. On hosts without custom header support, `wasmworker` and `gloo-worker` continue to work normally while `wasm-bindgen-rayon` reports that cross-origin isolation is unavailable.

## What Is SharedArrayBuffer?

**`SharedArrayBuffer`** is a JavaScript buffer type that lets WebAssembly linear memory be shared directly across multiple Web Workers without copying data.

- **`wasm-bindgen-rayon` shows "SharedArrayBuffer required"** because Rayon's worker threads share a single WASM memory instance and synchronize with atomic operations (`Atomics`).
- Because of Spectre-class side-channel mitigations, browsers only expose `SharedArrayBuffer` when the page is **cross-origin isolated** (`window.crossOriginIsolated === true`). That requires the web server to send both headers on the document response:

  ```http
  Cross-Origin-Opener-Policy: same-origin
  Cross-Origin-Embedder-Policy: require-corp
  ```

- **`wasmworker` and `gloo-worker` show "No SharedArrayBuffer"** because they communicate by passing serialized messages (`postcard`) via `postMessage` instead of sharing memory. They work on static hosts that do not allow custom HTTP response headers (for example, GitHub Pages).
- The browser also forbids `Atomics.wait` on the main UI thread, so `web/rayon-coordinator.js` initializes `wasm-bindgen-rayon` inside a dedicated coordinator Web Worker rather than on the main thread.
