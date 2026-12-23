use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;

use dioxus::core::use_drop;
use dioxus::prelude::Element;
use dioxus::prelude::Props;
use dioxus::prelude::ReadableExt;
use dioxus::prelude::Signal;
use dioxus::prelude::WritableExt;
use dioxus::prelude::component;
use dioxus::prelude::dioxus_core;
use dioxus::prelude::dioxus_elements;
#[cfg(debug_assertions)]
use dioxus::prelude::dioxus_signals;
use dioxus::prelude::rsx;
use dioxus::prelude::use_effect;
use dioxus::prelude::use_hook;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

use crate::components::RunPeakTracker;
use crate::state::FrameMetrics;

/// Frame gap threshold in milliseconds above which a frame is counted as a UI freeze.
const FREEZE_THRESHOLD_MS: f64 = 100.0;
const JANK_THRESHOLD_MS: f64 = 40.0;

type FrameClosure = Closure<dyn FnMut(f64)>;

/// Live main-thread responsiveness monitor driven by `requestAnimationFrame`.
#[component]
pub fn FrameMonitor(
    metrics: Signal<FrameMetrics>,
    peak_tracker: RunPeakTracker,
    click_count: Signal<u32>,
) -> Element {
    let active = use_hook(|| Rc::new(Cell::new(true)));
    let started = use_hook(|| Rc::new(Cell::new(false)));
    let raf_id = use_hook(|| Rc::new(Cell::new(None::<i32>)));
    let callback_slot = use_hook(|| Rc::new(RefCell::new(None::<FrameClosure>)));

    let drop_active = Rc::clone(&active);
    let drop_raf_id = Rc::clone(&raf_id);
    let drop_slot = Rc::clone(&callback_slot);
    use_drop(move || {
        drop_active.set(false);
        if let Some(id) = drop_raf_id.take()
            && let Some(window) = web_sys::window()
        {
            // Cancel before dropping the closure so the browser cannot invoke freed memory.
            let _ = window.cancel_animation_frame(id);
        }
        drop_slot.borrow_mut().take();
    });

    let effect_active = Rc::clone(&active);
    let effect_started = Rc::clone(&started);
    let effect_raf_id = Rc::clone(&raf_id);
    let effect_slot = Rc::clone(&callback_slot);
    let effect_tracker = peak_tracker.clone();
    use_effect(move || {
        if effect_started.replace(true) {
            return;
        }
        start_raf_loop(
            metrics,
            effect_tracker.clone(),
            Rc::clone(&effect_active),
            Rc::clone(&effect_raf_id),
            Rc::clone(&effect_slot),
        );
    });

    let snapshot = *metrics.read();
    let clicks = *click_count.read();
    let (status_class, status_label) = frame_status_badge(&snapshot);
    let gap_value_class = if snapshot.last_gap_ms > FREEZE_THRESHOLD_MS {
        "metric-value frozen"
    } else {
        "metric-value"
    };
    let peak_value_class = if snapshot.peak_gap_ms > FREEZE_THRESHOLD_MS {
        "metric-value frozen"
    } else {
        "metric-value"
    };
    let freeze_value_class = if snapshot.freeze_count > 0 {
        "metric-value frozen"
    } else {
        "metric-value"
    };
    let runner_class = if snapshot.last_gap_ms > FREEZE_THRESHOLD_MS {
        "anim-runner frozen"
    } else {
        "anim-runner"
    };
    // Drive position from requestAnimationFrame ticks so the bar physically stalls during a JS freeze.
    let runner_left_pct = runner_position_pct(snapshot.tick);

    rsx! {
        section { class: "monitor-card",
            div { class: "monitor-bar",
                div { class: "monitor-title",
                    span { class: "metric-label", "Main Thread" }
                    span { class: "{status_class}", "{status_label}" }
                }

                div { class: "monitor-metrics",
                    span { class: "metric-item",
                        "FPS: "
                        strong { class: "metric-value", "{snapshot.fps:.0}" }
                    }
                    span { class: "metric-item",
                        "Last: "
                        strong { class: "{gap_value_class}", "{snapshot.last_gap_ms:.1} ms" }
                    }
                    span { class: "metric-item",
                        "Peak: "
                        strong { class: "{peak_value_class}", "{snapshot.peak_gap_ms:.1} ms" }
                    }
                    span { class: "metric-item",
                        "Freezes: "
                        strong { class: "{freeze_value_class}", "{snapshot.freeze_count}" }
                    }
                }

                div { class: "monitor-actions",
                    button {
                        class: "btn btn-secondary",
                        onclick: move |_| {
                            let next = click_count.peek().saturating_add(1);
                            click_count.set(next);
                        },
                        "Click test ({clicks})"
                    }
                    button {
                        class: "btn btn-secondary",
                        onclick: move |_| {
                            let current = *metrics.peek();
                            metrics.set(FrameMetrics {
                                fps: current.fps,
                                last_gap_ms: 0.0,
                                peak_gap_ms: 0.0,
                                freeze_count: 0,
                                tick: current.tick,
                            });
                        },
                        "Reset"
                    }
                }
            }

            div { class: "anim-track",
                div { class: "{runner_class}", style: "left: {runner_left_pct:.2}%;" }
            }
        }
    }
}

