//! `src/services/fetcher.ts`: the public surface of the fetch layer. The implementation lives in focused modules;
//! this is the one import path every tool and test uses.

pub use crate::content_guards::*;
#[cfg(feature = "utils")]
pub use crate::doc_fetch::fetch_docs;
#[cfg(feature = "utils")]
pub use crate::github::{fetch_git_hub_content, fetch_git_hub_examples, fetch_git_hub_releases};
pub use crate::llms_index::{is_index_content, rank_index_links};
#[cfg(feature = "utils")]
pub use crate::packages::{fetch_dev_docs, fetch_npm_package, fetch_pypi_package};
pub use crate::sitemap::fetch_sitemap_urls;
pub use gt_net::http::body::{discard_body, read_body_capped, response_header};
pub use gt_net::http::direct::docsify_to_raw;
#[cfg(feature = "utils")]
pub use gt_net::http::jina::fetch_via_jina;
#[cfg(feature = "utils")]
pub use gt_net::http::markdown::{fetch_as_markdown, fetch_as_markdown_race};
pub use gt_net::http::negative_cache::clear_negative_cache;
pub use gt_net::http::request::{fetch_with_timeout, github_auth_headers, hash_content};
pub use gt_net::http::semaphore::fetch_semaphore;
pub use gt_net::http::ssrf::is_blocked_ip;
