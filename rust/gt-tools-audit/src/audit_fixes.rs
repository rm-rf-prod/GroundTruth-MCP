//! src/tools/audit-fixes.ts: live remediation guidance for one audit finding, from the registry's docs, curated
//! deep links and the Python style guides, each page gated by the evidence check.

use crate::cat;
use crate::support::entry::Entry;
use crate::support::extract::{js_len, relevant_text};
use crate::support::js_text::encode_uri_component;
use gt_core::s16::{U, u};
use gt_docs::fetcher::{
    fetch_as_markdown_race, fetch_docs, fetch_git_hub_releases, is_index_content, rank_index_links,
};
use gt_sources::{fix_target_groups, keyword_to_lib, lookup_by_id, python_fix_urls};
use gt_utils::evidence_gate::check_evidence;

/// A deep link counts as a page when it is longer than this.
const DEEP_PAGE_MIN: usize = 300;

/// Fetch + evidence-gate a guidance page: index pages, search results and off-topic articles fail the gate and
/// are dropped, so the pattern's built-in fix text stands.
async fn fetch_guidance(url: &str, query: &str, tokens: f64) -> Result<U, String> {
    let Some(raw) = fetch_as_markdown_race(url).await.filter(|r| !r.is_empty()) else {
        return Ok(U::new());
    };
    let text = relevant_text(&raw, query, tokens)?;
    if text.len() <= 200 || check_evidence(&text, query)?.match_ratio == 0.0 {
        return Ok(U::new());
    }
    Ok(cat!("_Source: ", url, " (fetched live)_\n\n", text))
}

/// The docs of a registry entry, narrowed to the finding; `None` when they do not cover it.
async fn docs_of_entry(entry: Entry, query: &str, tokens: f64) -> Result<Option<U>, String> {
    let fetched = fetch_docs(
        entry.docs_url(),
        entry.llms_txt_url(),
        entry.llms_full_txt_url(),
        Some(query),
    )
    .await?;
    let (mut content, mut url) = (fetched.content, fetched.url);
    if is_index_content(&content) {
        let base = if url.is_empty() {
            entry.docs_url()
        } else {
            &url
        };
        for deep in rank_index_links(&content, query, Some(base), None)? {
            if let Some(page) = fetch_as_markdown_race(&deep)
                .await
                .filter(|c| js_len(c) > DEEP_PAGE_MIN)
            {
                (content, url) = (page, deep);
                break;
            }
        }
    }
    let text = relevant_text(&content, query, tokens)?;
    // Docs that never mention the finding's terms are generic filler: reject and keep hunting.
    if text.len() > 200 && check_evidence(&text, query)?.match_ratio > 0.0 {
        return Ok(Some(cat!("_Source: ", url, " (fetched live)_\n\n", text)));
    }
    Ok(None)
}

/// Registry-backed lookup for findings that name a library we already track.
async fn fetch_from_registry(query: &str, tokens: f64) -> Result<U, String> {
    let units = u(query);
    for (re, lib_id) in keyword_to_lib() {
        let Some(entry) = lookup_by_id(lib_id)
            .map(Entry::new)
            .filter(|_| re.test(&units))
        else {
            continue;
        };
        if let Ok(Some(found)) = docs_of_entry(entry, query, tokens).await {
            return Ok(found);
        }
        let Some(github) = entry.github_url() else {
            continue;
        };
        if let Some(releases) = fetch_git_hub_releases(github).await {
            let text = relevant_text(&releases, query, (tokens / 2.0).floor())?;
            if text.len() > 100 && check_evidence(&text, query)?.match_ratio > 0.0 {
                return Ok(cat!(
                    "_Source: ",
                    github,
                    "/releases — release notes for context, not a how-to guide_\n\n",
                    text
                ));
            }
        }
    }
    Ok(U::new())
}

/// Curated deep links per finding class, with a broader page as fallback.
async fn fetch_from_curated_docs(query: &str, tokens: f64) -> Result<U, String> {
    let units = u(query);
    for group in fix_target_groups()
        .iter()
        .filter(|g| g.match_re.test(&units))
    {
        if let Some((_, url)) = group.targets.iter().find(|(re, _)| re.test(&units)) {
            let text = fetch_guidance(url, query, tokens).await?;
            if !text.is_empty() {
                return Ok(text);
            }
        }
        let fallback = group
            .fallback
            .replacen("{q}", &encode_uri_component(query), 1);
        let text = fetch_guidance(&fallback, query, tokens).await?;
        if !text.is_empty() {
            return Ok(text);
        }
    }
    Ok(U::new())
}

/// Security findings check the security page and the style guide in parallel; others only the style guide.
async fn fetch_python_guidance(query: &str, tokens: f64) -> Result<U, String> {
    let (python, units) = (python_fix_urls(), u(query));
    if !python.match_re.test(&units) {
        return Ok(U::new());
    }
    let security = async {
        if python.security_match.test(&units) {
            fetch_guidance(&python.security, query, tokens).await
        } else {
            Ok(U::new())
        }
    };
    let (security, style) = futures::join!(security, fetch_guidance(&python.style, query, tokens));
    match security {
        Ok(text) if !text.is_empty() => Ok(text),
        _ => Ok(style.unwrap_or_default()),
    }
}

/// Live remediation guidance for one audit finding. Empty when nothing on-topic could be verified: callers
/// fall back to the pattern's own fix text. The error is a failure the original's promise rejects with.
pub async fn fetch_best_practice(query: &str, tokens: f64) -> Result<U, String> {
    let from_registry = fetch_from_registry(query, tokens).await?;
    if !from_registry.is_empty() {
        return Ok(from_registry);
    }
    let from_docs = fetch_from_curated_docs(query, tokens).await?;
    if !from_docs.is_empty() {
        return Ok(from_docs);
    }
    fetch_python_guidance(query, tokens).await
}
