//! `src/services/search/registry-match.ts`: the registry libraries a freeform query names.

use crate::intent::detect::residual_topic;
use crate::intent::library_detect::detect_library;
use crate::util::lower;
use gt_core::intent_tables::FUNCTION_WORDS;
use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, u};
use gt_sources::fuzzy_search;
use gt_sources::intent_hints::generic_words;
use serde_json::Value;
use std::sync::LazyLock;

/// `RegistryMatch`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryMatch {
    pub id: String,
    /// The query with the library's own words removed: what to look up in its docs.
    pub topic: String,
}

struct Patterns {
    name_mark: Rx,
    capital: Rx,
    parts: Rx,
    words: Rx,
    quotes: Rx,
}

static P: LazyLock<Patterns> = LazyLock::new(|| Patterns {
    name_mark: fixed(r#"[./@"'`]"#, ""),
    capital: fixed(r"[A-Z]", ""),
    parts: fixed(r"[\s_-]+", ""),
    words: fixed(r"[\s,]+", ""),
    quotes: fixed(r#"^["'`]+|["'`]+$"#, "g"),
});

fn text_of(entry: &Value, field: &str) -> String {
    entry[field].as_str().unwrap_or_default().to_string()
}

fn is_exactly(entry: &Value, phrase: &str) -> bool {
    let aliases = entry["aliases"].as_array().map(Vec::as_slice).unwrap_or_default();
    [entry["id"].as_str(), entry["name"].as_str()]
        .into_iter()
        .chain(aliases.iter().map(Value::as_str))
        .flatten()
        .any(|n| lower(n) == phrase)
}

/// Same weak-word rule as library-detect: an alias made only of ordinary words ("rich", "next", "tracing") is plain
/// English unless the query writes it as a name: quoted, dotted, scoped, or capitalised mid-sentence.
fn is_plain_words(raw: &str, at_start: bool) -> bool {
    let units = u(raw);
    let checked = if at_start { units.get(1..).unwrap_or_default() } else { &units[..] };
    if P.name_mark.test(&units) || P.capital.test(checked) {
        return false;
    }
    P.parts
        .split(&s16::lower(&units))
        .into_iter()
        .map(s16::string)
        .all(|p| p.is_empty() || generic_words().has(&p) || FUNCTION_WORDS.contains(&p))
}

/// `registryMatches`: fuzzySearch scores the WHOLE query as a substring of a name or alias, so "supabase row level
/// security" matched nothing. When it finds nothing, a word pair or single word that is exactly a library name or alias
/// picks the library, and the other words become the topic.
pub fn registry_matches(query: &str) -> Vec<RegistryMatch> {
    // gt_dispatch's detector first: it ranks a library over the language it is written in.
    if let Some(named) = detect_library(query, query) {
        let topic = residual_topic(query, std::slice::from_ref(&named.surface)).unwrap_or_else(|| query.to_string());
        return vec![RegistryMatch { id: named.id, topic }];
    }
    let whole = fuzzy_search(query, Some(3.0), None);
    if !whole.is_empty() {
        return whole.iter().map(|e| RegistryMatch { id: text_of(e, "id"), topic: query.to_string() }).collect();
    }
    let text = u(query);
    let words: Vec<String> = P.words.split(&text).into_iter().filter(|w| !w.is_empty()).map(s16::string).collect();
    for n in [2, 1] {
        for i in 0..(words.len() + 1).saturating_sub(n) {
            let slice = &words[i..i + n];
            if is_plain_words(&slice.join(" "), i == 0) {
                continue;
            }
            let trimmed: Vec<String> = slice.iter().map(|w| s16::string(&P.quotes.replace_all_lit(&u(w), &[]))).collect();
            let phrase = lower(&trimmed.join(" "));
            // 90 = exact alias score; the exactness check drops stacked partial hits.
            if let Some(entry) = fuzzy_search(&phrase, Some(3.0), Some(90.0)).into_iter().find(|e| is_exactly(e, &phrase)) {
                let rest = [&words[..i], &words[i + n..]].concat().join(" ");
                let topic = if rest.is_empty() { query.to_string() } else { rest };
                return vec![RegistryMatch { id: text_of(entry, "id"), topic }];
            }
        }
    }
    Vec::new()
}
