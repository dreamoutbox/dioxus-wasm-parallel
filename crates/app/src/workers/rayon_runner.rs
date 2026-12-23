use std::cell::Cell;
use std::cell::RefCell;
use std::collections::HashMap;
use std::future::Future;
use std::rc::Rc;

use futures::channel::oneshot;
use js_sys::Object;
use js_sys::Reflect;
use shared::compute::ComputeRequest;
use shared::compute::ComputeResult;
use shared::httpbin::HttpbinRequest;
use shared::httpbin::HttpbinResult;
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use wasm_bindgen::closure::Closure;
use web_sys::ErrorEvent;
use web_sys::MessageEvent;
use web_sys::Worker;
use web_sys::WorkerOptions;
use web_sys::WorkerType;

use crate::error::AppError;

const RAYON_COORDINATOR_PATH: &str = "/web/rayon-coordinator.js";
const KIND_COMPUTE: &str = "compute";
const KIND_HTTPBIN: &str = "httpbin";

type PendingSender = oneshot::Sender<Result<(String, f64), String>>;
type PendingMap = Rc<RefCell<HashMap<u32, PendingSender>>>;
type ReadySenderSlot = Rc<RefCell<Option<oneshot::Sender<Result<usize, String>>>>>;

/// Handle to the dedicated ES-module Web Worker coordinating `wasm-bindgen-rayon`.
///
/// Keeps its JS event listener closures alive for the lifetime of the bridge and terminates
/// the underlying Web Worker when dropped.
pub struct RayonBridge {
    worker: Worker,
    pending: PendingMap,
    next_id: Rc<Cell<u32>>,
    _on_message: Closure<dyn FnMut(MessageEvent)>,
    _on_error: Closure<dyn FnMut(ErrorEvent)>,
}

impl RayonBridge {
    /// Spawns `/web/rayon-coordinator.js` and returns the bridge plus a oneshot readiness receiver.
    ///
    /// The receiver resolves with the initialized Rayon thread count or an initialization error.
    pub fn connect() -> Result<(Self, oneshot::Receiver<Result<usize, String>>), AppError> {
        let options = WorkerOptions::new();
        options.set_type(WorkerType::Module);

        let worker = Worker::new_with_options(RAYON_COORDINATOR_PATH, &options)
            .map_err(|err| AppError::Worker(format!("failed to spawn rayon coordinator: {err:?}")))?;

        let pending: PendingMap = Rc::new(RefCell::new(HashMap::new()));
        let next_id = Rc::new(Cell::new(1_u32));
        let (ready_tx, ready_rx) = oneshot::channel::<Result<usize, String>>();
        let ready_slot = Rc::new(RefCell::new(Some(ready_tx)));

        let on_message_pending = Rc::clone(&pending);
        let on_message_ready = Rc::clone(&ready_slot);
        let on_message = Closure::<dyn FnMut(MessageEvent)>::new(move |event: MessageEvent| {
            handle_message(&event.data(), &on_message_pending, &on_message_ready);
        });

        let on_error_pending = Rc::clone(&pending);
        let on_error_ready = Rc::clone(&ready_slot);
        let on_error = Closure::<dyn FnMut(ErrorEvent)>::new(move |event: ErrorEvent| {
            let message = format!("rayon coordinator worker error: {}", event.message());
            tracing::error!(%message);
            if let Some(sender) = on_error_ready.borrow_mut().take() {
                // Receiver may already be dropped if the UI unmounted during initialization.
                let _ = sender.send(Err(message.clone()));
            }
            fail_all_pending(&on_error_pending, &message);
        });

        worker.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
        worker.set_onerror(Some(on_error.as_ref().unchecked_ref()));

        tracing::debug!(path = RAYON_COORDINATOR_PATH, "connected rayon coordinator worker");
        let bridge = Self {
            worker,
            pending,
            next_id,
            _on_message: on_message,
            _on_error: on_error,
        };
        Ok((bridge, ready_rx))
    }

    /// Dispatches a parallel prime-counting request to the Rayon coordinator worker.
    pub fn compute(
        &self,
        req: &ComputeRequest,
    ) -> impl Future<Output = Result<(ComputeResult, f64), AppError>> + use<> {
        let encoded = serde_json::to_string(req)
            .map_err(|err| AppError::Serialization(format!("compute request JSON: {err}")));
        let pending_future = match encoded {
            Ok(payload) => Ok(self.send_request(KIND_COMPUTE, payload)),
            Err(err) => Err(err),
        };

        async move {
            let (raw_json, elapsed_ms) = pending_future?.await?;
            let result: ComputeResult = serde_json::from_str(&raw_json)
                .map_err(|err| AppError::Serialization(format!("compute result JSON: {err}")))?;
            Ok((result, elapsed_ms))
        }
    }

