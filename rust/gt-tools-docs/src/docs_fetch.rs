//! src/tools/docs-fetch.ts: fetching the documentation of a resolved target, and resolving a topic against it.

use crate::docs_pinned::{fetch_tagged_readme, fetch_versioned_npm};
use crate::docs_resolve::DocsTarget;
use crate::support::guard::with_notice;
use gt_core::s16::{U, u};
use gt_docs::deep_fetch::{deep_fetch_for_topic, split_topics};
use gt_docs::fetcher::{fetch_docs, fetch_git_hub_content};
use gt_net::types::{FetchResult, SourceType};
use gt_tools_audit::cat;
use gt_tools_audit::support::entry::Entry;
use gt_tools_audit::support::extract::js_len;

/// `FetchResult | string`: a message when every source failed, which the caller surfaces verbatim.
#[derive(Clone, Debug, PartialEq)]
pub enum Fetched {
    Docs(FetchResult),
    Message(U),
}

fn build_failure_text(target: &DocsTarget, entry: Option<Entry>, topic: &str) -> Result<U, String> {
    let tried: Vec<&str> = [
        Some(target.docs_url.as_str()),
        target.llms_txt_url.as_deref(),
        target.llms_full_txt_url.as_deref(),
        target.github_url.as_deref(),
    ]
    .into_iter()
    .flatten()
    .collect();
    let mut suggestions: Vec<&str> = Vec::new();
    if entry.is_none() {
        suggestions.push("- Run gt_resolve_library to verify the library ID is correct");
    }
    suggestions.push("- Try gt_search with your question as a freeform query");
    if target.github_url.is_none() {
        suggestions
            .push("- Provide a direct docs URL as the libraryId (e.g. 'https://docs.example.com')");
    }
    if !topic.is_empty() {
        suggestions.push("- Try without a topic filter to get the main docs page");
    }
    let mut lines = vec![
        format!(
            "Could not fetch documentation for \"{}\".",
            target.display_name
        ),
        String::new(),
        "**Sources attempted:**".to_owned(),
    ];
    lines.extend(tried.iter().map(|url| format!("- {url}")));
    lines.extend([String::new(), "**What to try next:**".to_owned()]);
    lines.extend(suggestions.iter().map(|s| (*s).to_owned()));
    with_notice(&u(&lines.join("\n")))
}

/// Fetch documentation for a resolved target: a version-pinned README or npm page first, then the docs, then GitHub.
pub async fn fetch_docs_content(
    target: &DocsTarget,
    entry: Option<Entry>,
    library_id: &str,
    topic: &str,
    version: Option<&str>,
) -> Result<Fetched, String> {
    let mut found: Option<FetchResult> = None;
    let pinned = version.filter(|v| !v.is_empty());
    if let (Some(v), Some(github)) = (pinned, target.github_url.as_deref()) {
        found = fetch_tagged_readme(github, v).await;
    }
    if let (Some(v), None) = (pinned, &found) {
        found = fetch_versioned_npm(entry, library_id, v).await;
    }
    if found.is_none() {
        let wanted = Some(topic).filter(|t| !t.is_empty());
        match fetch_docs(
            &target.docs_url,
            target.llms_txt_url.as_deref(),
            target.llms_full_txt_url.as_deref(),
            wanted,
        )
        .await
        {
            Ok(result) => found = Some(result),
            Err(_) => {
                if let Some(github) = target.github_url.as_deref() {
                    if let Some(v) = pinned {
                        found = fetch_tagged_readme(github, v).await;
                    }
                    if found.is_none() {
                        found = fetch_git_hub_content(github, "README.md", true).await;
                    }
                }
                if found.is_none() {
                    return Ok(Fetched::Message(build_failure_text(target, entry, topic)?));
                }
            }
        }
    }
    match found {
        Some(result) => Ok(Fetched::Docs(result)),
        None => Ok(Fetched::Message(with_notice(&cat!(
            "No documentation found for \"",
            target.display_name.as_str(),
            "\".\n\n**What to try next:**\n- Run gt_resolve_library to check if the library exists under a different name\n- Try gt_search with a freeform query about what you need\n- Provide a direct docs URL as the libraryId"
        ))?)),
    }
}

/// Resolve a topic against the fetched document. Multi-part topics ("routing and caching") are deep-fetched
/// separately and merged, deduped by URL so the base document is never concatenated two or three times.
pub async fn apply_topic(
    fetch_result: FetchResult,
    topic: &str,
    docs_url: &str,
    url_patterns: Option<&[String]>,
) -> Result<FetchResult, String> {
    let subtopics = split_topics(topic);
    if subtopics.len() <= 1 {
        return deep_fetch_for_topic(&fetch_result, topic, docs_url, url_patterns, None, false)
            .await;
    }
    let base = FetchResult {
        content_hash: None,
        fetched_at: None,
        ..fetch_result.clone()
    };
    let attempts = futures::future::join_all(
        subtopics
            .iter()
            .map(|sub| deep_fetch_for_topic(&base, sub, docs_url, url_patterns, None, false)),
    )
    .await;
    let results = attempts.into_iter().collect::<Result<Vec<_>, _>>()?;
    let mut seen: Vec<&str> = Vec::new();
    let mut parts: Vec<String> = Vec::new();
    for r in &results {
        if seen.contains(&r.url.as_str()) {
            continue;
        }
        seen.push(&r.url);
        if js_len(&r.content) > 200 {
            parts.push(format!("## {}\n\n{}", r.url, r.content));
        }
    }
    let combined = parts.join("\n\n---\n\n");
    if js_len(&combined) > 300 {
        let url = results
            .first()
            .map_or_else(|| docs_url.to_owned(), |r| r.url.clone());
        return Ok(FetchResult {
            content: combined,
            url,
            source_type: SourceType::DeepFetch,
            content_hash: None,
            fetched_at: None,
        });
    }
    Ok(fetch_result)
}
