//! Data tables of the original, dumped by tools/gen-data.mjs into data/*.json (ADR-005).
//! A table that does not parse or a pattern that does not compile stops the process loudly:
//! a dropped pattern would turn redaction off without a sign.

use super::rx::Rx;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::LazyLock;

pub(crate) fn load(name: &str, text: &str) -> Value {
    // INFALLIBLE: the tables are embedded at build time; a test parses every one.
    serde_json::from_str(text).unwrap_or_else(|e| panic!("data/{name}.json does not parse: {e}"))
}

pub(crate) fn patterns(name: &str, v: &Value) -> Vec<Rx> {
    let list = v
        .as_array()
        .unwrap_or_else(|| panic!("data/{name}.json is not a list"));
    list.iter()
        .map(|p| {
            let (src, flags) = (p[0].as_str(), p[1].as_str());
            // INFALLIBLE: every entry is [source, flags]; the tests compile all of them.
            let (src, flags) = src
                .zip(flags)
                .unwrap_or_else(|| panic!("data/{name}.json: malformed entry {p}"));
            Rx::try_new(src, flags)
                .unwrap_or_else(|e| panic!("data/{name}.json: {src} does not compile: {e}"))
        })
        .collect()
}

fn text_map(name: &str, v: &Value) -> HashMap<String, String> {
    let map = v
        .as_object()
        .unwrap_or_else(|| panic!("data/{name}.json: expected an object"));
    map.iter()
        .map(|(k, s)| {
            let s = s
                .as_str()
                .unwrap_or_else(|| panic!("data/{name}.json: {k} is not text"));
            (k.clone(), s.to_owned())
        })
        .collect()
}

/// NAV_FOOTER_PATTERNS, in order.
pub static NAV: LazyLock<Vec<Rx>> =
    LazyLock::new(|| patterns("nav", &load("nav", include_str!("../data/nav.json"))));

/// INJECTION_PATTERNS, in order.
pub static INJECTION: LazyLock<Vec<Rx>> = LazyLock::new(|| {
    patterns(
        "injection",
        &load("injection", include_str!("../data/injection.json")),
    )
});

static ENTITIES: LazyLock<Value> =
    LazyLock::new(|| load("entities", include_str!("../data/entities.json")));

/// NAMED_ENTITIES.
pub static NAMED: LazyLock<HashMap<String, String>> =
    LazyLock::new(|| text_map("entities", &ENTITIES["named"]));

/// HOMOGLYPHS, keyed by the single character.
pub static HOMOGLYPHS: LazyLock<HashMap<char, char>> = LazyLock::new(|| {
    text_map("entities", &ENTITIES["homoglyphs"])
        .into_iter()
        .map(|(k, v)| {
            let (k, v) = (k.chars().next(), v.chars().next());
            // INFALLIBLE: the original's table maps one character to one character.
            k.zip(v).expect("homoglyph entries are single characters")
        })
        .collect()
});

#[cfg(test)]
mod tests {
    use super::*;

    fn length(text: &str) -> usize {
        load("count", text).as_array().map_or(0, Vec::len)
    }

    fn entries(text: &str, key: &str) -> usize {
        let v = load("count", text);
        v[key].as_object().map_or(0, serde_json::Map::len)
    }

    #[test]
    fn every_table_entry_compiles_and_counts_equal_the_json() {
        assert_eq!(NAV.len(), length(include_str!("../data/nav.json")));
        assert_eq!(
            INJECTION.len(),
            length(include_str!("../data/injection.json"))
        );
        let ent = include_str!("../data/entities.json");
        assert_eq!(NAMED.len(), entries(ent, "named"));
        assert_eq!(HOMOGLYPHS.len(), entries(ent, "homoglyphs"));
        assert_eq!((NAV.len(), INJECTION.len(), HOMOGLYPHS.len()), (42, 21, 41));
    }
}
