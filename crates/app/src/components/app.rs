use std::cell::Cell;
use std::rc::Rc;

use dioxus::prelude::Element;
use dioxus::prelude::ReadableExt;
use dioxus::prelude::Signal;
use dioxus::prelude::WritableExt;
use dioxus::prelude::component;
use dioxus::prelude::dioxus_core;
use dioxus::prelude::dioxus_elements;
#[cfg(debug_assertions)]
use dioxus::prelude::dioxus_signals;
use dioxus::prelude::rsx;
use dioxus::prelude::spawn;
use dioxus::prelude::use_effect;
use dioxus::prelude::use_hook;
use dioxus::prelude::use_signal;
use js_sys::Reflect;
use shared::RunnerKind;
use shared::compute::ComputeRequest;
use shared::compute::ComputeResult;
use shared::compute::WorkloadPreset;
use shared::httpbin::HttpbinEndpoint;
use shared::httpbin::HttpbinRequest;
use shared::httpbin::HttpbinResult;
use wasm_bindgen::JsValue;

use crate::components::RunPeakTracker;
use crate::components::frame_monitor::FrameMonitor;
use crate::components::runner_card::RunnerCard;
use crate::components::workload_controls::WorkloadControls;
use crate::error::AppError;
use crate::state::ComputeRunRecord;
use crate::state::FrameMetrics;
use crate::state::HttpbinRunRecord;
use crate::state::RunnerCardState;
use crate::state::TaskStatus;
use crate::workers::RayonBridge;
use crate::workers::gloo_runner;
use crate::workers::main_thread_runner;
use crate::workers::timing;
use crate::workers::wasmworker_runner;

const DEFAULT_CHUNK_COUNT: u32 = 16;

