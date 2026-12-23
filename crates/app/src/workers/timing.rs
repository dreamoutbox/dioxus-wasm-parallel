use futures::channel::oneshot;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

/// Returns a high-resolution monotonic timestamp in milliseconds using `performance.now()`.
#[must_use]
pub fn now_ms() -> f64 {
    let Some(window) = web_sys::window() else {
        return 0.0;
    };
    let Some(performance) = window.performance() else {
        return 0.0;
    };
    performance.now()
}

/// Suspends until the browser schedules the next `requestAnimationFrame` callback.
///
/// Used before deliberately blocking the main thread so the UI can paint its "Running" state,
/// and after returning so the responsiveness monitor records the resulting frame gap.
pub async fn yield_next_frame() {
    let Some(window) = web_sys::window() else {
        return;
    };

    let (sender, receiver) = oneshot::channel::<()>();
    let callback = Closure::once_into_js(move || {
        // Receiver may have been dropped if the caller future was cancelled.
        let _ = sender.send(());
    });

    if let Some(function) = callback.dyn_ref::<js_sys::Function>()
        && window.request_animation_frame(function).is_ok()
    {
        // Cancellation simply drops the sender, which we treat as completion.
        let _ = receiver.await;
    }
}
