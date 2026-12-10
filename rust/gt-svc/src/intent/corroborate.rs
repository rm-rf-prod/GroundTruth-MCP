//! `src/services/intent/corroborate.ts`: evidence that an alias made of ordinary words ("click", "rich", "next") is used
//! as a library name in this query rather than as plain English.

use super::library_detect::{Entry, Hit};
use crate::util::{js_len, lower};
use gt_core::intent_tables::FUNCTION_WORDS;
use gt_core::rx::{Rx, escape, fixed};
use gt_core::s16::{self, u};
use gt_registry::lookup_alias;
use gt_sources::intent_hints::{ecosystem_languages, generic_words, intent_words, library_anchors};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

static VERSION: LazyLock<Rx> = LazyLock::new(|| fixed(r"^v?\d+(?:\.\d+)*(?:\.x)?$", ""));
static VOCAB_SPLIT: LazyLock<Rx> = LazyLock::new(|| fixed(r"[^a-z0-9+#]+", ""));
static VOCAB: LazyLock<Mutex<HashMap<usize, Arc<HashSet<String>>>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

/// Plural-insensitive compare: "lockfile" matches "lockfiles", "class" keeps its "ss" (`w.replace(/(?<!s)s$/, "")`).
fn stem(word: &str) -> &str {
    match word.strip_suffix('s') {
        Some(rest) if !rest.ends_with('s') => rest,
        _ => word,
    }
}

/// Distinctive words from an entry's own metadata ("lockfiles" for uv, "markdown" for marked), cached per entry.
fn entry_vocabulary(entry: Entry) -> Arc<HashSet<String>> {
    let key = std::ptr::from_ref(entry) as usize;
    let mut cache = VOCAB.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(found) = cache.get(&key) {
        return Arc::clone(found);
    }
    let text_of = |field: &str| entry[field].as_str().unwrap_or_default().to_string();
    let list_of = |field: &str| -> Vec<String> {
        entry[field].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect()).unwrap_or_default()
    };
    let parts: Vec<String> =
        [text_of("name"), text_of("description")].into_iter().chain(list_of("tags")).chain(list_of("aliases")).collect();
    let joined = lower(&parts.join(" "));
    let words: HashSet<String> = VOCAB_SPLIT
        .split(&u(&joined))
        .into_iter()
        .map(s16::string)
        .filter(|w| js_len(w) >= 3 && !generic_words().has(w) && !FUNCTION_WORDS.contains(w))
        .map(|w| stem(&w).to_string())
        .collect();
    let found = Arc::new(words);
    cache.insert(key, Arc::clone(&found));
    found
}

/// Written as a name in the original query: `quoted`, or Capitalised mid-sentence.
fn named_in_raw(raw: &str, words: &[String]) -> bool {
    let body = words.iter().map(|w| s16::string(&escape(&u(w)))).collect::<Vec<_>>().join(r"[\s_-]+");
    // INFALLIBLE: the words are escaped, so both patterns compile; a failure would be a matcher bug.
    let (Ok(quoted), Ok(bare)) =
        (Rx::try_new(&format!("[`'\"]{body}[`'\"]"), "i"), Rx::try_new(&format!(r"(?<![\w]){body}(?![\w])"), "gi"))
    else {
        return false;
    };
    let text = u(raw);
    if quoted.test(&text) {
        return true;
    }
    bare.all(&text).iter().any(|m| {
        let found = &text[m.start()..m.end()];
        let first = found.first().copied().unwrap_or_default();
        if s16::lower(&[first]) == [first] {
            return false;
        }
        let before = s16::trim_end(&text[..m.start()]);
        !before.is_empty() && !matches!(before.last().copied(), Some(c) if [46, 33, 63, 58].contains(&c))
    })
}

/// Checks that do not depend on where the alias sits, so they are memoised per phrase.
fn context_supports(hit: &Hit, tokens: &[String], raw: &str) -> bool {
    // A multi-word alias that extends one of the entry's own names is a product name ("ray serve", "effect-ts").
    let parts: Vec<&str> = hit.words.iter().flat_map(|w| w.split('-')).collect();
    if parts.len() > 1 && parts.iter().any(|p| lookup_alias(p).is_some_and(|e| std::ptr::eq(e, hit.entry))) {
        return true;
    }
    let others: Vec<&String> = tokens.iter().filter(|t| !hit.words.contains(t)).collect();
    let languages: Vec<&str> = hit.entry["language"].as_array().map(|a| a.iter().filter_map(|v| v.as_str()).collect()).unwrap_or_default();
    if others.iter().any(|t| ecosystem_languages(t).is_some_and(|ls| ls.iter().any(|l| languages.contains(&l.as_str())))) {
        return true;
    }
    let content: Vec<&String> = others.into_iter().filter(|t| !FUNCTION_WORDS.contains(*t)).collect();
    if !content.is_empty() && content.iter().all(|t| intent_words().has(t)) {
        return true;
    }
    let vocab = entry_vocabulary(hit.entry);
    let own_stems: HashSet<&str> = hit.words.iter().map(|w| stem(w)).collect();
    if content.iter().any(|t| js_len(t) >= 3 && !generic_words().has(t) && !own_stems.contains(stem(t)) && vocab.contains(stem(t))) {
        return true;
    }
    named_in_raw(raw, &hit.words)
}

/// `corroborator`: builds a check for one query. True when the query gives an ordinary-word alias a reason to be read
/// as a name: a registered brand-plus-qualifier phrase, an ecosystem word that matches the entry's language, an adjacent
/// "library" or "package" anchor, a version number, a distinctive word from the entry's own metadata, name-style writing
/// in the raw query, or nothing else but request words. Memoised per entry and phrase.
pub fn corroborator<'a>(tokens: &'a [String], raw: &'a str) -> impl FnMut(&Hit) -> bool + 'a {
    let mut memo: HashMap<String, bool> = HashMap::new();
    move |hit| {
        let end = hit.start + hit.words.len();
        let at = |i: Option<usize>| i.and_then(|i| tokens.get(i)).map_or("", String::as_str);
        if library_anchors().has(at(hit.start.checked_sub(1))) || library_anchors().has(at(Some(end))) {
            return true;
        }
        if VERSION.test(&u(at(Some(end)))) || VERSION.test(&u(at(Some(end + 1)))) {
            return true;
        }
        let key = format!("{} {}", hit.entry["id"].as_str().unwrap_or_default(), hit.words.join(" "));
        *memo.entry(key).or_insert_with(|| context_supports(hit, tokens, raw))
    }
}
