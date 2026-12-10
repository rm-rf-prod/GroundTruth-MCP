//! Documentation fetching of the GroundTruth Rust port: GitHub, packages, sitemap, llms.txt, deep fetch and MDN
//! compat data, one module per TypeScript file of `src/services/`.
//!
//! With the default `utils` feature the network functions that convert HTML or sanitize cached text are built in;
//! without it (`default-features = false`) only the pure functions remain, which is what a napi unit shell links.

#![forbid(unsafe_code)]

pub mod content_guards;
pub mod deep_fetch;
pub mod deep_fetch_pages;
pub mod fetcher;
pub mod github_url;
pub mod hosts;
pub mod js_uri;
pub mod links;
pub mod llms_index;
pub mod llms_probe;
pub mod mdn_bcd;
pub mod task;
pub mod topic_tokens;
pub mod url_join;

#[cfg(feature = "utils")]
pub mod doc_fetch;
#[cfg(feature = "utils")]
pub mod doc_fetch_cache;
#[cfg(feature = "utils")]
pub mod doc_fetch_sources;
#[cfg(feature = "utils")]
pub mod github;
#[cfg(feature = "utils")]
pub mod packages;
pub mod sitemap;
#[cfg(feature = "test-support")]
pub mod testkit;
