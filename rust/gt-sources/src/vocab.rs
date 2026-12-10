//! src/sources/topic-synonyms.ts and nav-patterns.ts. META_TOKENS and TOPIC_SYNONYMS (gt_core::vocab)
//! and NAV_FOOTER_PATTERNS (gt_core::tables) live in gt-core, one copy; STOP_WORDS is read from the
//! same data file gt-core embeds. VERSION_TOKEN is gt-sources' own data.

use crate::data::{WordSet, load, rx, strings};
use gt_core::rx::Rx;
use std::collections::HashMap;
use std::sync::LazyLock;

pub use gt_core::tables::NAV as NAV_FOOTER_PATTERNS;

static STOP: LazyLock<WordSet> = LazyLock::new(|| {
    let v = load("vocab", include_str!("../../gt-core/data/vocab.json"));
    WordSet::new(strings("vocab", &v["stop"]))
});

static META: LazyLock<WordSet> = LazyLock::new(|| WordSet::new(gt_core::vocab::VOCAB.meta.clone()));

static VERSION: LazyLock<Rx> = LazyLock::new(|| {
    let v = load(
        "topic_synonyms",
        include_str!("../data/topic_synonyms.json"),
    );
    rx("topic_synonyms", &v["versionToken"])
});

/// STOP_WORDS.
pub fn stop_words() -> &'static WordSet {
    &STOP
}

/// META_TOKENS.
pub fn meta_tokens() -> &'static WordSet {
    &META
}

/// VERSION_TOKEN: `/^v?\d+(?:\.\d+)*$/`.
pub fn version_token() -> &'static Rx {
    &VERSION
}

/// TOPIC_SYNONYMS: `TOPIC_SYNONYMS[word]`; a key the table does not hold (`constructor` included) has none.
pub fn topic_synonyms() -> &'static HashMap<String, Vec<String>> {
    &gt_core::vocab::VOCAB.synonyms
}

#[cfg(test)]
mod tests {
    use super::*;
    use gt_core::s16::u;

    #[test]
    fn tables_equal_the_original_counts() {
        assert!(
            stop_words().has("the") && stop_words().has("should") && !stop_words().has("react")
        );
        assert_eq!(stop_words().len(), 75);
        assert_eq!(meta_tokens().len(), 13);
        assert!(meta_tokens().has("practices"));
        assert_eq!(topic_synonyms()["jwt"], ["json web token"]);
        assert!(!topic_synonyms().contains_key("constructor"));
        assert_eq!(NAV_FOOTER_PATTERNS.len(), 42);
    }

    #[test]
    fn version_token_matches_version_words_only() {
        for ok in ["15", "v16", "3.0", "v1.2.3"] {
            assert!(version_token().test(&u(ok)), "{ok}");
        }
        for bad in ["", "v", "1.", "1..2", "x1", "1.2x", "v 1", "1\n"] {
            assert!(!version_token().test(&u(bad)), "{bad:?}");
        }
    }
}