fn runner_position_pct(tick: u64) -> f64 {
    const HALF_CYCLE_TICKS: u64 = 60;
    const FULL_CYCLE_TICKS: u64 = HALF_CYCLE_TICKS * 2;
    const MAX_LEFT_PCT: f64 = 92.0;

    let phase = tick % FULL_CYCLE_TICKS;
    let step = if phase <= HALF_CYCLE_TICKS {
        phase
    } else {
        FULL_CYCLE_TICKS - phase
    };
    (step as f64 / HALF_CYCLE_TICKS as f64) * MAX_LEFT_PCT
}

fn frame_status_badge(snapshot: &FrameMetrics) -> (&'static str, &'static str) {
    if snapshot.last_gap_ms > FREEZE_THRESHOLD_MS {
        ("badge badge-err", "UI Frozen")
    } else if snapshot.last_gap_ms > JANK_THRESHOLD_MS || snapshot.peak_gap_ms > FREEZE_THRESHOLD_MS
    {
        ("badge badge-warn", "Freeze recorded")
    } else {
        ("badge badge-ok", "Smooth")
    }
}

fn start_raf_loop(
    mut metrics: Signal<FrameMetrics>,
    tracker: RunPeakTracker,
    active: Rc<Cell<bool>>,
    raf_id: Rc<Cell<Option<i32>>>,
    slot: Rc<RefCell<Option<FrameClosure>>>,
) {
    let Some(window) = web_sys::window() else {
        tracing::warn!("window unavailable; responsiveness monitor disabled");
        return;
    };

    let last_timestamp = Rc::new(Cell::new(None::<f64>));
    let loop_raf_id = Rc::clone(&raf_id);
    let loop_slot = Rc::clone(&slot);
    let callback = Closure::<dyn FnMut(f64)>::new(move |timestamp: f64| {
        if !active.get() {
            return;
        }

        if let Some(previous) = last_timestamp.replace(Some(timestamp)) {
            let gap_ms = (timestamp - previous).max(0.0);
            let fps = if gap_ms > 0.0 {
                (1000.0 / gap_ms).min(240.0)
            } else {
                0.0
            };

            tracker.record_gap(gap_ms);

            let current = *metrics.peek();
            let peak_gap_ms = current.peak_gap_ms.max(gap_ms);
            let freeze_inc = u32::from(gap_ms > FREEZE_THRESHOLD_MS);
            metrics.set(FrameMetrics {
                fps,
                last_gap_ms: gap_ms,
                peak_gap_ms,
                freeze_count: current.freeze_count.saturating_add(freeze_inc),
                tick: current.tick.wrapping_add(1),
            });
        }

        if let Some(win) = web_sys::window()
            && let Some(cb) = loop_slot.borrow().as_ref()
        {
            match win.request_animation_frame(cb.as_ref().unchecked_ref()) {
                Ok(next_id) => loop_raf_id.set(Some(next_id)),
                Err(err) => tracing::warn!(?err, "failed to schedule next animation frame"),
            }
        }
    });

    match window.request_animation_frame(callback.as_ref().unchecked_ref()) {
        Ok(initial_id) => raf_id.set(Some(initial_id)),
        Err(err) => {
            tracing::warn!(?err, "failed to start animation frame loop");
            return;
        }
    }

    *slot.borrow_mut() = Some(callback);
}
