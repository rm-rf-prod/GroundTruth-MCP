//! Vocabulary tables of the original (src/sources/topic-synonyms.ts), generated into
//! data/vocab.json by tools/gen-data.mjs (ADR-005).

use serde_json::Value;
use std::collections::HashMap;
use std::sync::LazyLock;

pub struct Vocab {
    #[cfg(test)]
    pub stop: Vec<String>,
    pub meta: Vec<String>,
    pub synonyms: HashMap<String, Vec<String>>,
}

// INFALLIBLE: embedded at build time; a malformed list must stop here, not load short.
fn strings(v: &Value) -> Vec<String> {
    let list = v
        .as_array()
        .unwrap_or_else(|| panic!("data/vocab.json: expected a list, found {v}"));
    list.iter()
        .map(|s| {
            s.as_str()
                .unwrap_or_else(|| panic!("data/vocab.json: non-text entry {s}"))
                .to_owned()
        })
        .collect()
}

fn load(text: &str) -> Vocab {
    // INFALLIBLE: the table is embedded at build time; a corrupt file must stop here, not load empty.
    let v: Value = serde_json::from_str(text)
        .unwrap_or_else(|e| panic!("data/vocab.json does not parse: {e}"));
    let synonyms = v["synonyms"]
        .as_object()
        .unwrap_or_else(|| panic!("data/vocab.json: synonyms is not an object"))
        .iter()
        .map(|(k, s)| (k.clone(), strings(s)))
        .collect();
    Vocab {
        #[cfg(test)]
        stop: strings(&v["stop"]),
        meta: strings(&v["meta"]),
        synonyms,
    }
}

pub static VOCAB: LazyLock<Vocab> = LazyLock::new(|| load(include_str!("../data/vocab.json")));

#[cfg(test)]
mod tests {
    use super::{VOCAB, load};

    #[test]
    fn tables_load() {
        assert_eq!(VOCAB.meta.len(), 13);
        assert_eq!(VOCAB.synonyms["rls"].len(), 2);
    }

    #[test]
    #[should_panic(expected = "data/vocab.json does not parse")]
    fn a_corrupt_table_panics() {
        load("{not json");
    }

    #[test]
    #[should_panic(expected = "synonyms is not an object")]
    fn a_table_without_synonyms_panics() {
        load(r#"{"stop":[],"meta":[]}"#);
    }

    #[test]
    #[should_panic(expected = "non-text entry")]
    fn a_non_text_entry_panics() {
        load(r#"{"stop":[],"meta":[1],"synonyms":{}}"#);
    }
}
