//! Loading of the embedded tables (data/*.json, written by tools/gen-sources.mjs, ADR-005). A table
//! that does not parse or a pattern that does not compile stops the process loudly: a dropped
//! table would turn a feature off without a sign. Every table is parsed by a test.

use gt_core::rx::Rx;
use serde_json::Value;
use std::collections::HashSet;

pub(crate) fn load(name: &str, text: &str) -> Value {
    // INFALLIBLE: embedded at build time; the tests parse every table.
    serde_json::from_str(text).unwrap_or_else(|e| panic!("data/{name}.json does not parse: {e}"))
}

pub(crate) fn text(name: &str, v: &Value) -> String {
    // INFALLIBLE: embedded at build time; the tests read every table.
    v.as_str()
        .unwrap_or_else(|| panic!("data/{name}.json: expected text, found {v}"))
        .to_owned()
}

pub(crate) fn list<'a>(name: &str, v: &'a Value) -> &'a [Value] {
    // INFALLIBLE: embedded at build time; the tests read every table.
    v.as_array()
        .unwrap_or_else(|| panic!("data/{name}.json: expected a list, found {v}"))
}

pub(crate) fn strings(name: &str, v: &Value) -> Vec<String> {
    list(name, v).iter().map(|s| text(name, s)).collect()
}

/// A `[source, flags]` pair compiled on the linear matcher (ADR-012).
pub(crate) fn rx(name: &str, v: &Value) -> Rx {
    let (src, flags) = (v[0].as_str(), v[1].as_str());
    // INFALLIBLE: embedded at build time; the tests read every table.
    let (src, flags) = src
        .zip(flags)
        .unwrap_or_else(|| panic!("data/{name}.json: malformed pattern {v}"));
    Rx::try_new(src, flags)
        .unwrap_or_else(|e| panic!("data/{name}.json: {src} does not compile: {e}"))
}

/// A JS `Set` of strings: insertion order kept for iteration, hash lookup for `has`.
pub struct WordSet {
    items: Vec<String>,
    set: HashSet<String>,
}

impl WordSet {
    pub(crate) fn new(items: Vec<String>) -> WordSet {
        let mut seen = HashSet::new();
        let items: Vec<String> = items
            .into_iter()
            .filter(|w| seen.insert(w.clone()))
            .collect();
        WordSet { items, set: seen }
    }

    /// `set.has(word)`.
    pub fn has(&self, word: &str) -> bool {
        self.set.contains(word)
    }

    /// The members in insertion order.
    pub fn iter(&self) -> impl Iterator<Item = &str> {
        self.items.iter().map(String::as_str)
    }

    /// `set.size`.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_set_dedupes_and_keeps_order() {
        let s = WordSet::new(vec!["b".into(), "a".into(), "b".into()]);
        assert_eq!(s.len(), 2);
        assert!(s.has("a") && !s.has("c"));
        assert_eq!(s.iter().collect::<Vec<_>>(), ["b", "a"]);
    }

    #[test]
    #[should_panic(expected = "data/t.json does not parse")]
    fn a_corrupt_table_panics() {
        load("t", "{nope");
    }

    #[test]
    #[should_panic(expected = "does not compile")]
    fn a_pattern_that_does_not_compile_panics() {
        rx("t", &serde_json::json!(["(", ""]));
    }

    #[test]
    #[should_panic(expected = "expected a list")]
    fn a_non_list_panics() {
        strings("t", &serde_json::json!({}));
    }
}
