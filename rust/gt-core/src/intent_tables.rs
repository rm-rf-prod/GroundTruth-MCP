//! Intent hint tables of the original (src/sources/intent-hints.ts), generated into
//! data/intent.json by tools/gen-data.mjs (ADR-005).

use super::rx::Rx;
use super::tables::{load, patterns};
use serde_json::Value;
use std::collections::HashSet;
use std::sync::LazyLock;

static INTENT: LazyLock<Value> =
    LazyLock::new(|| load("intent", include_str!("../data/intent.json")));

fn words(v: &Value) -> HashSet<String> {
    let list = v
        .as_array()
        .unwrap_or_else(|| panic!("data/intent.json: expected a list"));
    list.iter()
        .map(|s| {
            s.as_str()
                .unwrap_or_else(|| panic!("data/intent.json: a word is not text"))
                .to_owned()
        })
        .collect()
}

/// NOISE_PHRASES, in order (global, case-insensitive).
pub static NOISE: LazyLock<Vec<Rx>> = LazyLock::new(|| patterns("intent", &INTENT["noise"]));

/// FUNCTION_WORDS.
pub static FUNCTION_WORDS: LazyLock<HashSet<String>> = LazyLock::new(|| words(&INTENT["function"]));

/// The keys of ECOSYSTEM_WORDS (the languages each implies are not used by the port).
pub static ECOSYSTEM_WORDS: LazyLock<HashSet<String>> = LazyLock::new(|| {
    let map = INTENT["ecosystem"]
        .as_object()
        .unwrap_or_else(|| panic!("data/intent.json: ecosystem is not an object"));
    map.keys().cloned().collect()
});

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_equal_the_json() {
        let v = load("count", include_str!("../data/intent.json"));
        let len = |k: &str| match &v[k] {
            Value::Array(a) => a.len(),
            Value::Object(o) => o.len(),
            _ => 0,
        };
        assert_eq!(NOISE.len(), len("noise"));
        assert_eq!(FUNCTION_WORDS.len(), len("function"));
        assert_eq!(ECOSYSTEM_WORDS.len(), len("ecosystem"));
        assert_eq!(
            (NOISE.len(), FUNCTION_WORDS.len(), ECOSYSTEM_WORDS.len()),
            (4, 89, 54)
        );
    }
}
