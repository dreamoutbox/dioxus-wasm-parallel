use serde::{Deserialize, Serialize};

/// Execution backend displayed as one comparison card in the dashboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RunnerKind {
    MainThread,
    Rayon,
    WasmWorker,
    GlooWorker,
}

impl RunnerKind {
    /// All backends in display order.
    pub const ALL: [Self; 4] = [
        Self::MainThread,
        Self::Rayon,
        Self::WasmWorker,
        Self::GlooWorker,
    ];

    /// Worker-backed runners only (excludes the main-thread baseline).
    pub const WORKERS: [Self; 3] = [Self::Rayon, Self::WasmWorker, Self::GlooWorker];

    /// Human-readable title for the card header.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::MainThread => "Main Thread",
            Self::Rayon => "wasm-bindgen-rayon",
            Self::WasmWorker => "wasmworker",
            Self::GlooWorker => "gloo-worker",
        }
    }

    /// Short description of how this runner executes tasks.
    #[must_use]
    pub const fn subtitle(self) -> &'static str {
        match self {
            Self::MainThread => "Baseline UI thread (freezes on CPU work)",
            Self::Rayon => "Coordinator worker + SharedArrayBuffer pool",
            Self::WasmWorker => "Managed WebWorker pool + bidirectional channel",
            Self::GlooWorker => "Dedicated #[oneshot] worker binary",
        }
    }

    /// Whether this backend requires `SharedArrayBuffer` (COOP/COEP headers).
    #[must_use]
    pub const fn requires_sab(self) -> bool {
        matches!(self, Self::Rayon)
    }

    /// Whether compute chunks are executed across multiple worker threads.
    #[must_use]
    pub const fn supports_multicore(self) -> bool {
        matches!(self, Self::Rayon | Self::WasmWorker)
    }

    /// Concise transport/codec summary shown as a badge.
    #[must_use]
    pub const fn transport_label(self) -> &'static str {
        match self {
            Self::MainThread => "Direct call",
            Self::Rayon => "SharedArrayBuffer + JSON RPC",
            Self::WasmWorker => "postMessage (postcard)",
            Self::GlooWorker => "postMessage (postcard)",
        }
    }
}
