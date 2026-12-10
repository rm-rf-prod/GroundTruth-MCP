//! The flat string tables of src/sources/: doc-url-patterns.ts, skip-deps.ts, routing-rationale.ts.

use crate::data::{WordSet, load, strings, text};
use std::sync::LazyLock;

static DOC_URL_PATTERNS: LazyLock<Vec<String>> = LazyLock::new(|| {
    strings(
        "doc_url_patterns",
        &load(
            "doc_url_patterns",
            include_str!("../data/doc_url_patterns.json"),
        ),
    )
});

static SKIP_DEPS: LazyLock<WordSet> = LazyLock::new(|| {
    WordSet::new(strings(
        "skip_deps",
        &load("skip_deps", include_str!("../data/skip_deps.json")),
    ))
});

struct Routing {
    rationale: Vec<(String, String)>,
    fallback: String,
}

static ROUTING: LazyLock<Routing> = LazyLock::new(|| {
    let v = load(
        "routing_rationale",
        include_str!("../data/routing_rationale.json"),
    );
    // INFALLIBLE: embedded at build time; the tests read every table.
    let map = v["rationale"]
        .as_object()
        .unwrap_or_else(|| panic!("data/routing_rationale.json: rationale is not an object"));
    Routing {
        rationale: map
            .iter()
            .map(|(k, s)| (k.clone(), text("routing_rationale", s)))
            .collect(),
        fallback: text("routing_rationale", &v["fallback"]),
    }
});

/// DEFAULT_URL_PATTERNS, in order (one entry is repeated, as in the original).
pub fn default_url_patterns() -> &'static [String] {
    &DOC_URL_PATTERNS
}

/// SKIP_DEPS.
pub fn skip_deps() -> &'static WordSet {
    &SKIP_DEPS
}

/// `ROUTING_RATIONALE[tool]`: a tool name that is not a key has no rationale.
pub fn routing_rationale(tool: &str) -> Option<&'static str> {
    ROUTING
        .rationale
        .iter()
        .find(|(k, _)| k == tool)
        .map(|(_, v)| v.as_str())
}

/// ROUTING_RATIONALE in the original's key order.
pub fn routing_rationale_all() -> &'static [(String, String)] {
    &ROUTING.rationale
}

/// ROUTING_FALLBACK.
pub fn routing_fallback() -> &'static str {
    &ROUTING.fallback
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_equal_the_original() {
        assert_eq!(default_url_patterns().len(), 29);
        assert_eq!(default_url_patterns()[0], "/docs/{slug}");
        assert_eq!(default_url_patterns()[28], "/docs/{slug}");
        assert!(
            skip_deps().has("typescript") && skip_deps().has("path") && !skip_deps().has("react")
        );
        assert_eq!(routing_rationale_all().len(), 13);
        assert!(
            routing_rationale("gt_audit")
                .is_some_and(|s| s.starts_with("You asked for code-level issues."))
        );
        assert!(routing_rationale("gt_dispatch").is_none());
        assert_eq!(routing_rationale("constructor"), None);
        assert_eq!(
            routing_fallback(),
            "Routing fallback \u{2014} call the recommended tool above."
        );
    }
}
