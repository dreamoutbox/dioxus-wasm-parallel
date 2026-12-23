use serde::{Deserialize, Serialize};

/// Supported endpoints exposed by httpbin-compatible servers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HttpbinEndpoint {
    Get,
    Delay1s,
    Delay2s,
    Uuid,
    Headers,
    Bytes64K,
}

impl HttpbinEndpoint {
    /// All endpoints in selector display order.
    pub const ALL: [Self; 6] = [
        Self::Get,
        Self::Delay1s,
        Self::Delay2s,
        Self::Uuid,
        Self::Headers,
        Self::Bytes64K,
    ];

    /// Relative URL path appended to the configured base URL.
    #[must_use]
    pub const fn path(self) -> &'static str {
        match self {
            Self::Get => "/get",
            Self::Delay1s => "/delay/1",
            Self::Delay2s => "/delay/2",
            Self::Uuid => "/uuid",
            Self::Headers => "/headers",
            Self::Bytes64K => "/bytes/65536",
        }
    }

    /// Label shown in dropdowns and badges.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Get => "/get (JSON echo)",
            Self::Delay1s => "/delay/1 (1s latency)",
            Self::Delay2s => "/delay/2 (2s latency)",
            Self::Uuid => "/uuid (random UUID)",
            Self::Headers => "/headers (request headers)",
            Self::Bytes64K => "/bytes/65536 (64 KiB binary)",
        }
    }
}
