//! `src/services/compat-sources.ts`: the sources behind gt_compat. MDN's machine-readable compatibility data comes first, then
//! the rendered MDN page, caniuse.com and the MDN search page as weaker fallbacks. Every function takes the fixed hosts so a
//! test can point them at a stub on 127.0.0.1; the live ones are `Hosts::live()`.

use crate::hosts::Hosts;
use crate::search::engines::search_mdn;
use crate::search::topic_match::find_topic_urls;
use crate::util::{lower, relevant_text};
use futures::future::join_all;
use gt_core::rx::{Rx, escape, fixed};
use gt_core::s16::{self, U, u};
use gt_docs::fetcher::fetch_as_markdown_race;
use gt_docs::js_uri::encode_uri_component;
use gt_docs::mdn_bcd::{MdnDocMeta, doc_index_json_url, fetch_mdn_doc_meta_from, format_baseline, render_bcd_table_at};
use gt_docs::url_join::is_host_or_subdomain;
use gt_utils::evidence_gate::check_evidence;
use gt_utils::port::substantive_tokens;
use std::sync::LazyLock;

/// `CompatSection`: the text is UTF-16 because extraction can cut a surrogate pair.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompatSection {
    pub text: U,
    pub url: String,
    pub source_type: String,
}

/// Platform words, not features: "css" plus "dynamic" let dynamic-range-limit answer a dvh query.
static CATEGORY_WORDS: LazyLock<Rx> =
    LazyLock::new(|| fixed(r"\b(?:css|html|javascript|js|web|apis?|dom|browsers?|support(?:ed)?|compat(?:ibility)?)\b", "gi"));
static GUIDE_URL: LazyLock<Rx> = LazyLock::new(|| fixed(r"\/(Guides?|Learn)\/", "i"));

/// Where `index.json` of an MDN doc URL lives: the live rule, or a test's own.
pub type IndexUrl = dyn Fn(&str) -> Option<String> + Send + Sync;

/// `resolveMdnCandidates`: real MDN document URLs for a feature, curated topic map first, then MDN's search API;
/// reference pages carry the compat data, guides rarely do, so guides sort last.
pub async fn resolve_mdn_candidates(hosts: &Hosts, feature: &str) -> Vec<String> {
    let mut candidates: Vec<String> =
        find_topic_urls(feature).into_iter().flat_map(|topic| topic.urls).filter(|url| is_host_or_subdomain(url, "mozilla.org")).collect();
    for hit in search_mdn(hosts, feature).await.into_iter().take(10) {
        if !candidates.contains(&hit.url) {
            candidates.push(hit.url);
        }
    }
    candidates.sort_by_key(|url| GUIDE_URL.test(&u(url)));
    candidates
}

/// A doc is about the feature when the feature names its compat key ("Array.groupBy" names
/// javascript.builtins.Object.groupBy, ":has()" names css.selectors.has), or when its title and summary cover at least
/// half of the feature's own words.
fn about_feature(meta: &MdnDocMeta, feature: &str) -> Result<bool, String> {
    let lowered = u(&lower(feature));
    for path in &meta.browser_compat {
        let leaf = path.rsplit('.').next().unwrap_or_default();
        let leaf = s16::string(&escape(&s16::lower(&u(leaf))));
        if leaf.is_empty() {
            continue;
        }
        // Not followed by "." or "-": "array.at()" names Array.at, not Array.
        let named = Rx::try_new(&format!("(?:^|[^a-z0-9_-]){leaf}(?:[^a-z0-9_.-]|$)"), "")?;
        if named.test(&lowered) {
            return Ok(true);
        }
    }
    covers_feature(&u(&format!("{}\n{}", meta.title, meta.summary)), feature)
}

/// At least half of the feature's own words, platform words aside, appear in `text`.
fn covers_feature(text: &[u16], feature: &str) -> Result<bool, String> {
    let specific = s16::string(&CATEGORY_WORDS.replace_all_lit(&u(feature), &u(" ")));
    if substantive_tokens(specific.clone())?.is_empty() {
        return Ok(check_evidence(text, feature)?.match_ratio > 0.0);
    }
    Ok(check_evidence(text, &specific)?.match_ratio >= 0.5)
}

/// `fetchBcdSection` against the live MDN index.json rule.
pub async fn fetch_bcd_section(
    hosts: &Hosts,
    candidates: &[String],
    feature: &str,
    environments: Option<&[String]>,
) -> Result<Option<CompatSection>, String> {
    fetch_bcd_section_with(hosts, &doc_index_json_url, candidates, feature, environments).await
}

