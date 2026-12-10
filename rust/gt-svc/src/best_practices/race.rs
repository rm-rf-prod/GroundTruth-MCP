//! `src/services/best-practices/race.ts`: fetch several URLs in parallel and merge the pages that answer the topic.

use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, U, u};
use gt_docs::deep_fetch_pages::{PAGE_GRACE_MS, settle_with_grace};
use gt_net::http::markdown::fetch_as_markdown_race;
use gt_utils::port::{expand_topic_tokens, tokenize};
use std::sync::LazyLock;

use crate::util::js_len;

static HEADING: LazyLock<Rx> = LazyLock::new(|| fixed(r"^#{1,4}\s+.+$", "m"));
static FENCE: LazyLock<Rx> = LazyLock::new(|| fixed("```", ""));

/// Each source is capped before merging: three unbounded pages would make the downstream sanitize and BM25 pass scan
/// megabytes for a few-KB output.
const MAX_CHARS_PER_SOURCE: usize = 80_000;

/// `{ content, url, extraUrls }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RaceHit {
    pub content: String,
    pub url: String,
    pub extra_urls: Vec<String>,
}

struct Page {
    content: String,
    url: String,
}

/// A page of real content, or nothing (the original throws "no content", which the grace wait drops).
async fn page(url: String) -> Option<Page> {
    let raw = fetch_as_markdown_race(&url).await?;
    (js_len(&raw) > 200).then_some(Page { content: raw, url })
}

/// `contentLower.split(token).length - 1`: how often the token occurs, never overlapping.
fn occurrences(text: &[u16], token: &str) -> usize {
    if token.is_empty() {
        return text.len().saturating_sub(1);
    }
    s16::split_lit(text, token).len() - 1
}

/// Topic relevance dominates the ranking, content quality (headings, code blocks, length) breaks ties: quality alone
/// let the vitest SNAPSHOT guide outrank the MOCKING guide for a "mocking" query.
fn topic_score(tokens: &[String], page: &Page) -> usize {
    let content = s16::lower(s16::head(&u(&page.content), 20_000));
    let url = s16::lower(&u(&page.url));
    let mut score = 0;
    for token in tokens {
        if s16::includes(&url, token) {
            score += 20;
        }
        score += occurrences(&content, token).min(10);
    }
    score
}

fn content_quality(content: &str) -> f64 {
    let units = u(content);
    let headings = HEADING.all(&units).len().min(10) as f64;
    let blocks = (FENCE.all(&units).len() as f64 / 2.0).min(5.0);
    let len = units.len();
    let mut score = headings * 3.0 + blocks * 5.0;
    for (floor, bonus) in [(500, 5.0), (1000, 5.0), (3000, 5.0), (10_000, 3.0)] {
        if len > floor {
            score += bonus;
        }
    }
    score
}

/// One source in the merged corpus. A truncated page must not leave the section parser "inside a fence" for every
/// source merged after it, so each fence is balanced per source.
fn merged_source(page: &Page) -> String {
    let mut body: U = s16::head(&u(&page.content), MAX_CHARS_PER_SOURCE).to_vec();
    for fence in ["```", "~~~"] {
        if (s16::split_lit(&body, fence).len() - 1) % 2 == 1 {
            body.extend(u(&format!("\n{fence}")));
        }
    }
    format!("## Source: {}\n\n{}", page.url, s16::string(&body))
}

/// Fetch multiple URLs in parallel and return the one with the best content, or the top pages merged. The error is a
/// matcher failure the original throws.
pub async fn race_urls(urls: &[String], topic: &str) -> Result<Option<RaceHit>, String> {
    if urls.is_empty() {
        return Ok(None);
    }
    // A grace window, not allSettled: one slow Jina render (up to 25 s) held back pages that were ready in under a second.
    let mut hits = settle_with_grace(urls.iter().cloned().map(page).collect(), PAGE_GRACE_MS).await;
    if hits.len() <= 1 {
        return Ok(hits.pop().map(|p| RaceHit { content: p.content, url: p.url, extra_urls: vec![] }));
    }
    let tokens = expand_topic_tokens(tokenize(topic.to_owned())?)?;
    let mut ranked: Vec<(usize, f64, Page)> =
        hits.into_iter().map(|p| (if tokens.is_empty() { 0 } else { topic_score(&tokens, &p) }, content_quality(&p.content), p)).collect();
    ranked.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.total_cmp(&a.1)));
    // A page far less on-topic than the best one is filler, not a second source.
    let best = ranked[0].0;
    let top: Vec<Page> =
        ranked.into_iter().enumerate().filter(|(i, (score, _, _))| *i == 0 || 2 * score >= best).take(3).map(|(_, (_, _, p))| p).collect();
    Ok(Some(RaceHit {
        content: top.iter().map(merged_source).collect::<Vec<_>>().join("\n\n---\n\n"),
        url: top[0].url.clone(),
        extra_urls: top[1..].iter().map(|p| p.url.clone()).collect(),
    }))
}
