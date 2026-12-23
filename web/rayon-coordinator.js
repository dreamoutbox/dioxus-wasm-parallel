// Dedicated ES-module Web Worker coordinating wasm-bindgen-rayon off the main thread.

const MIN_THREADS = 2;
const DEFAULT_THREADS = 4;
const MAX_THREADS = 8;

const MessageKind = Object.freeze({
  COMPUTE: "compute",
  HTTPBIN: "httpbin",
});

let computeParallel = null;
let fetchHttpbin = null;
let initError = null;

/**
 * Initialize the rayon WASM module and thread pool.
 * Posts `{ type: "ready", threads }` on success or `{ type: "init_error", error }` on failure.
 */
async function initialize() {
  if (!self.crossOriginIsolated || typeof SharedArrayBuffer === "undefined") {
    initError =
      "SharedArrayBuffer unavailable: page is not cross-origin isolated (missing COOP/COEP headers).";
    self.postMessage({ type: "init_error", error: initError });
    return;
  }

  try {
    const rayonModule = await import("/pkg/rayon_worker/rayon_worker.js");
    const {
      default: init,
      initThreadPool,
      compute_parallel: computeFn,
      fetch_httpbin: fetchFn,
    } = rayonModule;

    await init();

    const detected = navigator.hardwareConcurrency || DEFAULT_THREADS;
    const threads = Math.max(MIN_THREADS, Math.min(detected, MAX_THREADS));
    await initThreadPool(threads);

    computeParallel = computeFn;
    fetchHttpbin = fetchFn;

    self.postMessage({ type: "ready", threads });
  } catch (err) {
    initError = String(err);
    self.postMessage({ type: "init_error", error: initError });
  }
}

/**
 * Dispatch a single task request by `kind` and return its result payload.
 */
async function runTask(kind, payload) {
  if (initError !== null) {
    throw new Error(initError);
  }
  if (computeParallel === null || fetchHttpbin === null) {
    throw new Error("Rayon worker is not initialized yet.");
  }

  if (kind === MessageKind.COMPUTE) {
    return computeParallel(payload);
  }
  if (kind === MessageKind.HTTPBIN) {
    return await fetchHttpbin(payload);
  }

  throw new Error(`Unknown rayon worker task kind: ${String(kind)}`);
}

const initPromise = initialize();

self.addEventListener("message", async (event) => {
  const { id, kind, payload } = event.data || {};
  await initPromise;

  const t0 = performance.now();
  try {
    const data = await runTask(kind, payload);
    const elapsedMs = performance.now() - t0;
    self.postMessage({ id, ok: true, data, elapsedMs });
  } catch (err) {
    const elapsedMs = performance.now() - t0;
    self.postMessage({ id, ok: false, error: String(err), elapsedMs });
  }
});