/// Root dashboard component wiring frame monitoring, controls, and all four execution backends.
#[component]
pub fn App() -> Element {
    let cross_origin_isolated = use_hook(detect_cross_origin_isolated);
    let hardware_concurrency = use_hook(detect_hardware_concurrency);
    let peak_tracker = use_hook(RunPeakTracker::default);
    let initialized = use_hook(|| Rc::new(Cell::new(false)));

    let frame_metrics = use_signal(FrameMetrics::default);
    let click_count = use_signal(|| 0_u32);
    let mut preset = use_signal(|| WorkloadPreset::Ultra);
    let mut chunk_count = use_signal(|| DEFAULT_CHUNK_COUNT);
    let mut endpoint = use_signal(|| HttpbinEndpoint::Get);
    let mut base_url = use_signal(|| HttpbinRequest::DEFAULT_BASE_URL.to_owned());

    let rayon_bridge: Signal<Option<Rc<RayonBridge>>> = use_signal(|| None);
    let main_card = use_signal(|| {
        RunnerCardState::new(RunnerKind::MainThread, true, "UI thread ready".to_owned())
    });
    let rayon_card = use_signal(|| {
        RunnerCardState::new(RunnerKind::Rayon, false, "Initializing pool...".to_owned())
    });
    let wasmworker_card = use_signal(|| {
        RunnerCardState::new(
            RunnerKind::WasmWorker,
            false,
            "Initializing pool...".to_owned(),
        )
    });
    let gloo_card = use_signal(|| {
        RunnerCardState::new(
            RunnerKind::GlooWorker,
            true,
            "Ready (spawns on demand)".to_owned(),
        )
    });

    let init_flag = Rc::clone(&initialized);
    use_effect(move || {
        if init_flag.replace(true) {
            return;
        }
        init_workers(rayon_bridge, rayon_card, wasmworker_card);
    });

    let main_snapshot = main_card.read().clone();
    let rayon_snapshot = rayon_card.read().clone();
    let wasmworker_snapshot = wasmworker_card.read().clone();
    let gloo_snapshot = gloo_card.read().clone();

    let baseline_compute = main_snapshot
        .compute_record
        .as_ref()
        .map(|record| record.result);
    let baseline_elapsed_ms = main_snapshot
        .compute_record
        .as_ref()
        .map(|record| record.elapsed_ms);

    let workers_ready = rayon_snapshot.ready || wasmworker_snapshot.ready || gloo_snapshot.ready;
    let current_preset = *preset.read();
    let current_chunks = *chunk_count.read();
    let current_endpoint = *endpoint.read();
    let current_base_url = base_url.read().clone();

    let compute_request = current_preset.to_request(current_chunks);
    let httpbin_request = HttpbinRequest {
        base_url: current_base_url.clone(),
        endpoint: current_endpoint,
    };

    let main_compute_req = compute_request;
    let main_httpbin_req = httpbin_request.clone();
    let rayon_compute_req = compute_request;
    let rayon_httpbin_req = httpbin_request.clone();
    let ww_compute_req = compute_request;
    let ww_httpbin_req = httpbin_request.clone();
    let gloo_compute_req = compute_request;
    let gloo_httpbin_req = httpbin_request.clone();

    let all_compute_req = compute_request;
    let all_httpbin_req = httpbin_request.clone();
    let all_compute_tracker = peak_tracker.clone();
    let all_httpbin_tracker = peak_tracker.clone();

    let main_compute_tracker = peak_tracker.clone();
    let main_httpbin_tracker = peak_tracker.clone();
    let rayon_compute_tracker = peak_tracker.clone();
    let rayon_httpbin_tracker = peak_tracker.clone();
    let ww_compute_tracker = peak_tracker.clone();
    let ww_httpbin_tracker = peak_tracker.clone();
    let gloo_compute_tracker = peak_tracker.clone();
    let gloo_httpbin_tracker = peak_tracker.clone();

    let isolation_badge_class = if cross_origin_isolated {
        "badge badge-ok"
    } else {
        "badge badge-err"
    };
    let isolation_label = if cross_origin_isolated {
        "crossOriginIsolated: true (SharedArrayBuffer enabled)"
    } else {
        "crossOriginIsolated: false (SharedArrayBuffer unavailable)"
    };

    rsx! {
        main { class: "app-shell",
            header { class: "app-header",
                div {
                    h1 { class: "brand", "Dioxus WASM Parallelism Demo" }
                    p { class: "subtitle",
                        "Compare Main Thread vs wasm-bindgen-rayon, wasmworker, and gloo-worker"
                    }
                }
                div { class: "capability-bar",
                    span { class: "{isolation_badge_class}", "{isolation_label}" }
                    span { class: "badge badge-muted", "hardwareConcurrency: {hardware_concurrency}" }
                }
            }

            FrameMonitor {
                metrics: frame_metrics,
                peak_tracker: peak_tracker.clone(),
                click_count,
            }

            WorkloadControls {
                preset: current_preset,
                chunk_count: current_chunks,
                endpoint: current_endpoint,
                base_url: current_base_url,
                workers_ready,
                on_preset: move |next| preset.set(next),
                on_chunk_count: move |next| chunk_count.set(next),
                on_endpoint: move |next| endpoint.set(next),
                on_base_url: move |next| base_url.set(next),
                on_run_all_compute: move |_| {
                    if rayon_card.peek().ready {
                        spawn_rayon_compute(
                            rayon_bridge,
                            rayon_card,
                            all_compute_req,
                            all_compute_tracker.clone(),
                        );
                    }
                    if wasmworker_card.peek().ready {
                        spawn_wasmworker_compute(
                            wasmworker_card,
                            all_compute_req,
                            all_compute_tracker.clone(),
                        );
                    }
                    if gloo_card.peek().ready {
                        spawn_gloo_compute(
                            gloo_card,
                            all_compute_req,
                            all_compute_tracker.clone(),
                        );
                    }
                },
                on_run_all_httpbin: move |_| {
                    if rayon_card.peek().ready {
                        spawn_rayon_httpbin(
                            rayon_bridge,
                            rayon_card,
                            all_httpbin_req.clone(),
                            all_httpbin_tracker.clone(),
                        );
                    }
                    if wasmworker_card.peek().ready {
                        spawn_wasmworker_httpbin(
                            wasmworker_card,
                            all_httpbin_req.clone(),
                            all_httpbin_tracker.clone(),
                        );
                    }
                    if gloo_card.peek().ready {
                        spawn_gloo_httpbin(
                            gloo_card,
                            all_httpbin_req.clone(),
                            all_httpbin_tracker.clone(),
                        );
                    }
                },
            }

            section { class: "runners-grid",
                RunnerCard {
                    state: main_snapshot,
                    baseline_compute,
                    baseline_elapsed_ms,
                    on_run_compute: move |_| {
                        spawn_main_compute(main_card, main_compute_req, main_compute_tracker.clone());
                    },
                    on_run_httpbin: move |_| {
                        spawn_main_httpbin(
                            main_card,
                            main_httpbin_req.clone(),
                            main_httpbin_tracker.clone(),
                        );
                    },
                }
                RunnerCard {
                    state: rayon_snapshot,
                    baseline_compute,
                    baseline_elapsed_ms,
                    on_run_compute: move |_| {
                        spawn_rayon_compute(
                            rayon_bridge,
                            rayon_card,
                            rayon_compute_req,
                            rayon_compute_tracker.clone(),
                        );
                    },
                    on_run_httpbin: move |_| {
                        spawn_rayon_httpbin(
                            rayon_bridge,
                            rayon_card,
                            rayon_httpbin_req.clone(),
                            rayon_httpbin_tracker.clone(),
                        );
                    },
                }
                RunnerCard {
                    state: wasmworker_snapshot,
                    baseline_compute,
                    baseline_elapsed_ms,
                    on_run_compute: move |_| {
                        spawn_wasmworker_compute(
                            wasmworker_card,
                            ww_compute_req,
                            ww_compute_tracker.clone(),
                        );
                    },
                    on_run_httpbin: move |_| {
                        spawn_wasmworker_httpbin(
                            wasmworker_card,
                            ww_httpbin_req.clone(),
                            ww_httpbin_tracker.clone(),
                        );
                    },
                }
                RunnerCard {
                    state: gloo_snapshot,
                    baseline_compute,
                    baseline_elapsed_ms,
                    on_run_compute: move |_| {
                        spawn_gloo_compute(gloo_card, gloo_compute_req, gloo_compute_tracker.clone());
                    },
                    on_run_httpbin: move |_| {
                        spawn_gloo_httpbin(
                            gloo_card,
                            gloo_httpbin_req.clone(),
                            gloo_httpbin_tracker.clone(),
                        );
                    },
                }
            }
        }
    }
}

