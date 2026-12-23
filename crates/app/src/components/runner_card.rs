use dioxus::prelude::Element;
use dioxus::prelude::EventHandler;
use dioxus::prelude::Props;
use dioxus::prelude::component;
use dioxus::prelude::dioxus_core;
use dioxus::prelude::dioxus_elements;
#[cfg(debug_assertions)]
use dioxus::prelude::dioxus_signals;
use dioxus::prelude::rsx;
use shared::RunnerKind;
use shared::compute::ComputeResult;

use crate::state::ComputeRunRecord;
use crate::state::HttpbinRunRecord;
use crate::state::RunnerCardState;
use crate::state::TaskStatus;

const FREEZE_THRESHOLD_MS: f64 = 100.0;

/// Displays backend capabilities, action triggers, status, and benchmark results for one runner.
#[component]
pub fn RunnerCard(
    state: RunnerCardState,
    baseline_compute: Option<ComputeResult>,
    baseline_elapsed_ms: Option<f64>,
    on_run_compute: EventHandler<()>,
    on_run_httpbin: EventHandler<()>,
) -> Element {
    let kind = state.kind;
    let is_running = state.is_running();
    let has_error = state.has_error();
    let card_class = build_card_class(is_running, has_error);
    let ready_badge_class = if state.ready {
        "badge badge-ok"
    } else {
        "badge badge-warn"
    };
    let sab_badge_class = if kind.requires_sab() {
        "badge badge-warn"
    } else {
        "badge badge-ok"
    };
    let sab_label = if kind.requires_sab() {
        "SharedArrayBuffer required"
    } else {
        "No SharedArrayBuffer"
    };
    let core_badge_class = if kind.supports_multicore() {
        "badge badge-ok"
    } else {
        "badge badge-muted"
    };
    let core_label = if kind.supports_multicore() {
        "Multi-core"
    } else if kind == RunnerKind::MainThread {
        "UI thread"
    } else {
        "Single worker"
    };
    let compute_btn_class = if kind == RunnerKind::MainThread {
        "btn btn-danger"
    } else {
        "btn btn-primary"
    };
    let compute_disabled = !state.ready || matches!(state.compute_status, TaskStatus::Running(_));
    let httpbin_disabled = !state.ready || matches!(state.httpbin_status, TaskStatus::Running(_));

    rsx! {
        article { class: "{card_class}",
            header { class: "runner-header",
                div {
                    h2 { class: "runner-title", "{kind.title()}" }
                    p { class: "runner-subtitle", "{kind.subtitle()}" }
                }
                span { class: "{ready_badge_class}", "{state.ready_label}" }
            }

            div { class: "runner-traits",
                span { class: "{sab_badge_class}", "{sab_label}" }
                span { class: "{core_badge_class}", "{core_label}" }
                span { class: "badge badge-muted", "{kind.transport_label()}" }
            }

            div { class: "runner-actions",
                button {
                    class: "{compute_btn_class}",
                    disabled: compute_disabled,
                    onclick: move |_| on_run_compute.call(()),
                    if kind == RunnerKind::MainThread {
                        "Run Compute (Blocks UI)"
                    } else {
                        "Run Compute"
                    }
                }
                button {
                    class: "btn btn-secondary",
                    disabled: httpbin_disabled,
                    onclick: move |_| on_run_httpbin.call(()),
                    "Fetch Httpbin"
                }
            }

            div { class: "runner-status",
                span { class: "{status_badge_class(&state.compute_status)}",
                    "Compute: {status_text(&state.compute_status)}"
                }
                span { class: "{status_badge_class(&state.httpbin_status)}",
                    "Httpbin: {status_text(&state.httpbin_status)}"
                }
            }

            if let TaskStatus::Error(message) = &state.compute_status {
                div { class: "error-box", "Compute error: {message}" }
            }

            if let Some(record) = &state.compute_record {
                {render_compute_section(kind, record, baseline_compute, baseline_elapsed_ms)}
            }

            if let TaskStatus::Error(message) = &state.httpbin_status {
                div { class: "error-box", "Httpbin error: {message}" }
            }

            if let Some(record) = &state.httpbin_record {
                {render_httpbin_section(record)}
            }
        }
    }
}

