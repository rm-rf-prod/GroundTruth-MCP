//! `src/services/search/fetch-topic.ts`: fetching candidate pages for a query and keeping the ones with real content.

use super::absorb::absorb_by;
use super::engines::web_search;
use crate::hosts::Hosts;
use crate::util::{hostname, js_len, relevant_text};
use gt_core::s16::{self, u};
use gt_docs::deep_fetch_pages::{PAGE_GRACE_MS, settle_with_grace};
use gt_net::cache::doc_cache;
use gt_net::constants::cache_ttls;
use gt_net::content_guards::is_error_page;
use gt_net::http::markdown::fetch_as_markdown_race;
use gt_net::http::request::hash_content;
use gt_utils::evidence_gate::check_evidence;
use gt_utils::port::substantive_tokens;
use std::collections::HashSet;

/// `SearchSource`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchSource {
    pub source: String,
    pub url: String,
    pub content: String,
}

fn substantive_count(query: &str) -> Result<usize, String> {
    Ok(substantive_tokens(query.to_owned())?.len())
}

/// `fetchTopicContent`: the query-relevant text of a page; empty when the page has none. The error is a matcher
/// failure the original throws. Only evidence-checked text is cached, under a key that hashes the FULL query.
pub async fn fetch_topic_content(url: &str, query: &str, tokens: f64, min_ratio: f64) -> Result<String, String> {
    let cache_key = format!("search:{url}:{}", hash_content(query));
    let text = match doc_cache().get(&cache_key) {
        Some(cached) => cached,
        None => {
            // fetchAsMarkdownRace tries direct HTML extraction first, Jina as the fallback.
            let Some(raw) = fetch_as_markdown_race(url).await else {
                return Ok(String::new());
            };
            if js_len(&raw) < 200 || is_error_page(&raw) {
                return Ok(String::new());
            }
            let text = relevant_text(&raw, query, tokens)?;
            // Evidence gate: pages whose extracted text never mentions a query term (soft-404s, search shells,
            // off-topic landing pages) are dropped. Specific queries (3+ substantive tokens) demand the full bar.
            let check = check_evidence(&text, query)?;
            let failed = if substantive_count(query)? >= 3 { !check.ok } else { check.match_ratio == 0.0 };
            if failed {
                return Ok(String::new());
            }
            let text = s16::string(&text);
            doc_cache().set_ttl(&cache_key, text.clone(), cache_ttls::SEARCH_RESULT);
            text
        }
    };
    // Callers raise the bar for secondary sources.
    if min_ratio > 0.0 && substantive_count(query)? >= 3 && check_evidence(&u(&text), query)?.match_ratio < min_ratio {
        return Ok(String::new());
    }
    Ok(text)
}

/// `absorb`: push every candidate not already collected, stopping at `limit` sources.
pub fn absorb(fetched: Vec<SearchSource>, results: &mut Vec<SearchSource>, limit: usize) {
    // INFALLIBLE: comparing the urls of typed sources cannot fail.
    let _ = absorb_by(fetched, results, limit as f64, |a, b| Ok(a.url == b.url));
}

/// A fetched page, or nothing when it has no real content (the original throws "no content", which the grace wait drops).
async fn page(source: String, url: String, query: &str, tokens: f64, min_ratio: f64) -> Option<SearchSource> {
    let content = fetch_topic_content(&url, query, tokens, min_ratio).await.ok()?;
    (js_len(&content) > 200).then_some(SearchSource { source, url, content })
}

/// `fetchAll`: a batch of candidate URLs in parallel, keeping only pages with real content. Stops waiting
/// PAGE_GRACE_MS after the first page lands.
pub async fn fetch_all(candidates: &[(String, String)], query: &str, tokens: f64, min_ratio: f64) -> Vec<SearchSource> {
    let pages = candidates.iter().map(|(url, source)| page(source.clone(), url.clone(), query, tokens, min_ratio)).collect();
    settle_with_grace(pages, PAGE_GRACE_MS).await
}

/// `addWebSearchSources`: the web-search fallback shared by step 5 and the evidence-driven escalation. Search, skip URLs
/// already collected, fetch candidates in parallel, append every page with real content until `max_results`.
pub async fn add_web_search_sources(
    hosts: &Hosts,
    query: &str,
    results: &mut Vec<SearchSource>,
    per_source_tokens: f64,
    max_urls: usize,
    max_results: usize,
) {
    let search_urls = web_search(hosts, query).await;
    let known: HashSet<String> = results.iter().map(|r| r.url.clone()).collect();
    let pages = search_urls
        .into_iter()
        .filter(|u| !known.contains(u))
        .take(max_urls)
        .map(|url| page(hostname(&url).unwrap_or_else(|| url.clone()), url.clone(), query, per_source_tokens, 0.0))
        .collect();
    for source in settle_with_grace(pages, PAGE_GRACE_MS).await {
        if results.len() < max_results {
            results.push(source);
        }
    }
}
