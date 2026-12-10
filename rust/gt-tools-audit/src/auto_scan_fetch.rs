//! src/tools/auto-scan-fetch.ts: matching dependencies to registry entries and fetching their best practices
//! in bounded parallel batches.

use crate::cat;
use crate::support::entry::Entry;
use crate::support::extract::{js_len, relevant_text};
use crate::support::js_text::parse_int;
use gt_core::s16::U;
use gt_docs::fetcher::{fetch_as_markdown_race, fetch_docs, is_index_content, rank_index_links};
use gt_sources::{fuzzy_search, lookup_by_alias, lookup_by_id};
use std::sync::{Arc, Mutex, PoisonError};

const DEEP_PAGE_MIN: usize = 300;
const DEEP_LINKS: usize = 3;

/// LibraryResult.
#[derive(Clone, Debug, PartialEq)]
pub struct LibraryResult {
    pub name: String,
    pub content: U,
    pub url: String,
    pub failed: bool,
}

/// The server-wide fetch semaphore caps at 12, so 8 leaves headroom for other tools.
fn concurrency() -> usize {
    let raw = parse_int(&std::env::var("GT_CONCURRENCY").unwrap_or_else(|_| "8".to_owned()));
    if raw.is_finite() && raw > 0.0 {
        raw.min(12.0) as usize
    } else {
        8
    }
}

/// matchDepToRegistry: exact alias, the unscoped name of a scoped package, then the best fuzzy hit.
pub fn match_dep_to_registry(dep_name: &str) -> Option<Entry> {
    if let Some(entry) = lookup_by_alias(dep_name) {
        return Some(Entry::new(entry));
    }
    if dep_name.starts_with('@')
        && let Some(unscoped) = dep_name.split('/').nth(1).filter(|s| !s.is_empty())
        && let Some(entry) = lookup_by_alias(unscoped)
    {
        return Some(Entry::new(entry));
    }
    let best = fuzzy_search(dep_name, Some(1.0), None);
    let id = best.first()?["id"].as_str()?;
    lookup_by_id(id).map(Entry::new)
}

async fn fetch_one_library(
    entry: Entry,
    topic: &str,
    tokens_per_lib: f64,
) -> Result<LibraryResult, String> {
    let fetched = fetch_docs(
        entry.docs_url(),
        entry.llms_txt_url(),
        entry.llms_full_txt_url(),
        Some(topic),
    )
    .await?;
    let (mut content, mut url) = (fetched.content, fetched.url);
    if is_index_content(&content) {
        let base = if url.is_empty() {
            entry.docs_url()
        } else {
            &url
        };
        for deep in rank_index_links(&content, topic, Some(base), None)?
            .into_iter()
            .take(DEEP_LINKS)
        {
            if let Some(page) = fetch_as_markdown_race(&deep)
                .await
                .filter(|c| js_len(c) > DEEP_PAGE_MIN)
            {
                (content, url) = (page, deep);
                break;
            }
        }
    }
    let text = relevant_text(&content, topic, tokens_per_lib)?;
    Ok(LibraryResult {
        name: entry.name().to_owned(),
        content: text,
        url,
        failed: false,
    })
}

/// The docs of one library; a failure becomes a placeholder marked failed, so the resolve rate does not count it.
async fn library_result(entry: Entry, topic: String, tokens_per_lib: f64) -> LibraryResult {
    match fetch_one_library(entry, &topic, tokens_per_lib).await {
        Ok(result) => result,
        Err(_) => LibraryResult {
            name: entry.name().to_owned(),
            content: cat!("Could not fetch docs for ", entry.name(), "."),
            url: entry.docs_url().to_owned(),
            failed: true,
        },
    }
}

/// fetchLibraryBatches: best practices for every matched library, a batch at a time; `results` fills in order
/// as batches finish, so a caller that stops waiting still sees the finished ones.
pub async fn fetch_library_batches(
    matched: Vec<(String, Entry)>,
    versions: Vec<(String, String)>,
    topic: String,
    tokens_per_lib: f64,
    results: Arc<Mutex<Vec<LibraryResult>>>,
) {
    for batch in matched.chunks(concurrency()) {
        let fetches = batch.iter().map(|(dep, entry)| {
            let version = versions
                .iter()
                .find(|(name, _)| name == dep)
                .map(|(_, v)| v.as_str());
            let enriched = match version {
                Some(v) => format!("{topic} v{v} best practices patterns guide"),
                None => format!("{topic} best practices patterns guide"),
            };
            library_result(*entry, enriched, tokens_per_lib)
        });
        let batch_results = futures::future::join_all(fetches).await;
        results
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .extend(batch_results);
    }
}
