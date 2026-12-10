//! `src/services/search/engines.ts`: the search engines behind gt_search. Every failure is an empty answer, never an error.

use super::remember::remembered;
use super::url_rank::{extract_ddg_urls, extract_urls_from_html, score_doc_url};
use crate::hosts::Hosts;
use crate::util::{js_string, truthy};
use gt_core::js::sort;
use gt_docs::js_uri::encode_uri_component;
use gt_net::constants::cache_ttls;
use gt_net::http::body::discard_body;
use gt_net::http::request::{fetch_with_timeout, hash_content};
use serde::{Deserialize, Serialize};
use serde_json::Value;

const BROWSER_UA: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36";

/// A page the MDN search lists.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MdnHit {
    pub url: String,
    pub title: String,
}

/// `searchMDN`: repeats of a query reuse the URL list.
pub async fn search_mdn(hosts: &Hosts, query: &str) -> Vec<MdnHit> {
    let key = format!("mdn-search:{}", hash_content(query));
    remembered(&key, cache_ttls::WEB_SEARCH, || mdn_search(hosts, query)).await
}

/// `webSearch`: repeats of a query reuse the URL list.
pub async fn web_search(hosts: &Hosts, query: &str) -> Vec<String> {
    let key = format!("web-search:{}", hash_content(query));
    remembered(&key, cache_ttls::WEB_SEARCH, || multi_engine_search(hosts, query)).await
}

/// A JSON answer of a free API: `None` for a failed request, a non-ok status or a body that is not JSON.
async fn get_json(url: &str) -> Option<Value> {
    let mut res = fetch_with_timeout(url, 8000.0, &[]).await.ok()?;
    if !res.ok() {
        discard_body(&mut res);
        return None;
    }
    res.json().await.ok()
}

/// `d.field` of an element the original reads: a null element throws there, which every caller catches.
fn field<'a>(item: &'a Value, name: &str) -> Option<&'a Value> {
    item.get(name)
}

/// `mdnSearch`: MDN Web Docs through its free JSON API, doc page URLs by relevance.
async fn mdn_search(hosts: &Hosts, query: &str) -> Vec<MdnHit> {
    let url = format!("{}/api/v1/search?q={}&locale=en-US&size=10", hosts.mdn, encode_uri_component(query));
    let Some(data) = get_json(&url).await else {
        return Vec::new();
    };
    let Some(documents) = data.get("documents").and_then(Value::as_array) else {
        return Vec::new();
    };
    if documents.iter().any(Value::is_null) {
        return Vec::new();
    }
    documents
        .iter()
        .filter_map(|d| {
            let (path, title) = (field(d, "mdn_url")?, field(d, "title")?);
            (truthy(path) && truthy(title)).then(|| MdnHit { url: format!("{}{}", hosts.mdn, js_string(path)), title: js_string(title) })
        })
        .collect()
}

/// `searchDDGInstant`: the DuckDuckGo Instant Answer API, structured results without HTML scraping.
pub async fn search_ddg_instant(hosts: &Hosts, query: &str) -> Vec<String> {
    let url = format!("{}/?q={}&format=json&no_html=1&skip_disambig=1", hosts.ddg_api, encode_uri_component(query));
    let Some(data) = get_json(&url).await else {
        return Vec::new();
    };
    if data.is_null() {
        return Vec::new();
    }
    let first_three = |name: &str| -> Vec<Value> {
        data.get(name).and_then(Value::as_array).map(|a| a.iter().take(3).cloned().collect()).unwrap_or_default()
    };
    let (results, related) = (first_three("Results"), first_three("RelatedTopics"));
    if results.iter().chain(&related).any(Value::is_null) {
        return Vec::new();
    }
    let mut urls = Vec::new();
    if let Some(abstract_url) = data.get("AbstractURL").filter(|v| truthy(v)) {
        urls.push(js_string(abstract_url));
    }
    for item in results.iter().chain(&related) {
        if let Some(first) = field(item, "FirstURL").filter(|v| truthy(v)) {
            urls.push(js_string(first));
        }
    }
    urls
}

/// `searchSearXNG`: public SearXNG instances with a JSON API, rotated; community-run, so expect failures.
async fn search_searxng(hosts: &Hosts, query: &str) -> Vec<String> {
    for instance in &hosts.searxng {
        let url = format!("{instance}/search?q={}&format=json&categories=general&language=en", encode_uri_component(query));
        let Some(data) = get_json(&url).await else {
            continue;
        };
        let Some(results) = data.get("results").and_then(Value::as_array).filter(|r| !r.is_empty()) else {
            continue;
        };
        if results.iter().any(Value::is_null) {
            continue;
        }
        return results
            .iter()
            .filter_map(|r| r.get("url").and_then(Value::as_str))
            .filter(|u| u.starts_with("http"))
            .take(8)
            .map(str::to_string)
            .collect();
    }
    Vec::new()
}

/// A search engine's HTML result page; `None` when the request failed or answered non-ok (the body is discarded).
async fn fetch_html(url: &str) -> Option<String> {
    let mut res = fetch_with_timeout(url, 10_000.0, &[("Accept", "text/html"), ("User-Agent", BROWSER_UA)]).await.ok()?;
    if res.ok() {
        return res.text().await.ok();
    }
    discard_body(&mut res);
    None
}

/// The URLs by score for `query`, best first (a stable sort, as `.sort((a, b) => b.score - a.score)`).
fn ranked(urls: Vec<String>, query: &str) -> Vec<String> {
    let mut scored: Vec<(String, f64)> = urls
        .into_iter()
        .map(|u| {
            let s = score_doc_url(&u, query);
            (u, s)
        })
        .collect();
    sort(&mut scored, |a, b| b.1 - a.1);
    scored.into_iter().map(|(u, _)| u).collect()
}

/// `multiEngineSearch`: DuckDuckGo HTML, DuckDuckGo Lite, SearXNG, Mojeek, in that order, the first engine with
/// URLs answers. Bing and Brave are excluded on purpose (a challenge page, and client-side rendering).
async fn multi_engine_search(hosts: &Hosts, query: &str) -> Vec<String> {
    let search_query = format!("{query} official docs documentation guide reference");
    let encoded = encode_uri_component(&search_query);
    if let Some(html) = fetch_html(&format!("{}/html/?q={encoded}", hosts.ddg_html)).await {
        let urls = extract_ddg_urls(&html);
        if !urls.is_empty() {
            return ranked(urls, query);
        }
        let legacy = extract_urls_from_html(&html);
        if !legacy.is_empty() {
            return legacy;
        }
    }
    if let Some(html) = fetch_html(&format!("{}/lite/?q={encoded}", hosts.ddg_lite)).await {
        let urls = extract_ddg_urls(&html);
        if !urls.is_empty() {
            return ranked(urls, query);
        }
    }
    let searx = search_searxng(hosts, &search_query).await;
    if !searx.is_empty() {
        return ranked(searx, query);
    }
    if let Some(html) = fetch_html(&format!("{}/search?q={encoded}", hosts.mojeek)).await {
        // Mojeek uses direct hrefs, no redirect wrapping.
        let urls = extract_urls_from_html(&html);
        if !urls.is_empty() {
            return ranked(urls, query);
        }
    }
    Vec::new()
}
