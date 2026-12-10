//! src/sources/intent-hints.ts. NOISE_PHRASES, FUNCTION_WORDS and the key set of ECOSYSTEM_WORDS
//! live in gt-core (gt_core::intent_tables, one copy); the rest is gt-sources' own data, and the
//! languages ECOSYSTEM_WORDS maps to are read from gt-core's data file (corroborate.ts uses them).

use crate::data::{WordSet, list, load, rx, strings, text};
use gt_core::rx::Rx;
use std::collections::HashMap;
use std::sync::LazyLock;

pub use gt_core::intent_tables::{ECOSYSTEM_WORDS as ECOSYSTEM_KEYS, FUNCTION_WORDS, NOISE};

/// One VERB_HINTS entry: a tool name and the phrases that signal it.
pub struct VerbHint {
    pub tool: String,
    pub words: Vec<String>,
}

struct Hints {
    verb_hints: Vec<VerbHint>,
    url_re: Rx,
    generic: WordSet,
    anchors: WordSet,
    intent: WordSet,
}

static HINTS: LazyLock<Hints> = LazyLock::new(|| {
    let n = "intent_hints";
    let v = load(n, include_str!("../data/intent_hints.json"));
    Hints {
        verb_hints: list(n, &v["verbHints"])
            .iter()
            .map(|h| VerbHint {
                tool: text(n, &h["tool"]),
                words: strings(n, &h["words"]),
            })
            .collect(),
        url_re: rx(n, &v["urlRe"]),
        generic: WordSet::new(strings(n, &v["genericWords"])),
        anchors: WordSet::new(strings(n, &v["libraryAnchors"])),
        intent: WordSet::new(strings(n, &v["intentWords"])),
    }
});

/// ECOSYSTEM_WORDS: each word and the registry languages it implies, in the original's order.
struct Ecosystem {
    languages: HashMap<String, Vec<String>>,
}

static ECOSYSTEM: LazyLock<Ecosystem> = LazyLock::new(|| {
    let v = load("intent", include_str!("../../gt-core/data/intent.json"));
    // INFALLIBLE: embedded at build time; the tests read every table.
    let map = v["ecosystem"]
        .as_object()
        .unwrap_or_else(|| panic!("gt-core data/intent.json: ecosystem is not an object"));
    Ecosystem {
        languages: map
            .iter()
            .map(|(k, l)| (k.clone(), strings("intent", l)))
            .collect(),
    }
});

/// VERB_HINTS, in order.
pub fn verb_hints() -> &'static [VerbHint] {
    &HINTS.verb_hints
}

/// URL_RE.
pub fn url_re() -> &'static Rx {
    &HINTS.url_re
}

/// GENERIC_WORDS.
pub fn generic_words() -> &'static WordSet {
    &HINTS.generic
}

/// LIBRARY_ANCHORS.
pub fn library_anchors() -> &'static WordSet {
    &HINTS.anchors
}

/// INTENT_WORDS (LIBRARY_ANCHORS included).
pub fn intent_words() -> &'static WordSet {
    &HINTS.intent
}

/// `ECOSYSTEM_WORDS.get(word)`: the languages the word implies.
pub fn ecosystem_languages(word: &str) -> Option<&'static [String]> {
    ECOSYSTEM.languages.get(word).map(Vec::as_slice)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gt_core::s16::u;

    #[test]
    fn tables_equal_the_original_counts() {
        assert_eq!(verb_hints().len(), 13);
        assert_eq!(verb_hints()[0].tool, "gt_audit");
        assert_eq!(verb_hints()[0].words[0], "audit");
        assert!(
            generic_words().has("docs")
                && generic_words().has("i18n")
                && !generic_words().has("zod")
        );
        assert_eq!(library_anchors().len(), 9);
        assert!(
            intent_words().has("crate") && intent_words().has("what's") && intent_words().has("vs")
        );
        assert_eq!(
            intent_words().len(),
            intent_words()
                .iter()
                .collect::<std::collections::HashSet<_>>()
                .len()
        );
        assert_eq!(generic_words().len(), generic_words().iter().count());
    }

    #[test]
    fn url_re_finds_a_url_word() {
        assert!(url_re().test(&u("see https://x.dev/a now")));
        assert!(url_re().test(&u("HTTP://X")));
        assert!(!url_re().test(&u("httpx://x")));
    }

    #[test]
    fn ecosystem_languages_agree_with_the_key_set_in_gt_core() {
        assert_eq!(ECOSYSTEM.languages.len(), ECOSYSTEM_KEYS.len());
        for k in ECOSYSTEM.languages.keys() {
            assert!(ECOSYSTEM_KEYS.contains(k), "{k}");
        }
        assert_eq!(
            ecosystem_languages("rust"),
            Some(["rust".to_owned()].as_slice())
        );
        assert_eq!(ecosystem_languages("npm").map(<[String]>::len), Some(2));
        assert_eq!(ecosystem_languages("c++").map(<[String]>::len), Some(3));
        assert_eq!(
            ecosystem_languages("python3"),
            Some(["python".to_owned()].as_slice())
        );
        assert_eq!(ecosystem_languages("react"), None);
    }

    #[test]
    fn gt_core_tables_are_the_ones_the_original_names() {
        assert_eq!(NOISE.len(), 4);
        assert!(FUNCTION_WORDS.contains("the") && FUNCTION_WORDS.contains("need"));
    }
}
