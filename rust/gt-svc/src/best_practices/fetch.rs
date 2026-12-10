//! `src/services/best-practices/fetch.ts`: the best-practices text of a library, from the first source that has it.

use super::discovery::{fetch_docs_llms_txt, fetch_from_github, sitemap_candidates};
use super::fetch_rank::rank_known_urls;
use super::race::{RaceHit, race_urls};
use super::{extracted, origin_of};
use crate::hosts::Hosts;
use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, U, u};
use gt_docs::deep_fetch::deep_fetch_for_topic;
use gt_docs::doc_fetch::fetch_docs_with;
use gt_docs::doc_fetch_cache::source_type_name;
use gt_sources::{best_practice_urls, generic_bp_suffixes};
use gt_utils::evidence_gate::check_evidence;
use gt_utils::port::join_doc_paths;
use std::sync::LazyLock;

const FALLBACK_TOPIC: &str = "best practices patterns guide";

static SPACES: LazyLock<Rx> = LazyLock::new(|| fixed(r"\s+", ""));
static NOT_SLUG_PATH: LazyLock<Rx> = LazyLock::new(|| fixed(r"[^a-z0-9/-]", ""));

/// `BestPracticesContent`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BestPracticesContent {
    pub text: U,
    pub source_url: String,
    pub truncated: bool,
    pub extra_sources: Vec<String>,
    pub source_type: String,
}

/// What `fetchBestPracticesContent` is asked, plus `authenticated`: whether GT_GITHUB_TOKEN may authenticate the GitHub
/// reads. Only a registry target may use it; a dynamic id names a repository the caller or a package author controls.
pub struct FetchRequest<'a> {
    pub library_id: &'a str,
    pub docs_url: &'a str,
    pub llms_txt_url: Option<&'a str>,
    pub llms_full_txt_url: Option<&'a str>,
    pub github_url: Option<&'a str>,
    pub topic: &'a str,
    pub tokens: f64,
    pub best_practices_paths: Option<&'a [String]>,
    pub url_patterns: Option<&'a [String]>,
    pub authenticated: bool,
}

/// Sanitize and BM25-extract a raced page into the tool's result shape.
fn as_content(hit: RaceHit, topic: &str, tokens: f64) -> Result<BestPracticesContent, String> {
    let wanted = if topic.is_empty() { FALLBACK_TOPIC } else { topic };
    let (text, truncated) = extracted(&hit.content, wanted, tokens)?;
    Ok(BestPracticesContent { text, source_url: hit.url, truncated, extra_sources: hit.extra_urls, source_type: "direct".to_owned() })
}

/// Race `urls` and turn the winner into content.
async fn raced(urls: &[String], topic: &str, tokens: f64) -> Result<Option<BestPracticesContent>, String> {
    match race_urls(urls, topic).await? {
        Some(hit) => as_content(hit, topic, tokens).map(Some),
        None => Ok(None),
    }
}

/// The main docs with an enriched best-practices topic; the original swallows every failure of this step.
async fn from_main_docs(hosts: &Hosts, req: &FetchRequest<'_>) -> Result<BestPracticesContent, String> {
    let enriched = if req.topic.is_empty() { format!("{FALLBACK_TOPIC} tips") } else { format!("{} {FALLBACK_TOPIC}", req.topic) };
    let wanted = Some(req.topic).filter(|t| !t.is_empty());
    let docs = fetch_docs_with(&hosts.github, req.docs_url, req.llms_txt_url, req.llms_full_txt_url, wanted).await?;
    let docs = deep_fetch_for_topic(&docs, &enriched, req.docs_url, req.url_patterns, None, false).await?;
    let (text, truncated) = extracted(&docs.content, &enriched, req.tokens)?;
    Ok(BestPracticesContent {
        text,
        source_url: docs.url,
        truncated,
        extra_sources: vec![],
        source_type: source_type_name(docs.source_type).to_owned(),
    })
}

