//! The Rust port of `src/services/search/`: wrappers over the logic in `gt-svc`. The network functions of that folder
//! (`collectSearchSources`, the engines, `fetchAll`, ...) are `js_only` here and ported in `gt-svc` with stub tests.

#![forbid(unsafe_code)]

use gt_svc::search::{absorb as absorbed, candidates, topic_match, url_rank};
use serde_json::{Value, json};

fn candidate_values(found: Vec<candidates::Candidate>) -> Vec<Value> {
    found
        .into_iter()
        .map(|c| json!({ "url": c.url, "name": c.name }))
        .collect()
}

/// Port of `buildDirectDocsUrls` (`src/services/search/candidates.ts:24`).
pub fn build_direct_docs_urls(query: String) -> Result<Vec<serde_json::Value>, String> {
    Ok(candidate_values(candidates::build_direct_docs_urls(&query)))
}

/// Port of `buildJinaFallbackUrls` (`src/services/search/candidates.ts:86`).
pub fn build_jina_fallback_urls(query: String) -> Result<Vec<serde_json::Value>, String> {
    Ok(candidate_values(candidates::build_jina_fallback_urls(
        &query,
    )))
}

/// Port of `absorb` (`src/services/search/fetch-topic.ts:54`).
///
/// The original changes `results` in place: this port takes it by `&mut` and must leave it as the original does. `record` keeps the arguments after each call and the output; `diff` compares both.
pub fn absorb(
    fetched: serde_json::Value,
    results: &mut serde_json::Value,
    limit: f64,
) -> Result<(), String> {
    absorbed::absorb_js(&fetched, results, limit)
}

/// Port of `findTopicUrls` (`src/services/search/topic-match.ts:23`).
pub fn find_topic_urls(query: String) -> Result<Vec<serde_json::Value>, String> {
    Ok(topic_match::find_topic_urls(&query)
        .into_iter()
        .map(
            |t| json!({ "patterns": t.patterns, "urls": t.urls, "name": t.name, "score": t.score }),
        )
        .collect())
}

/// Port of `extractHrefUrls` (`src/services/search/url-rank.ts:15`).
pub fn extract_href_urls(html: String) -> Result<Vec<String>, String> {
    Ok(url_rank::extract_href_urls(&html))
}

/// Port of `extractUrlsFromHtml` (`src/services/search/url-rank.ts:42`).
pub fn extract_urls_from_html(html: String) -> Result<Vec<String>, String> {
    Ok(url_rank::extract_urls_from_html(&html))
}

/// Port of `extractDDGUrls` (`src/services/search/url-rank.ts:83`).
pub fn extract_ddg_urls(html: String) -> Result<Vec<String>, String> {
    Ok(url_rank::extract_ddg_urls(&html))
}

/// Port of `isAuthoritativeUrl` (`src/services/search/url-rank.ts:104`).
pub fn is_authoritative_url(url: String) -> Result<bool, String> {
    Ok(url_rank::is_authoritative_url(&url))
}

/// Port of `scoreDocUrl` (`src/services/search/url-rank.ts:116`).
pub fn score_doc_url(url: String, query: String) -> Result<f64, String> {
    Ok(url_rank::score_doc_url(&url, &query))
}
