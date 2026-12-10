//! `src/services/doc-fetch-cache.ts`: a docs result is cached as three entries under one key: the content, its
//! source type and the URL actually fetched (nested llms.txt, raw README), so a warm call reports the same
//! Source as the cold one.

use gt_net::cache::{disk_doc_cache, doc_cache};
use gt_net::http::request::{cache_doc, hash_content};
use gt_net::http::swr::read_cached;
use gt_net::logger::iso_now;
use gt_net::types::{FetchResult, SourceType};
use std::future::Future;

/// The wire name of a source type.
pub fn source_type_name(source_type: SourceType) -> &'static str {
    match source_type {
        SourceType::LlmsTxt => "llms-txt",
        SourceType::LlmsFullTxt => "llms-full-txt",
        SourceType::Jina => "jina",
        SourceType::GithubReadme => "github-readme",
        SourceType::Direct => "direct",
        SourceType::Npm => "npm",
        SourceType::DeepFetch => "deep-fetch",
    }
}

/// `stamp`: the result with its content hash and the time it was fetched.
pub fn stamp(result: FetchResult) -> FetchResult {
    FetchResult {
        content_hash: Some(hash_content(&result.content)),
        fetched_at: Some(iso_now()),
        ..result
    }
}

/// Cache hits must report the ORIGINAL fetch origin, not a hardcoded "llms-txt": quality scoring downstream
/// weights source types differently. A missing companion entry (pre-fix cache files) falls back to llms-txt.
fn as_source_type(raw: Option<&str>) -> SourceType {
    match raw {
        Some("llms-txt") | None => SourceType::LlmsTxt,
        Some("llms-full-txt") => SourceType::LlmsFullTxt,
        Some("jina") => SourceType::Jina,
        Some("direct") => SourceType::Direct,
        Some("github-readme") => SourceType::GithubReadme,
        Some(_) => SourceType::LlmsTxt,
    }
}

/// `cacheDocs`.
pub fn cache_docs(key: &str, result: FetchResult, ttl: f64) -> FetchResult {
    cache_doc(key, &result.content, ttl);
    for (suffix, value) in [
        (":sourceType", source_type_name(result.source_type)),
        (":url", result.url.as_str()),
    ] {
        let companion = format!("{key}{suffix}");
        doc_cache().set_ttl(&companion, value.to_string(), ttl);
        disk_doc_cache().set_detached(&companion, value.to_string(), ttl);
    }
    stamp(result)
}

/// Cached result under `key`, stale ones served at once while `refresh` replaces them in the background.
pub async fn read_docs<F, Fut>(key: &str, fallback_url: &str, refresh: F) -> Option<FetchResult>
where
    F: FnOnce() -> Fut + Send + 'static,
    Fut: Future + Send + 'static,
{
    let content = read_cached(key, refresh).await?;
    // The companions expire with the content, and the content's refresh rewrites them.
    let source_type = read_cached(&format!("{key}:sourceType"), || async {}).await;
    let url = read_cached(&format!("{key}:url"), || async {}).await;
    Some(stamp(FetchResult {
        content,
        url: url.unwrap_or_else(|| fallback_url.to_string()),
        source_type: as_source_type(source_type.as_deref()),
        content_hash: None,
        fetched_at: None,
    }))
}
