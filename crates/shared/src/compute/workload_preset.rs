use serde::{Deserialize, Serialize};

use crate::compute::ComputeRequest;

/// Pre-configured compute intensity levels selectable in the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WorkloadPreset {
    Light,
    Medium,
    Heavy,
    Extreme,
}

impl WorkloadPreset {
    /// All presets ordered from fastest to heaviest.
    pub const ALL: [Self; 4] = [Self::Light, Self::Medium, Self::Heavy, Self::Extreme];

    /// Short label for selector buttons.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Light => "Light",
            Self::Medium => "Medium",
            Self::Heavy => "Heavy",
            Self::Extreme => "Extreme",
        }
    }

    /// Inclusive upper bound for prime counting.
    #[must_use]
    pub const fn upper_bound(self) -> u64 {
        match self {
            Self::Light => 250_000,
            Self::Medium => 900_000,
            Self::Heavy => 1_800_000,
            Self::Extreme => 3_200_000,
        }
    }

    /// Concise description displayed beneath the selector.
    #[must_use]
    pub const fn description(self) -> &'static str {
        match self {
            Self::Light => "Primes <= 250k (quick check)",
            Self::Medium => "Primes <= 900k (clear freeze on main thread)",
            Self::Heavy => "Primes <= 1.8M (multi-second freeze on main thread)",
            Self::Extreme => "Primes <= 3.2M (stress test)",
        }
    }

    /// Builds a [`ComputeRequest`] using the provided chunk count.
    #[must_use]
    pub const fn to_request(self, chunk_count: u32) -> ComputeRequest {
        ComputeRequest {
            upper_bound: self.upper_bound(),
            chunk_count,
        }
    }
}
