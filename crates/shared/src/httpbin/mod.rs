//! Httpbin request/response types and pure summary helpers.

pub mod httpbin_endpoint;
pub mod httpbin_request;
pub mod httpbin_result;
pub mod httpbin_summary;

#[cfg(test)]
mod httpbin_summary_test;

pub use httpbin_endpoint::HttpbinEndpoint;
pub use httpbin_request::HttpbinRequest;
pub use httpbin_result::HttpbinResult;