fn init_workers(
    mut rayon_bridge: Signal<Option<Rc<RayonBridge>>>,
    mut rayon_card: Signal<RunnerCardState>,
    mut wasmworker_card: Signal<RunnerCardState>,
) {
    spawn(async move {
        match wasmworker_runner::init_wasmworker_pool().await {
            Ok(count) => {
                let mut state = wasmworker_card.peek().clone();
                state.ready = true;
                state.ready_label = format!("Pool ready ({count} workers)");
                wasmworker_card.set(state);
            }
            Err(err) => {
                tracing::error!(%err, "failed to initialize wasmworker pool");
                let mut state = wasmworker_card.peek().clone();
                state.ready = false;
                state.ready_label = "Init failed".to_owned();
                state.compute_status = TaskStatus::Error(err.to_string());
                wasmworker_card.set(state);
            }
        }
    });

    match RayonBridge::connect() {
        Ok((bridge, ready_rx)) => {
            rayon_bridge.set(Some(Rc::new(bridge)));
            spawn(async move {
                let outcome = ready_rx.await;
                let mut state = rayon_card.peek().clone();
                match outcome {
                    Ok(Ok(threads)) => {
                        state.ready = true;
                        state.ready_label = format!("Pool ready ({threads} threads)");
                    }
                    Ok(Err(err)) => {
                        state.ready = false;
                        state.ready_label = "SharedArrayBuffer unavailable".to_owned();
                        state.compute_status = TaskStatus::Error(err);
                    }
                    Err(_) => {
                        state.ready = false;
                        state.ready_label = "Init cancelled".to_owned();
                        state.compute_status =
                            TaskStatus::Error("rayon readiness channel closed".to_owned());
                    }
                }
                rayon_card.set(state);
            });
        }
        Err(err) => {
            tracing::error!(%err, "failed to connect rayon coordinator");
            let mut state = rayon_card.peek().clone();
            state.ready = false;
            state.ready_label = "Spawn failed".to_owned();
            state.compute_status = TaskStatus::Error(err.to_string());
            rayon_card.set(state);
        }
    }
}

