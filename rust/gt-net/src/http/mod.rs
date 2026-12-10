//! `src/services/http/*`: the guarded HTTP client and everything built directly on it.

pub mod body;
pub mod cache_doc;
mod decode;
pub mod direct;
pub mod dispatcher;
pub mod headers;
mod hop;
#[cfg(feature = "utils")]
pub mod jina;
#[cfg(feature = "utils")]
pub mod markdown;
pub mod negative_cache;
pub mod request;
pub mod response;
pub mod semaphore;
pub mod single_flight;
pub mod swr;
pub mod try_fetch;

pub use crate::ssrf;
