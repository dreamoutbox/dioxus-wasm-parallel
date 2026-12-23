use dioxus::prelude::Element;
use dioxus::prelude::EventHandler;
use dioxus::prelude::FormEvent;
use dioxus::prelude::Props;
use dioxus::prelude::component;
use dioxus::prelude::dioxus_core;
use dioxus::prelude::dioxus_elements;
#[cfg(debug_assertions)]
use dioxus::prelude::dioxus_signals;
use dioxus::prelude::rsx;
use shared::compute::WorkloadPreset;
use shared::httpbin::HttpbinEndpoint;

const CHUNK_COUNTS: [u32; 4] = [8, 16, 32, 64];

/// Global workload configuration bar controlling compute intensity, chunking, and httpbin target.
#[component]
pub fn WorkloadControls(
    preset: WorkloadPreset,
    chunk_count: u32,
    endpoint: HttpbinEndpoint,
    base_url: String,
    workers_ready: bool,
    on_preset: EventHandler<WorkloadPreset>,
    on_chunk_count: EventHandler<u32>,
    on_endpoint: EventHandler<HttpbinEndpoint>,
    on_base_url: EventHandler<String>,
    on_run_all_compute: EventHandler<()>,
    on_run_all_httpbin: EventHandler<()>,
) -> Element {
    let selected_endpoint_path = endpoint.path();

    rsx! {
        section { class: "controls-card",
            div { class: "controls-row",
                div { class: "control-group",
                    label { "Compute Workload Preset" }
                    div { class: "preset-group",
                        for preset_option in WorkloadPreset::ALL {
                            button {
                                key: "{preset_option.label()}",
                                class: if preset_option == preset {
                                    "btn btn-active"
                                } else {
                                    "btn btn-secondary"
                                },
                                onclick: move |_| on_preset.call(preset_option),
                                "{preset_option.label()}"
                            }
                        }
                    }
                    span { class: "runner-subtitle", "{preset.description()}" }
                }

                div { class: "control-group",
                    label { r#for: "chunk-count-select", "Chunks" }
                    select {
                        id: "chunk-count-select",
                        class: "select-input",
                        value: "{chunk_count}",
                        onchange: move |event: FormEvent| {
                            if let Ok(parsed) = event.value().parse::<u32>() {
                                on_chunk_count.call(parsed);
                            }
                        },
                        for count in CHUNK_COUNTS {
                            option {
                                key: "{count}",
                                value: "{count}",
                                selected: count == chunk_count,
                                "{count} chunks"
                            }
                        }
                    }
                }

                div { class: "control-group",
                    label { r#for: "endpoint-select", "Httpbin Endpoint" }
                    select {
                        id: "endpoint-select",
                        class: "select-input",
                        value: "{selected_endpoint_path}",
                        onchange: move |event: FormEvent| {
                            let value = event.value();
                            if let Some(matched) = HttpbinEndpoint::ALL
                                .into_iter()
                                .find(|candidate| candidate.path() == value)
                            {
                                on_endpoint.call(matched);
                            }
                        },
                        for endpoint_option in HttpbinEndpoint::ALL {
                            option {
                                key: "{endpoint_option.path()}",
                                value: "{endpoint_option.path()}",
                                selected: endpoint_option == endpoint,
                                "{endpoint_option.label()}"
                            }
                        }
                    }
                }

                div { class: "control-group",
                    label { r#for: "base-url-input", "Httpbin Base URL" }
                    input {
                        id: "base-url-input",
                        class: "input-text",
                        r#type: "text",
                        value: "{base_url}",
                        placeholder: "https://httpbin.org",
                        oninput: move |event: FormEvent| on_base_url.call(event.value()),
                    }
                }
            }

            div { class: "controls-row",
                button {
                    class: "btn btn-primary",
                    disabled: !workers_ready,
                    onclick: move |_| on_run_all_compute.call(()),
                    "Run All 3 Workers: Compute"
                }
                button {
                    class: "btn btn-secondary",
                    disabled: !workers_ready,
                    onclick: move |_| on_run_all_httpbin.call(()),
                    "Run All 3 Workers: Httpbin"
                }
            }
        }
    }
}