    /// Dispatches an httpbin fetch request (with Rayon byte-fold post-processing) to the coordinator.
    pub fn fetch_httpbin(
        &self,
        req: &HttpbinRequest,
    ) -> impl Future<Output = Result<(HttpbinResult, f64), AppError>> + use<> {
        let encoded = serde_json::to_string(req)
            .map_err(|err| AppError::Serialization(format!("httpbin request JSON: {err}")));
        let pending_future = match encoded {
            Ok(payload) => Ok(self.send_request(KIND_HTTPBIN, payload)),
            Err(err) => Err(err),
        };

        async move {
            let (raw_json, elapsed_ms) = pending_future?.await?;
            let result: HttpbinResult = serde_json::from_str(&raw_json)
                .map_err(|err| AppError::Serialization(format!("httpbin result JSON: {err}")))?;
            Ok((result, elapsed_ms))
        }
    }

    fn send_request(
        &self,
        kind: &str,
        payload: String,
    ) -> impl Future<Output = Result<(String, f64), AppError>> + use<> {
        let id = self.next_id.get();
        self.next_id.set(id.wrapping_add(1).max(1));

        let (sender, receiver) = oneshot::channel::<Result<(String, f64), String>>();
        self.pending.borrow_mut().insert(id, sender);

        let message = Object::new();
        let set_result = set_property(&message, "id", &JsValue::from_f64(f64::from(id)))
            .and_then(|()| set_property(&message, "kind", &JsValue::from_str(kind)))
            .and_then(|()| set_property(&message, "payload", &JsValue::from_str(&payload)));

        let post_result = match set_result {
            Ok(()) => self
                .worker
                .post_message(&message)
                .map_err(|err| AppError::Worker(format!("postMessage failed: {err:?}"))),
            Err(err) => Err(err),
        };

        if post_result.is_err() {
            self.pending.borrow_mut().remove(&id);
        }

        async move {
            post_result?;
            let outcome = receiver
                .await
                .map_err(|_| AppError::Worker("rayon response channel closed".to_owned()))?;
            outcome.map_err(AppError::Worker)
        }
    }
}

impl Drop for RayonBridge {
    fn drop(&mut self) {
        self.worker.set_onmessage(None);
        self.worker.set_onerror(None);
        self.worker.terminate();
        fail_all_pending(&self.pending, "rayon coordinator worker terminated");
    }
}

fn handle_message(data: &JsValue, pending: &PendingMap, ready_slot: &ReadySenderSlot) {
    if let Some(msg_type) = get_string(data, "type") {
        handle_lifecycle_message(&msg_type, data, ready_slot);
        return;
    }

    let Some(id_num) = get_f64(data, "id") else {
        tracing::warn!("ignoring rayon message without numeric id");
        return;
    };
    let id = id_num as u32;
    let Some(sender) = pending.borrow_mut().remove(&id) else {
        tracing::warn!(id, "received rayon response for unknown request id");
        return;
    };

    let elapsed_ms = get_f64(data, "elapsedMs").unwrap_or(0.0).max(0.0);
    let ok = Reflect::get(data, &JsValue::from_str("ok"))
        .ok()
        .and_then(|val| val.as_bool())
        .unwrap_or(false);

    let result = if ok {
        let payload = get_string(data, "data").unwrap_or_default();
        Ok((payload, elapsed_ms))
    } else {
        let err = get_string(data, "error")
            .unwrap_or_else(|| "unknown rayon worker error".to_owned());
        Err(err)
    };

    // Caller may have stopped awaiting after unmount.
    let _ = sender.send(result);
}

fn handle_lifecycle_message(
    msg_type: &str,
    data: &JsValue,
    ready_slot: &ReadySenderSlot,
) {
    let outcome = match msg_type {
        "ready" => {
            let threads = get_f64(data, "threads").map_or(0, |count| count as usize);
            tracing::debug!(threads, "rayon coordinator ready");
            Ok(threads)
        }
        "init_error" => {
            let err = get_string(data, "error")
                .unwrap_or_else(|| "unknown rayon initialization error".to_owned());
            tracing::warn!(%err, "rayon coordinator failed to initialize");
            Err(err)
        }
        other => {
            tracing::debug!(msg_type = %other, "ignoring unknown rayon lifecycle message");
            return;
        }
    };

    if let Some(sender) = ready_slot.borrow_mut().take() {
        // Receiver may have been dropped if the UI unmounted before init completed.
        let _ = sender.send(outcome);
    }
}

fn fail_all_pending(pending: &PendingMap, message: &str) {
    let entries: Vec<_> = pending.borrow_mut().drain().collect();
    for (_id, sender) in entries {
        // Caller may have already dropped its receiver.
        let _ = sender.send(Err(message.to_owned()));
    }
}

fn set_property(target: &JsValue, key: &str, value: &JsValue) -> Result<(), AppError> {
    Reflect::set(target, &JsValue::from_str(key), value)
        .map(|_| ())
        .map_err(|err| AppError::BrowserApi(format!("failed to set JS property '{key}': {err:?}")))
}

fn get_string(target: &JsValue, key: &str) -> Option<String> {
    Reflect::get(target, &JsValue::from_str(key))
        .ok()
        .and_then(|val| val.as_string())
}

fn get_f64(target: &JsValue, key: &str) -> Option<f64> {
    Reflect::get(target, &JsValue::from_str(key))
        .ok()
        .and_then(|val| val.as_f64())
}