fn spawn_main_compute(
    card: Signal<RunnerCardState>,
    req: ComputeRequest,
    tracker: RunPeakTracker,
) {
    set_compute_status(card, TaskStatus::Running("Blocking UI thread...".to_owned()));
    spawn(async move {
        // Yield one frame so the browser paints "Running" before the synchronous freeze begins.
        timing::yield_next_frame().await;
        let run_id = tracker.begin();
        let outcome = main_thread_runner::run_compute_main_thread(&req);
        // Yield once after blocking so FrameMonitor observes the giant gap immediately.
        timing::yield_next_frame().await;
        let measured_peak = tracker.finish(run_id);

        match outcome {
            Ok((result, elapsed_ms)) => {
                let peak_frame_gap_ms = measured_peak.max(elapsed_ms);
                set_compute_record(
                    card,
                    ComputeRunRecord {
                        result,
                        elapsed_ms,
                        peak_frame_gap_ms,
                    },
                );
            }
            Err(err) => set_compute_status(card, TaskStatus::Error(err.to_string())),
        }
    });
}

fn spawn_main_httpbin(
    card: Signal<RunnerCardState>,
    req: HttpbinRequest,
    tracker: RunPeakTracker,
) {
    set_httpbin_status(card, TaskStatus::Running("Fetching on main thread...".to_owned()));
    spawn(async move {
        let run_id = tracker.begin();
        let outcome = main_thread_runner::run_httpbin_main_thread(&req).await;
        let peak_frame_gap_ms = tracker.finish(run_id);
        apply_httpbin_outcome(card, outcome, peak_frame_gap_ms);
    });
}

fn spawn_rayon_compute(
    rayon_bridge: Signal<Option<Rc<RayonBridge>>>,
    card: Signal<RunnerCardState>,
    req: ComputeRequest,
    tracker: RunPeakTracker,
) {
    let Some(bridge) = rayon_bridge.peek().clone() else {
        set_compute_status(
            card,
            TaskStatus::Error("rayon coordinator is not connected".to_owned()),
        );
        return;
    };
    set_compute_status(card, TaskStatus::Running("Running on Rayon pool...".to_owned()));
    spawn(async move {
        let run_id = tracker.begin();
        let outcome = bridge.compute(&req).await;
        let peak_frame_gap_ms = tracker.finish(run_id);
        apply_compute_outcome(card, outcome, peak_frame_gap_ms);
    });
}

fn spawn_rayon_httpbin(
    rayon_bridge: Signal<Option<Rc<RayonBridge>>>,
    card: Signal<RunnerCardState>,
    req: HttpbinRequest,
    tracker: RunPeakTracker,
) {
    let Some(bridge) = rayon_bridge.peek().clone() else {
        set_httpbin_status(
            card,
            TaskStatus::Error("rayon coordinator is not connected".to_owned()),
        );
        return;
    };
    set_httpbin_status(card, TaskStatus::Running("Fetching via Rayon worker...".to_owned()));
    spawn(async move {
        let run_id = tracker.begin();
        let outcome = bridge.fetch_httpbin(&req).await;
        let peak_frame_gap_ms = tracker.finish(run_id);
        apply_httpbin_outcome(card, outcome, peak_frame_gap_ms);
    });
}

fn spawn_wasmworker_compute(
    card: Signal<RunnerCardState>,
    req: ComputeRequest,
    tracker: RunPeakTracker,
) {
    set_compute_status(
        card,
        TaskStatus::Running("Running chunks on wasmworker pool...".to_owned()),
    );
    spawn(async move {
        let run_id = tracker.begin();
        let outcome = wasmworker_runner::run_compute_wasmworker(&req).await;
        let peak_frame_gap_ms = tracker.finish(run_id);
        apply_compute_outcome(card, outcome, peak_frame_gap_ms);
    });
}