/// PRIMARY path: MDN machine-readable data. {doc}/index.json carries the summary, Baseline status and the BCD query
/// paths; the BCD API returns exact per-browser `version_added`. The metadata of every candidate is fetched in one round,
/// then evaluated in priority order.
pub async fn fetch_bcd_section_with(
    hosts: &Hosts,
    index_url: &IndexUrl,
    candidates: &[String],
    feature: &str,
    environments: Option<&[String]>,
) -> Result<Option<CompatSection>, String> {
    let urls = &candidates[..candidates.len().min(6)];
    let metas = join_all(urls.iter().map(|url| async move {
        match index_url(url) {
            Some(json) => fetch_mdn_doc_meta_from(&json, url).await,
            None => None,
        }
    }))
    .await;
    for (url, meta) in urls.iter().zip(metas) {
        let Some(meta) = meta.filter(|m| !m.browser_compat.is_empty()) else { continue };
        if !about_feature(&meta, feature)? {
            continue;
        }
        let rendered = join_all(meta.browser_compat.iter().take(3).map(|path| render_bcd_table_at(&hosts.docs, path, environments))).await;
        let tables: Vec<String> = rendered.into_iter().flatten().collect();
        if tables.is_empty() {
            continue;
        }
        let title = if meta.title.is_empty() { feature } else { meta.title.as_str() };
        let baseline = format_baseline(meta.baseline.as_ref());
        let lines = [
            format!("## MDN Web Docs \u{2014} {title}"),
            meta.summary.clone(),
            if baseline.is_empty() { String::new() } else { format!("\n**{baseline}**") },
            tables.join("\n\n"),
            "(Live browser-compat data from MDN BCD.)".to_owned(),
        ];
        let kept: Vec<&str> = lines.iter().map(String::as_str).filter(|l| !l.is_empty()).collect();
        return Ok(Some(CompatSection { text: u(&kept.join("\n")), url: url.clone(), source_type: "mdn-bcd".to_owned() }));
    }
    Ok(None)
}

/// Fetch one page, extract against a topic, and keep it only if it covers the feature as `fetch_bcd_section` requires.
async fn fetch_gated_section(
    url: &str,
    feature: &str,
    topic: &str,
    tokens: f64,
    heading: &str,
    source_type: &str,
) -> Result<Option<CompatSection>, String> {
    let Some(content) = fetch_as_markdown_race(url).await.filter(|c| crate::util::js_len(c) > 200) else {
        return Ok(None);
    };
    let text = relevant_text(&content, topic, tokens)?;
    if text.len() <= 100 || !covers_feature(&text, feature)? {
        return Ok(None);
    }
    let mut section = u(heading);
    section.extend(u("\n\n"));
    section.extend(text);
    Ok(Some(CompatSection { text: section, url: url.to_owned(), source_type: source_type.to_owned() }))
}

/// Fallback: the rendered MDN page through markdown conversion.
pub async fn fetch_rendered_mdn(candidates: &[String], feature: &str, topic: &str, tokens: f64) -> Result<Option<CompatSection>, String> {
    for url in candidates.iter().take(2) {
        if let Some(section) = fetch_gated_section(url, feature, topic, tokens, "## MDN Web Docs", "mdn").await? {
            return Ok(Some(section));
        }
    }
    Ok(None)
}

/// caniuse.com, especially useful for CSS and browser-specific APIs.
pub async fn fetch_caniuse(feature: &str, tokens: f64) -> Result<Option<CompatSection>, String> {
    fetch_caniuse_at("https://caniuse.com", feature, tokens).await
}

/// `fetch_caniuse` against another origin (a test's stub).
pub async fn fetch_caniuse_at(base: &str, feature: &str, tokens: f64) -> Result<Option<CompatSection>, String> {
    let url = format!("{base}/?search={}", encode_uri_component(feature));
    fetch_gated_section(&url, feature, &format!("{feature} browser support"), tokens, "## Can I Use", "caniuse").await
}

/// Last resort: the MDN search results page, a link list and not a compat table.
pub async fn fetch_mdn_search_page(hosts: &Hosts, feature: &str, topic: &str, tokens: f64) -> Result<Option<CompatSection>, String> {
    let url = format!("{}/en-US/search?q={}+browser+compatibility", hosts.mdn, encode_uri_component(feature));
    let heading = "## MDN search results (weak evidence \u{2014} follow the links for compat tables)";
    fetch_gated_section(&url, feature, topic, tokens, heading, "mdn-search").await
}
