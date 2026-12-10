//! The curated URL tables: best-practice-urls.ts and topic-urls.ts.

use crate::data::{list, load, strings, text};
use std::collections::HashMap;
use std::sync::LazyLock;

struct BestPractices {
    urls: Vec<(String, Vec<String>)>,
    by_id: HashMap<String, usize>,
    generic_suffixes: Vec<String>,
}

static BEST: LazyLock<BestPractices> = LazyLock::new(|| {
    let v = load(
        "best_practice_urls",
        include_str!("../data/best_practice_urls.json"),
    );
    // INFALLIBLE: embedded at build time; the tests read every table.
    let map = v["urls"]
        .as_object()
        .unwrap_or_else(|| panic!("data/best_practice_urls.json: urls is not an object"));
    let urls: Vec<(String, Vec<String>)> = map
        .iter()
        .map(|(k, u)| (k.clone(), strings("best_practice_urls", u)))
        .collect();
    let by_id = urls
        .iter()
        .enumerate()
        .map(|(i, (k, _))| (k.clone(), i))
        .collect();
    BestPractices {
        urls,
        by_id,
        generic_suffixes: strings("best_practice_urls", &v["genericSuffixes"]),
    }
});

/// `BEST_PRACTICES_URLS[id]`: a key the table does not hold (`constructor` included) has no entry.
pub fn best_practice_urls(id: &str) -> Option<&'static [String]> {
    BEST.by_id.get(id).map(|i| BEST.urls[*i].1.as_slice())
}

/// BEST_PRACTICES_URLS in the original's key order.
pub fn best_practice_urls_all() -> &'static [(String, Vec<String>)] {
    &BEST.urls
}

/// GENERIC_BP_SUFFIXES.
pub fn generic_bp_suffixes() -> &'static [String] {
    &BEST.generic_suffixes
}

/// One TopicUrlEntry.
pub struct TopicUrlEntry {
    pub patterns: Vec<String>,
    pub urls: Vec<String>,
    pub name: String,
}

static TOPICS: LazyLock<Vec<TopicUrlEntry>> = LazyLock::new(|| {
    let v = load("topic_urls", include_str!("../data/topic_urls.json"));
    list("topic_urls", &v)
        .iter()
        .map(|e| TopicUrlEntry {
            patterns: strings("topic_urls", &e["patterns"]),
            urls: strings("topic_urls", &e["urls"]),
            name: text("topic_urls", &e["name"]),
        })
        .collect()
});

/// TOPIC_URL_MAP, in order.
pub fn topic_url_map() -> &'static [TopicUrlEntry] {
    &TOPICS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn best_practice_tables_equal_the_json() {
        let v = load(
            "best_practice_urls",
            include_str!("../data/best_practice_urls.json"),
        );
        let want = v["urls"].as_object().map_or(0, serde_json::Map::len);
        assert_eq!(best_practice_urls_all().len(), want);
        assert_eq!(best_practice_urls_all().len(), 215);
        assert_eq!(generic_bp_suffixes().len(), 30);
        let next = best_practice_urls("vercel/next.js").unwrap_or_default();
        assert_eq!(next.len(), 3);
        assert_eq!(
            next[1],
            "https://nextjs.org/docs/app/getting-started/caching"
        );
        assert!(
            best_practice_urls("constructor").is_none()
                && best_practice_urls("__proto__").is_none()
        );
        assert_eq!(generic_bp_suffixes()[0], "/docs/best-practices");
    }

    #[test]
    fn topic_map_equals_the_json() {
        let v = load("topic_urls", include_str!("../data/topic_urls.json"));
        assert_eq!(topic_url_map().len(), list("t", &v).len());
        assert_eq!(topic_url_map()[0].name, "OWASP Top 10");
        assert_eq!(topic_url_map()[0].patterns[0], "owasp");
        assert!(
            topic_url_map()
                .iter()
                .all(|e| !e.urls.is_empty() && !e.patterns.is_empty())
        );
    }
}