fn render_compute_section(
    kind: RunnerKind,
    record: &ComputeRunRecord,
    baseline_compute: Option<ComputeResult>,
    baseline_elapsed_ms: Option<f64>,
) -> Element {
    let result = record.result;
    let speedup = compute_speedup(kind, result.upper_bound, record.elapsed_ms, baseline_compute, baseline_elapsed_ms);
    let match_status = verify_against_baseline(kind, &result, baseline_compute);
    let frozen = record.peak_frame_gap_ms > FREEZE_THRESHOLD_MS;

    rsx! {
        div { class: "result-section",
            h3 { class: "result-title",
                span { "Compute Result (<= {result.upper_bound})" }
                if let Some(ratio) = speedup {
                    span { class: "speedup-badge", "{ratio:.2}x vs Main" }
                }
            }
            div { class: "result-kv",
                span { "Primes: {result.prime_count}" }
                span { "Elapsed: {record.elapsed_ms:.1} ms" }
            }
            div { class: "result-kv",
                span { "Checksum: 0x{result.checksum:016x}" }
                span { "Chunks: {result.chunk_count}" }
            }
            div { class: "result-kv",
                if frozen {
                    span { class: "freeze-badge", "Peak gap: {record.peak_frame_gap_ms:.1} ms (freeze)" }
                } else {
                    span { class: "badge badge-ok", "Peak gap: {record.peak_frame_gap_ms:.1} ms" }
                }
                if let Some((badge_class, label)) = match_status {
                    span { class: "{badge_class}", "{label}" }
                }
            }
        }
    }
}

fn render_httpbin_section(record: &HttpbinRunRecord) -> Element {
    let result = &record.result;
    let origin = result.origin.as_deref().unwrap_or("n/a");
    let frozen = record.peak_frame_gap_ms > FREEZE_THRESHOLD_MS;

    rsx! {
        div { class: "result-section",
            h3 { class: "result-title",
                span { "Httpbin Result" }
                span { class: "badge badge-muted", "HTTP {result.status}" }
            }
            div { class: "result-kv",
                span { "Elapsed: {record.elapsed_ms:.1} ms" }
                span { "Body: {result.body_bytes} bytes" }
            }
            div { class: "result-kv",
                span { "Origin: {origin}" }
                span { "FNV-1a: 0x{result.fnv1a_checksum:016x}" }
            }
            div { class: "result-kv",
                if frozen {
                    span { class: "freeze-badge", "Peak gap: {record.peak_frame_gap_ms:.1} ms (freeze)" }
                } else {
                    span { class: "badge badge-ok", "Peak gap: {record.peak_frame_gap_ms:.1} ms" }
                }
            }
            pre { class: "preview-box", "{result.preview}" }
        }
    }
}

fn build_card_class(is_running: bool, has_error: bool) -> &'static str {
    if is_running {
        "runner-card is-running"
    } else if has_error {
        "runner-card is-error"
    } else {
        "runner-card"
    }
}

fn status_badge_class(status: &TaskStatus) -> &'static str {
    match status {
        TaskStatus::Idle => "badge badge-muted",
        TaskStatus::Running(_) => "badge badge-warn",
        TaskStatus::Done => "badge badge-ok",
        TaskStatus::Error(_) => "badge badge-err",
    }
}

fn status_text(status: &TaskStatus) -> &str {
    match status {
        TaskStatus::Idle => "Idle",
        TaskStatus::Running(message) => message.as_str(),
        TaskStatus::Done => "Done",
        TaskStatus::Error(_) => "Error",
    }
}

fn compute_speedup(
    kind: RunnerKind,
    upper_bound: u64,
    elapsed_ms: f64,
    baseline_compute: Option<ComputeResult>,
    baseline_elapsed_ms: Option<f64>,
) -> Option<f64> {
    if kind == RunnerKind::MainThread || elapsed_ms <= 0.0 {
        return None;
    }
    let baseline = baseline_compute?;
    let base_elapsed = baseline_elapsed_ms?;
    if baseline.upper_bound != upper_bound || base_elapsed <= 0.0 {
        return None;
    }
    Some(base_elapsed / elapsed_ms)
}

fn verify_against_baseline(
    kind: RunnerKind,
    result: &ComputeResult,
    baseline_compute: Option<ComputeResult>,
) -> Option<(&'static str, &'static str)> {
    if kind == RunnerKind::MainThread {
        return Some(("badge badge-muted", "Baseline"));
    }
    let baseline = baseline_compute?;
    if baseline.upper_bound != result.upper_bound {
        return None;
    }
    if baseline.prime_count == result.prime_count && baseline.checksum == result.checksum {
        Some(("badge badge-ok", "Matches Main"))
    } else {
        Some(("badge badge-err", "Checksum mismatch"))
    }
}
