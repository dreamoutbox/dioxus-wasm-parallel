use serde::{Deserialize, Serialize};

use crate::error::SharedError;
use crate::httpbin::HttpbinEndpoint;

/// Parameters for a single httpbin fetch request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HttpbinRequest {
    /// Base URL such as `https://httpbin.org`.
    pub base_url: String,
    /// Endpoint path to fetch.
    pub endpoint: HttpbinEndpoint,
}

impl HttpbinRequest {
    /// Default public httpbin base URL.
    pub const DEFAULT_BASE_URL: &'static str = "https://httpbin.org";

    /// Builds the full request URL after validating and normalizing `base_url`.
    pub fn full_url(&self) -> Result<String, SharedError> {
        let trimmed = self.base_url.trim().trim_end_matches('/');
        if trimmed.is_empty() {
            return Err(SharedError::EmptyBaseUrl);
        }
        Ok(format!("{trimmed}{}", self.endpoint.path()))
    }
}
