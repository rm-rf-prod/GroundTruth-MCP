//! `src/services/search/candidates.ts`: documentation URLs built straight from a query, so that any topic with
//! a recognised technical term is findable, and the Jina search fallbacks.

use super::candidate_keywords::DIRECT_URL_KEYWORDS;
use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, u};
use gt_docs::js_uri::encode_uri_component;
use std::sync::LazyLock;

/// A candidate page and the name it is reported under.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub url: String,
    pub name: String,
}

struct Patterns {
    hints: Rx,
    spaces: Rx,
    unwanted: Rx,
    dashes: Rx,
    edges: Rx,
}

static P: LazyLock<Patterns> = LazyLock::new(|| Patterns {
    hints: fixed(r"\b(?:best practices|latest|how to|guide|tutorial|docs?|documentation|api|reference)\b", "g"),
    spaces: fixed(r"\s+", "g"),
    unwanted: fixed(r"[^a-z0-9-]", "g"),
    dashes: fixed(r"-+", "g"),
    edges: fixed(r"^-|-$", "g"),
});

fn candidate(url: String, name: &str) -> Candidate {
    Candidate { url, name: name.to_string() }
}

/// `w.charAt(0).toUpperCase() + w.slice(1)` of a slug word (ASCII).
fn capitalized(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map(|first| first.to_uppercase().chain(chars).collect()).unwrap_or_default()
}

fn slug_of(query: &str) -> String {
    let lowered = s16::lower(&u(query));
    let stripped = P.hints.replace_all_lit(&lowered, &[]);
    let trimmed = s16::trim(&stripped).to_vec();
    let dashed = P.spaces.replace_all_lit(&trimmed, &u("-"));
    let clean = P.unwanted.replace_all_lit(&dashed, &[]);
    let single = P.dashes.replace_all_lit(&clean, &u("-"));
    s16::string(&P.edges.replace_all_lit(&single, &[]))
}

/// `buildDirectDocsUrls`: no candidates unless the slug holds a recognised technical term.
pub fn build_direct_docs_urls(query: &str) -> Vec<Candidate> {
    let slug = slug_of(query);
    if slug.len() < 2 || !slug.split('-').any(|w| DIRECT_URL_KEYWORDS.contains(&w)) {
        return Vec::new();
    }
    let owasp = slug.split('-').map(capitalized).collect::<Vec<_>>().join("_");
    let pascal = slug.split('-').map(capitalized).collect::<String>();
    let mdn = "https://developer.mozilla.org/en-US/docs/Web";
    vec![
        candidate(format!("https://developers.google.com/search/docs/appearance/structured-data/{slug}"), "Google Search Central"),
        candidate(format!("https://developers.google.com/search/docs/{slug}"), "Google Search Docs"),
        candidate(format!("{mdn}/API/{}", slug.replace('-', "_")), "MDN Web API"),
        candidate(format!("{mdn}/CSS/{slug}"), "MDN CSS"),
        candidate(format!("{mdn}/HTML/Element/{slug}"), "MDN HTML"),
        candidate(format!("{mdn}/HTTP/{slug}"), "MDN HTTP"),
        candidate(format!("https://web.dev/articles/{slug}"), "web.dev"),
        candidate(format!("https://developer.chrome.com/docs/web-platform/{slug}"), "Chrome DevRel"),
        candidate(format!("https://developer.chrome.com/docs/capabilities/{slug}"), "Chrome Capabilities"),
        candidate(format!("https://cheatsheetseries.owasp.org/cheatsheets/{owasp}_Cheat_Sheet.html"), "OWASP Cheat Sheet"),
        candidate(format!("https://schema.org/{pascal}"), "Schema.org"),
    ]
}

/// `buildJinaFallbackUrls`: web.dev and Google Developers search pages, last-resort sources.
pub fn build_jina_fallback_urls(query: &str) -> Vec<Candidate> {
    let encoded = encode_uri_component(query);
    vec![
        candidate(format!("https://web.dev/search?q={encoded}"), "web.dev search"),
        candidate(format!("https://developers.google.com/search?q={encoded}"), "Google Developers search"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_query_without_a_technical_term_gets_no_direct_urls() {
        assert!(build_direct_docs_urls("how to cook rice").is_empty());
        assert!(build_direct_docs_urls("").is_empty());
        assert!(build_direct_docs_urls("x").is_empty());
    }

    #[test]
    fn the_slug_drops_filler_words_and_builds_every_site_url() {
        let urls = build_direct_docs_urls("The latest CSS Grid guide");
        assert_eq!(urls.len(), 11);
        assert_eq!(urls[0].url, "https://developers.google.com/search/docs/appearance/structured-data/the-css-grid");
        assert_eq!(urls[2].url, "https://developer.mozilla.org/en-US/docs/Web/API/the_css_grid");
        assert_eq!(urls[9].url, "https://cheatsheetseries.owasp.org/cheatsheets/The_Css_Grid_Cheat_Sheet.html");
        assert_eq!(urls[10], candidate("https://schema.org/TheCssGrid".into(), "Schema.org"));
    }

    #[test]
    fn the_fallbacks_encode_the_query() {
        let urls = build_jina_fallback_urls("a b&c");
        assert_eq!(urls[0].url, "https://web.dev/search?q=a%20b%26c");
        assert_eq!(urls[1].name, "Google Developers search");
    }
}
