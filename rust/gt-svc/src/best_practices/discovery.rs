//! `src/services/best-practices/discovery.ts`: best-practice URLs and texts found from the site itself (sitemap,
//! docs-scoped llms.txt) and from the repository.

use super::extracted;
use super::fetch::BestPracticesContent;
use crate::hosts::Hosts;
use crate::util::js_len;
use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, U, u};
use gt_docs::fetcher::{fetch_sitemap_urls, is_index_content};
use gt_net::http::markdown::fetch_as_markdown_race;
use gt_utils::port::tokenize;
use std::sync::LazyLock;

const FALLBACK_TOPIC: &str = "best practices patterns guide";

static BEST_PRACTICE_PATH: LazyLock<Rx> =
    LazyLock::new(|| fixed(r"best.?practice|guide|pattern|getting.?started|performance|security|testing|deployment", "i"));
static SPACES: LazyLock<Rx> = LazyLock::new(|| fixed(r"\s+", ""));
static NOT_SLUG: LazyLock<Rx> = LazyLock::new(|| fixed(r"[^a-z0-9-]", ""));

fn contains(text: &[u16], part: &[u16]) -> bool {
    part.is_empty() || text.windows(part.len()).any(|w| w == part)
}

/// Best-practice URLs discovered from the site's sitemap, topic matches first. The error is a matcher failure the
/// original throws.
pub async fn sitemap_candidates(docs_url: &str, topic: &str) -> Result<Vec<String>, String> {
    let sitemap = fetch_sitemap_urls(docs_url).await;
    if sitemap.is_empty() {
        return Ok(vec![]);
    }
    let global = |re: &Rx, text: &[u16], with: &str| re.replace_all_lit(text, &u(with));
    let slug: U = if topic.is_empty() {
        U::new()
    } else {
        let dashed = global(&SPACES, &s16::lower(&u(topic)), "-");
        NOT_SLUG.replace_all_lit(&dashed, &[])
    };
    let words = if topic.is_empty() { vec![] } else { tokenize(topic.to_owned())? };
    // Topic-matching URLs first: a generic pattern hit (/docs/security) must not outrank an actual topic page
    // (/docs/app/guides/caching).
    let mut kept: Vec<(usize, String)> = Vec::new();
    for url in sitemap {
        let lowered = s16::lower(&u(&url));
        if BEST_PRACTICE_PATH.test(&u(&url)) || (!slug.is_empty() && contains(&lowered, &slug)) {
            let hits = words.iter().filter(|w| s16::includes(&lowered, w)).count();
            kept.push((hits, url));
        }
    }
    kept.sort_by_key(|(hits, _)| std::cmp::Reverse(*hits));
    Ok(kept.into_iter().map(|(_, url)| url).take(5).collect())
}

/// Docs-scoped llms.txt variants many sites publish separately from the root one. The error is a matcher failure the
/// original throws.
pub async fn fetch_docs_llms_txt(
    docs_url: &str,
    llms_txt_url: Option<&str>,
    llms_full_txt_url: Option<&str>,
    topic: &str,
    tokens: f64,
) -> Result<Option<BestPracticesContent>, String> {
    let Some(origin) = super::origin_of(docs_url) else {
        return Ok(None);
    };
    let candidates = [
        format!("{docs_url}/llms-full.txt"),
        format!("{docs_url}/llms.txt"),
        format!("{origin}/docs/llms-full.txt"),
        format!("{origin}/docs/llms.txt"),
    ];
    let enriched = if topic.is_empty() { format!("{FALLBACK_TOPIC} tips") } else { format!("{topic} {FALLBACK_TOPIC}") };
    for url in candidates {
        if Some(url.as_str()) == llms_txt_url || Some(url.as_str()) == llms_full_txt_url {
            continue;
        }
        let Some(raw) = fetch_as_markdown_race(&url).await else {
            continue;
        };
        if js_len(&raw) <= 500 {
            continue;
        }
        let (text, truncated) = extracted(&raw, &enriched, tokens)?;
        // llms.txt is a directory of links: a link list is a pointer to the answer, never the answer itself. Fall
        // through to deep-fetch, which traverses the index to the actual pages.
        if text.len() > 200 && !is_index_content(&s16::string(&text)) {
            let source_type = if url.contains("llms-full") { "llms-full-txt" } else { "llms-txt" };
            return Ok(Some(BestPracticesContent {
                text,
                source_url: url,
                truncated,
                extra_sources: vec![],
                source_type: source_type.to_owned(),
            }));
        }
    }
    Ok(None)
}

fn github_content(text: U, source_url: String, truncated: bool) -> BestPracticesContent {
    BestPracticesContent { text, source_url, truncated, extra_sources: vec![], source_type: "github-readme".to_owned() }
}

/// GitHub examples, then the repo's own guidance markdown. `authenticated` false keeps GT_GITHUB_TOKEN off every
/// request: only a registry target may read with the operator's token. The error is a matcher failure the original
/// throws.
pub async fn fetch_from_github(
    hosts: &Hosts,
    github_url: &str,
    topic: &str,
    tokens: f64,
    authenticated: bool,
) -> Result<Option<BestPracticesContent>, String> {
    if let Some(examples) = hosts.github.fetch_examples_as(github_url, authenticated).await.filter(|e| !e.is_empty()) {
        let (text, truncated) = extracted(&examples, topic, tokens)?;
        return Ok(Some(github_content(text, github_url.to_owned(), truncated)));
    }
    for path in ["CONTRIBUTING.md", "docs/patterns.md", "docs/best-practices.md"] {
        if let Some(found) = hosts.github.fetch_content(github_url, path, authenticated).await {
            let (text, truncated) = extracted(&found.content, topic, tokens)?;
            return Ok(Some(github_content(text, found.url, truncated)));
        }
    }
    Ok(None)
}
