//! src/tools/examples.ts: the GitHub code search of gt_examples (the request, its failure reasons, the rendering).

use crate::examples::Params;
use crate::examples_render::{CodeSearch, render_code_search, truthy};
use gt_core::js::number_to_string;
use gt_core::s16;
use gt_docs::js_uri::encode_uri_component;
use gt_net::cache::{disk_doc_cache, doc_cache};
use gt_net::constants::GITHUB_API_URL;
use gt_net::http::body::discard_body;
use gt_net::http::cache_doc::github_auth_headers;
use gt_net::http::request::fetch_with_timeout;
use serde_json::Value;

const NETWORK_REASON: &str = "GitHub code search failed (network error).";

/// A rendered search, or why there is none (the caller turns that into the docs fallback).
#[derive(Clone)]
pub enum SearchOutcome {
    Response(Value),
    Reason {
        reason: String,
        empty_text: Option<String>,
    },
}

impl Default for SearchOutcome {
    fn default() -> Self {
        SearchOutcome::Reason {
            reason: NETWORK_REASON.to_owned(),
            empty_text: None,
        }
    }
}

/// The GitHub API to search and the headers that authenticate the call; the live one exists only with a token.
#[derive(Clone)]
pub struct Github {
    pub api: String,
    pub headers: Vec<(String, String)>,
}

impl Github {
    /// GitHub code search is authenticated-only: without a token the call is a guaranteed 401/403, so there is none.
    pub fn live() -> Option<Github> {
        let headers = github_auth_headers();
        (!headers.is_empty()).then(|| Github {
            api: GITHUB_API_URL.to_owned(),
            headers,
        })
    }
}

fn reason(text: &str) -> SearchOutcome {
    SearchOutcome::Reason {
        reason: text.to_owned(),
        empty_text: None,
    }
}

/// The `SearchOutcome` when the search found hits: render, remember in memory and on disk.
fn found(p: &Params, data: &Value, cache_key: &str) -> Option<SearchOutcome> {
    let list = data.get("items")?.as_array()?;
    let search = CodeSearch {
        library: &p.library,
        pattern: p.pattern.as_deref(),
        language: p.language.as_deref(),
        total_count: data.get("total_count"),
        items: list,
    };
    let (text, response) = render_code_search(&search).ok()?;
    let (text, ttl) = (s16::string(&text), 60.0 * 60.0 * 1000.0);
    doc_cache().set_ttl(cache_key, text.clone(), ttl);
    disk_doc_cache().set_detached(cache_key, text, ttl);
    Some(SearchOutcome::Response(response))
}

/// `items.length === 0`: an empty list, or an object that says so (`{"length": 0}`).
fn has_length_zero(items: Option<&Value>) -> bool {
    match items {
        Some(Value::Array(list)) => list.is_empty(),
        Some(Value::Object(fields)) => fields.get("length").and_then(Value::as_f64) == Some(0.0),
        _ => false,
    }
}

/// One GitHub code search, cached when it found something. A cache miss and a stale entry's background refresh share
/// it, single-flight per cache key.
pub(crate) async fn search_code(
    github: Option<Github>,
    p: Params,
    query: String,
    cache_key: String,
) -> SearchOutcome {
    let Some(github) = github else {
        return reason(
            "GitHub code search needs GT_GITHUB_TOKEN \u{2014} showing documentation-derived examples instead.",
        );
    };
    let failed = || SearchOutcome::Reason {
        reason: NETWORK_REASON.to_owned(),
        empty_text: Some(format!(
            "Failed to search GitHub for \"{}\" examples. Check network and GT_GITHUB_TOKEN.",
            p.library
        )),
    };
    let url = format!(
        "{}/search/code?q={}&per_page={}&sort=indexed",
        github.api,
        encode_uri_component(&query),
        number_to_string(p.max_results)
    );
    let mut headers: Vec<(&str, &str)> = github
        .headers
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    headers.push(("Accept", "application/vnd.github.text-match+json"));
    let Ok(mut res) = fetch_with_timeout(&url, 15_000.0, &headers).await else {
        return failed();
    };
    if !res.ok() {
        discard_body(&mut res);
        return if matches!(res.status, 403 | 429) {
            reason("GitHub API rate limit reached (set GT_GITHUB_TOKEN for 5000 req/hr).")
        } else {
            reason(&format!(
                "GitHub code search unavailable (HTTP {} \u{2014} it requires GT_GITHUB_TOKEN).",
                res.status
            ))
        };
    }
    let Ok(data) = res.json().await else {
        return failed();
    };
    if data.is_null() {
        return failed();
    }
    let items = data.get("items");
    if !truthy(items) || has_length_zero(items) {
        let with = p
            .pattern
            .as_deref()
            .filter(|s| !s.is_empty())
            .map_or_else(String::new, |s| format!(" with pattern \"{s}\""));
        return SearchOutcome::Reason {
            reason: "GitHub code search returned no results.".to_owned(),
            empty_text: Some(format!(
                "No code examples found for \"{}\"{with}. Try a different search term.",
                p.library
            )),
        };
    }
    found(&p, &data, &cache_key).unwrap_or_else(failed)
}