/// The best practices of a library. The error is a failure the original throws (a matcher failure, a failed GitHub
/// extraction).
pub async fn fetch_best_practices_content(hosts: &Hosts, req: &FetchRequest<'_>) -> Result<BestPracticesContent, String> {
    let (topic, tokens, docs_url) = (req.topic, req.tokens, req.docs_url);
    // joinDocPaths keeps the docs base segment ("supabase.com/docs" + "/guides"), which plain origin-joining dropped.
    let registry_urls = match req.best_practices_paths.filter(|p| !p.is_empty()) {
        Some(paths) => join_doc_paths(docs_url.to_owned(), paths.to_vec())?,
        None => vec![],
    };
    let mut known: Vec<String> = Vec::new();
    for url in best_practice_urls(req.library_id).unwrap_or_default().iter().chain(&registry_urls) {
        if !known.contains(url) {
            known.push(url.clone());
        }
    }

    // 1. Race known best-practices URLs in parallel.
    let (targets, deferred) = if known.is_empty() { (vec![], false) } else { rank_known_urls(&known, topic)? };
    if !targets.is_empty()
        && !deferred
        && let Some(found) = raced(&targets[..targets.len().min(5)], topic, tokens).await?
    {
        return Ok(found);
    }

    // 1b. Construct docs URLs from the topic slug. Safe only because the fetch layer garbage-gates Jina results: a
    // fabricated path that 404s fails cleanly instead of short-circuiting the real discovery paths below.
    let origin = origin_of(docs_url);
    if let (false, Some(origin)) = (topic.is_empty(), &origin) {
        let slashed = SPACES.replace_all_lit(&s16::lower(&u(topic)), &u("/"));
        let slug = s16::string(&NOT_SLUG_PATH.replace_all_lit(&slashed, &[]));
        let guesses = [format!("{origin}/docs/guides/{slug}"), format!("{origin}/docs/{slug}"), format!("{docs_url}/{slug}")];
        if let Some(found) = raced(&guesses, topic, tokens).await? {
            return Ok(found);
        }
    }

    // 2. Generic best-practices paths in parallel. Most sites serve one of them whatever the topic, so a topic'd call
    // only stops here when the page actually covers the topic.
    if let Some(origin) = &origin {
        let generic: Vec<String> = generic_bp_suffixes().iter().map(|suffix| format!("{origin}{suffix}")).collect();
        if let Some(found) = raced(&generic, topic, tokens).await?
            && (topic.is_empty() || check_evidence(&found.text, topic)?.ok)
        {
            return Ok(found);
        }
    }

    // 2c. Sitemap-based discovery.
    let from_sitemap = sitemap_candidates(docs_url, topic).await?;
    if !from_sitemap.is_empty()
        && let Some(found) = raced(&from_sitemap, topic, tokens).await?
    {
        return Ok(found);
    }

    // 2d. Docs-scoped llms.txt / llms-full.txt.
    if let Some(found) = fetch_docs_llms_txt(docs_url, req.llms_txt_url, req.llms_full_txt_url, topic, tokens).await? {
        return Ok(found);
    }

    // 3. Fall back to the main docs with an enriched best-practices topic; GitHub and the deferred retry remain.
    if let Ok(found) = from_main_docs(hosts, req).await {
        return Ok(found);
    }

    // 4. GitHub examples and guidance markdown.
    if let Some(github_url) = req.github_url
        && let Some(found) = fetch_from_github(hosts, github_url, topic, tokens, req.authenticated).await?
    {
        return Ok(found);
    }

    // Last resort: the topic matched no known best-practices URL and every topic-specific source failed, so fall back
    // to the canonical known pages now rather than returning nothing.
    if deferred
        && !known.is_empty()
        && let Some(found) = raced(&known[..known.len().min(5)], topic, tokens).await?
    {
        return Ok(found);
    }

    Ok(BestPracticesContent {
        text: u(&format!(
            "Could not find specific best practices for \"{}\". Try gt_get_docs with topic=\"best practices patterns\".",
            req.library_id
        )),
        source_url: docs_url.to_owned(),
        truncated: false,
        extra_sources: vec![],
        source_type: "direct".to_owned(),
    })
}
