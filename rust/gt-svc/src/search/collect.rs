//! `src/services/search/collect.ts`: the sourcing pipeline of gt_search: registry docs, then curated topic URLs, then
//! progressively broader fallbacks. Every stage is gated on real extracted content, so a weak early hit never blocks a
//! better later one.

use super::candidates::{build_direct_docs_urls, build_jina_fallback_urls};
use super::engines::{search_ddg_instant, search_mdn};
use super::fetch_topic::{SearchSource, absorb, add_web_search_sources, fetch_all, fetch_topic_content};
use super::registry_match::registry_matches;
use super::topic_match::find_topic_urls;
use crate::hosts::Hosts;
use crate::util::{hostname, js_len, relevant_text};
use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, u};
use gt_docs::deep_fetch::deep_fetch_for_topic;
use gt_docs::doc_fetch::fetch_docs_with;
use gt_docs::js_uri::encode_uri_component;
use gt_docs::packages::fetch_dev_docs_at;
use gt_sources::lookup_by_id;
use gt_utils::evidence_gate::check_evidence;
use serde_json::Value;
use std::sync::LazyLock;

static SPACES: LazyLock<Rx> = LazyLock::new(|| fixed(r"\s+", ""));

fn string_list(entry: &Value, field: &str) -> Option<Vec<String>> {
    let items = entry[field].as_array()?;
    Some(items.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
}

/// Stage 1 for one registry match: the docs, deep-fetched for the topic, extracted and evidence-gated. Any failure moves
/// on to the next match (the original's catch).
async fn registry_source(hosts: &Hosts, id: &str, topic: &str, tokens: f64) -> Option<SearchSource> {
    let entry = lookup_by_id(id)?;
    let docs_url = entry["docsUrl"].as_str()?;
    let text_field = |f: &str| entry[f].as_str().map(str::to_string);
    let (llms, llms_full) = (text_field("llmsTxtUrl"), text_field("llmsFullTxtUrl"));
    let fetched = fetch_docs_with(&hosts.github, docs_url, llms.as_deref(), llms_full.as_deref(), Some(topic)).await.ok()?;
    // llms.txt is usually an index of links: traverse it to the actual topic pages.
    let patterns = string_list(entry, "urlPatterns");
    let deep = deep_fetch_for_topic(&fetched, topic, docs_url, patterns.as_deref(), None, false).await.ok()?;
    let text = relevant_text(&deep.content, topic, (tokens / 2.0).floor()).ok()?;
    // Evidence gate, the same bar the topic-map stage applies.
    if text.len() > 200 && check_evidence(&text, topic).ok()?.ok {
        let name = entry["name"].as_str().unwrap_or_default().to_string();
        return Some(SearchSource { source: name, url: deep.url, content: s16::string(&text) });
    }
    None
}

fn hostname_or_url(url: &str) -> String {
    hostname(url).unwrap_or_else(|| url.to_string())
}

/// `collectSearchSources`: the sources and whether web search was needed. The error is a matcher failure the original
/// throws out of a fetch stage.
pub async fn collect_search_sources(hosts: &Hosts, query: &str, tokens: f64) -> Result<(Vec<SearchSource>, bool), String> {
    let mut results: Vec<SearchSource> = Vec::new();
    let half = (tokens / 2.0).floor();

    // 1. Check registry (library-based query)
    for m in registry_matches(query) {
        if let Some(source) = registry_source(hosts, &m.id, &m.topic, tokens).await {
            results.push(source);
            break; // one registry match is enough for freeform search
        }
    }

    // 2. Topic map: curated official docs URLs for non-library topics. Capped at two sources, checked BEFORE fetching.
    let topic_matches = find_topic_urls(query);
    for topic in &topic_matches {
        if results.len() >= 2 {
            break;
        }
        for url in topic.urls.iter().take(2) {
            if results.iter().any(|r| &r.url == url) {
                break; // the registry stage already has it
            }
            let share = (tokens / (topic_matches.len() + 1) as f64).floor();
            let content = fetch_topic_content(url, query, share, 0.0).await?;
            if js_len(&content) > 200 {
                results.push(SearchSource { source: topic.name.clone(), url: url.clone(), content });
                break;
            }
        }
    }

    // 3. Direct URL construction for common documentation sites; runs with FEWER THAN TWO sources.
    if results.len() < 2 {
        let direct: Vec<(String, String)> = build_direct_docs_urls(query).into_iter().take(6).map(|c| (c.url, c.name)).collect();
        if !direct.is_empty() {
            absorb(fetch_all(&direct, query, half, 0.0).await, &mut results, 2);
        }
    }

    // 4. MDN JSON API search: free, structured, no scraping
    if results.len() < 2 {
        let found = search_mdn(hosts, query).await;
        if !found.is_empty() {
            let pages: Vec<(String, String)> = found.into_iter().take(3).map(|m| (m.url, format!("MDN: {}", m.title))).collect();
            // MDN search is fuzzy: as a second source it must cover most of the query.
            let ratio = if results.is_empty() { 0.0 } else { 0.75 };
            absorb(fetch_all(&pages, query, half, ratio).await, &mut results, 2);
        }
    }

    // 4b. DuckDuckGo Instant Answer API: free structured JSON, no HTML scraping
    if results.is_empty() {
        let found = search_ddg_instant(hosts, query).await;
        if !found.is_empty() {
            let pages: Vec<(String, String)> = found.into_iter().take(3).map(|u| (u.clone(), hostname_or_url(&u))).collect();
            absorb(fetch_all(&pages, query, half, 0.0).await, &mut results, 2);
        }
    }

    // 5. Still nothing: web search for authoritative URLs, then fetch them
    let mut web_searched = false;
    if results.is_empty() {
        web_searched = true;
        add_web_search_sources(hosts, query, &mut results, half, 3, 2).await;
    }

    // 6. Fallback: DevDocs (pre-parsed docs for 200+ technologies)
    if results.is_empty() {
        let lowered = crate::util::lower(query);
        let first_word = SPACES.split(&u(&lowered)).into_iter().map(s16::string).find(|w| js_len(w) > 2);
        let tech_slug = first_word.unwrap_or_else(|| query.split(' ').next().unwrap_or_default().to_string());
        if !tech_slug.is_empty()
            && let Some(dev) = fetch_dev_docs_at(&hosts.docs, &tech_slug, Some(query)).await.filter(|d| js_len(d) > 200)
        {
            let text = relevant_text(&dev, query, tokens)?;
            if text.len() > 200 {
                let url = format!("https://devdocs.io/{tech_slug}/");
                results.push(SearchSource { source: format!("DevDocs ({tech_slug})"), url, content: s16::string(&text) });
            }
        }
    }

    // 7. Fallback: Jina Reader directly on the query as a URL-like topic
    if results.is_empty() {
        for candidate in build_jina_fallback_urls(query).into_iter().take(2) {
            let content = fetch_topic_content(&candidate.url, query, tokens, 0.0).await?;
            if js_len(&content) > 200 {
                let source = format!("{} (search results \u{2014} weak evidence, follow links)", candidate.name);
                results.push(SearchSource { source, url: candidate.url, content });
                break;
            }
        }
    }

    // 8. Fallback: MDN search
    if results.is_empty() {
        let url = format!("{}/en-US/search?q={}", hosts.mdn, encode_uri_component(query));
        let content = fetch_topic_content(&url, query, tokens, 0.0).await?;
        if js_len(&content) > 200 {
            results.push(SearchSource { source: "MDN search results (weak evidence \u{2014} follow links)".to_string(), url, content });
        }
    }

    Ok((results, web_searched))
}
