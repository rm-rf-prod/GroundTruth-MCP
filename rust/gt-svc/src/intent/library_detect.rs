//! `src/services/intent/library-detect.ts`: library mention detection over word n-grams. Exact alias lookups only, no
//! substring matching.

use super::corroborate::corroborator;
use super::detect::tokenize;
use crate::util::js_len;
use gt_core::intent_tables::FUNCTION_WORDS;
use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, u};
use gt_registry::{entries, lookup_alias};
use gt_sources::intent_hints::generic_words;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::LazyLock;

/// A registry entry as the registry holds it.
pub type Entry = &'static Value;

/// `DetectedLibrary`: what the query named.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectedLibrary {
    pub id: String,
    pub name: String,
    /// Registry key that resolved, safe to pass back as a library name.
    pub alias: String,
    /// The words as they appeared in the query, for topic extraction.
    pub surface: String,
}

/// `Hit`: one alias phrase found in the query.
pub struct Hit {
    pub entry: Entry,
    pub key: String,
    pub words: Vec<String>,
    pub start: usize,
    pub weak: bool,
}

/// Longest registry alias phrase worth trying ("the swift programming language").
const MAX_NGRAM: usize = 4;

struct Patterns {
    version_suffix: Rx,
    separators: Rx,
    ends_letter: Rx,
    name_mark: Rx,
}

static P: LazyLock<Patterns> = LazyLock::new(|| Patterns {
    version_suffix: fixed(r"@?v?\d+(?:\.\d+)*$", ""),
    separators: fixed(r"[\s._-]+", "g"),
    ends_letter: fixed(r"[a-z]$", ""),
    name_mark: fixed(r"[./@]", ""),
});

type Found = (Entry, String);

fn norm_key(text: &str) -> String {
    s16::string(&P.separators.replace_all_lit(&s16::lower(&u(text)), &[]))
}

/// The separator-insensitive index: "next js", "socket io" and "drizzle kit" hit their hyphen and dot forms. The first
/// key of a normalised form owns it; the registry's own precedence decides the entry.
static NORM: LazyLock<HashMap<String, Found>> = LazyLock::new(|| {
    let mut index = HashMap::new();
    for e in entries() {
        let aliases = e["aliases"].as_array().map(Vec::as_slice).unwrap_or_default();
        let keys = [e["name"].as_str()]
            .into_iter()
            .chain(aliases.iter().map(Value::as_str))
            .chain([e["npmPackage"].as_str(), e["pypiPackage"].as_str()]);
        for key in keys.flatten().filter(|k| !k.is_empty()) {
            let nk = norm_key(key);
            if let Some(owner) = lookup_alias(key)
                && js_len(&nk) >= 2
            {
                index.entry(nk).or_insert((owner, crate::util::lower(key)));
            }
        }
    }
    index
});

fn resolve_phrase(phrase: &str) -> Option<Found> {
    match lookup_alias(phrase) {
        Some(entry) => Some((entry, phrase.to_string())),
        None => NORM.get(&norm_key(phrase)).cloned(),
    }
}

/// "react19", "vue3", "next@15": a name with a version glued on.
fn resolve_versioned(token: &str) -> Option<Found> {
    let t = u(token);
    let bare = P.version_suffix.replace_first(&t, |_| Vec::new());
    if bare == t || bare.len() < 3 || !P.ends_letter.test(&bare) {
        return None;
    }
    resolve_phrase(&s16::string(&bare))
}

/// True when every word is ordinary vocabulary and nothing marks it as a name ("next" yes, "next.js" no).
fn is_weak(words: &[String]) -> bool {
    if words.iter().any(|w| P.name_mark.test(&u(w))) {
        return false;
    }
    words.iter().flat_map(|w| w.split(['-', '_'])).all(|p| p.is_empty() || generic_words().has(p) || FUNCTION_WORDS.contains(p))
}

fn collect_hits(tokens: &[String]) -> Vec<Hit> {
    let mut hits = Vec::new();
    for n in (1..=MAX_NGRAM.min(tokens.len())).rev() {
        for start in 0..=(tokens.len() - n) {
            let words = tokens[start..start + n].to_vec();
            let exact = resolve_phrase(&words.join(" "));
            // A glued-on version ("next15") already marks the token as a name.
            let versioned = if exact.is_none() && n == 1 { resolve_versioned(&words[0]) } else { None };
            let is_versioned = versioned.is_some();
            let Some((entry, key)) = exact.or(versioned) else {
                continue;
            };
            let weak = !is_versioned && is_weak(&words);
            hits.push(Hit { entry, key, words, start, weak });
        }
    }
    hits
}

fn is_language(entry: Entry) -> bool {
    entry["tags"].as_array().is_some_and(|tags| tags.iter().any(|t| t.as_str() == Some("language")))
}

/// `detectLibrary`: longest phrase wins, then a library over a language ("rust tokio" gives tokio), then the first
/// mention ("zod with react" gives zod) unless a later name extends it ("drizzle ... drizzle-kit"). Aliases made of
/// ordinary words need corroborating context. `raw` is the original query: capitalisation and quotes there count as
/// evidence that an ordinary word is used as a name.
pub fn detect_library(text: &str, raw: &str) -> Option<DetectedLibrary> {
    let tokens = tokenize(&crate::util::lower(text));
    let mut hits = collect_hits(&tokens);
    hits.sort_by(|a, b| {
        b.words
            .len()
            .cmp(&a.words.len())
            .then(is_language(a.entry).cmp(&is_language(b.entry)))
            .then(a.weak.cmp(&b.weak))
            .then(a.start.cmp(&b.start))
    });
    let mut corroborated = corroborator(&tokens, raw);
    let mut accept = |h: &Hit| !h.weak || corroborated(h);
    let first = hits.iter().find(|h| accept(h))?;
    let prefix = format!("{}-", first.key);
    let best = hits.iter().find(|h| h.key.starts_with(&prefix) && accept(h)).unwrap_or(first);
    Some(DetectedLibrary {
        id: best.entry["id"].as_str().unwrap_or_default().to_string(),
        name: best.entry["name"].as_str().unwrap_or_default().to_string(),
        alias: best.key.clone(),
        surface: best.words.join(" "),
    })
}