fn spawn_wasmworker_httpbin(
    card: Signal<RunnerCardState>,
    req: HttpbinRequest,
    tracker: RunPeakTracker,
) {
    set_httpbin_status(card, TaskStatus::Running("Starting channel task...".to_owned()));
    spawn(async move {
        let run_id = tracker.begin();
        let outcome = wasmworker_runner::run_httpbin_wasmworker(&req, |status| {
            set_httpbin_status(card, TaskStatus::Running(status));
        })
        .await;
        let peak_frame_gap_ms = tracker.finish(run_id);
        apply_httpbin_outcome(card, outcome, peak_frame_gap_ms);
    });
}

fn spawn_gloo_compute(
    card: Signal<RunnerCardState>,
    req: ComputeRequest,
    tracker: RunPeakTracker,
) {
    set_compute_status(card, TaskStatus::Running("Running in gloo-worker...".to_owned()));
    spawn(async move {
        let run_id = tracker.begin();
        let outcome = gloo_runner::run_compute_gloo(&req).await;
        let peak_frame_gap_ms = tracker.finish(run_id);
        apply_compute_outcome(card, outcome, peak_frame_gap_ms);
    });
}

fn spawn_gloo_httpbin(
    card: Signal<RunnerCardState>,
    req: HttpbinRequest,
    tracker: RunPeakTracker,
) {
    set_httpbin_status(card, TaskStatus::Running("Fetching in gloo-worker...".to_owned()));
    spawn(async move {
        let run_id = tracker.begin();
        let outcome = gloo_runner::run_httpbin_gloo(&req).await;
        let peak_frame_gap_ms = tracker.finish(run_id);
        apply_httpbin_outcome(card, outcome, peak_frame_gap_ms);
    });
}

fn apply_compute_outcome(
    card: Signal<RunnerCardState>,
    outcome: Result<(ComputeResult, f64), AppError>,
    peak_frame_gap_ms: f64,
) {
    match outcome {
        Ok((result, elapsed_ms)) => set_compute_record(
            card,
            ComputeRunRecord {
                result,
                elapsed_ms,
                peak_frame_gap_ms,
            },
        ),
        Err(err) => set_compute_status(card, TaskStatus::Error(err.to_string())),
    }
}

fn apply_httpbin_outcome(
    card: Signal<RunnerCardState>,
    outcome: Result<(HttpbinResult, f64), AppError>,
    peak_frame_gap_ms: f64,
) {
    match outcome {
        Ok((result, elapsed_ms)) => set_httpbin_record(
            card,
            HttpbinRunRecord {
                result,
                elapsed_ms,
                peak_frame_gap_ms,
            },
        ),
        Err(err) => set_httpbin_status(card, TaskStatus::Error(err.to_string())),
    }
}

fn set_compute_status(mut card: Signal<RunnerCardState>, status: TaskStatus) {
    let mut state = card.peek().clone();
    state.compute_status = status;
    card.set(state);
}

fn set_compute_record(mut card: Signal<RunnerCardState>, record: ComputeRunRecord) {
    let mut state = card.peek().clone();
    state.compute_status = TaskStatus::Done;
    state.compute_record = Some(record);
    card.set(state);
}

fn set_httpbin_status(mut card: Signal<RunnerCardState>, status: TaskStatus) {
    let mut state = card.peek().clone();
    state.httpbin_status = status;
    card.set(state);
}

fn set_httpbin_record(mut card: Signal<RunnerCardState>, record: HttpbinRunRecord) {
    let mut state = card.peek().clone();
    state.httpbin_status = TaskStatus::Done;
    state.httpbin_record = Some(record);
    card.set(state);
}

fn detect_cross_origin_isolated() -> bool {
    let Some(window) = web_sys::window() else {
        return false;
    };
    Reflect::get(&window, &JsValue::from_str("crossOriginIsolated"))
        .ok()
        .and_then(|value| value.as_bool())
        .unwrap_or(false)
}

fn detect_hardware_concurrency() -> usize {
    web_sys::window()
        .map(|window| window.navigator().hardware_concurrency())
        .filter(|count| count.is_finite() && *count >= 1.0)
        .map_or(1, |count| count as usize)
}
