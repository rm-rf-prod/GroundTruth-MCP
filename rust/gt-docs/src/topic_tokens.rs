//! The topic token helpers of `src/utils/tokenize.ts` that link scoring needs, copied from utils-rs
//! (`src/port/tokens.rs`), which a napi shell cannot link a second time. `tests/utils_pin.rs` holds both to the same
//! answers; gt-core can host the original later.

use gt_core::rx::{Rx, fixed};
use gt_core::s16::{string, u};
use gt_core::tokenize::tokenize_str;
use gt_core::vocab::VOCAB;
use std::sync::LazyLock;

static IDENT: LazyLock<Rx> =
    LazyLock::new(|| fixed(r"@[\w-]+|[@\w.:]+[._:][\w.:]+|\b[a-z]+[A-Z]\w*", ""));
static CAMEL: LazyLock<Rx> = LazyLock::new(|| fixed(r"\b[a-z]+[A-Z]\w*", ""));
static ACRONYM: LazyLock<Rx> = LazyLock::new(|| fixed(r"\b[A-Za-z0-9]{2}\b", ""));
static HUMP: LazyLock<Rx> = LazyLock::new(|| fixed(r"([a-z0-9])([A-Z])", ""));
static TRAIL_DOTS: LazyLock<Rx> = LazyLock::new(|| fixed(r"[.:]+$", ""));
static VERSIONISH: LazyLock<Rx> = LazyLock::new(|| fixed(r"^v?\d", "i"));
static LIB_NAME: LazyLock<Rx> = LazyLock::new(|| fixed(r"^[a-z][\w-]*\.(?:js|ts)$", "i"));
static VERSION_ONLY: LazyLock<Rx> = LazyLock::new(|| fixed(r"^v?\d+$", "i"));
static PLURAL: LazyLock<Rx> = LazyLock::new(|| fixed(r"(?:e|es|s|ies)$", ""));
static DIGIT: LazyLock<Rx> = LazyLock::new(|| fixed(r"\d", ""));

fn matches_of(re: &Rx, t: &[u16]) -> Vec<Vec<u16>> {
    re.all(t)
        .iter()
        .map(|m| t[m.start()..m.end()].to_vec())
        .collect()
}

fn dedupe(items: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for i in items {
        if !out.contains(&i) {
            out.push(i);
        }
    }
    out
}

/// `expandTopicTokens`.
pub fn expand_topic_tokens(tokens: &[String]) -> Vec<String> {
    let mut out = dedupe(tokens.iter().cloned());
    for t in tokens {
        for s in VOCAB.synonyms.get(t).into_iter().flatten() {
            if !out.contains(s) {
                out.push(s.clone());
            }
        }
    }
    out
}

/// `topicIdentifiers`.
pub fn topic_identifiers(topic: &str) -> Vec<String> {
    let t = u(topic);
    let ids = matches_of(&IDENT, &t)
        .into_iter()
        .map(|m| TRAIL_DOTS.replace_all_lit(&m, &[]))
        .filter(|m| !VERSIONISH.test(m) && !LIB_NAME.test(m));
    let acronyms = matches_of(&ACRONYM, &t).into_iter().filter(|m| {
        let s = string(m);
        (DIGIT.test(m) || s == s.to_uppercase()) && !VERSION_ONLY.test(m)
    });
    dedupe(ids.chain(acronyms).map(|m| string(&m).to_lowercase()))
}

/// `identifierStems`.
pub fn identifier_stems(topic: &str) -> Vec<String> {
    let t = u(topic);
    let joined = matches_of(&CAMEL, &t).join(&32u16);
    let spaced = HUMP.replace_all(&joined, |m| {
        let mut v = m.get(&joined, 1).unwrap_or(&[]).to_vec();
        v.push(32);
        v.extend_from_slice(m.get(&joined, 2).unwrap_or(&[]));
        v
    });
    let stems = tokenize_str(&string(&spaced))
        .into_iter()
        .map(|w| string(&PLURAL.replace_all_lit(&u(&w), &[])));
    dedupe(stems)
        .into_iter()
        .filter(|w| w.encode_utf16().count() >= 4)
        .collect()
}
