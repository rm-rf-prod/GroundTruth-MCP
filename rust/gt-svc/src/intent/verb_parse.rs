//! The argument parsing behind `routeVerb` (`src/services/intent/verb-routes.ts`): versions, compare sides, compat
//! features and batch names.

use super::detect::resolves;
use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, u};
use gt_registry::lookup_alias;
use std::sync::LazyLock;

struct Patterns {
    any_version: Rx,
    after_version: Rx,
    v_version: Rx,
    compare: Rx,
    compat_words: Rx,
    spaces: Rx,
    split_batch: Rx,
    batch_junk: Rx,
}

static P: LazyLock<Patterns> = LazyLock::new(|| Patterns {
    any_version: fixed(r"\bv?\d+(?:\.\d+)*\b", ""),
    after_version: fixed(r"^\s+v?(\d+(?:\.\d+)*)\b", ""),
    v_version: fixed(r"\bv(\d+(?:\.\d+)*)\b", "i"),
    compare: fixed(r"([\w@/.-]+)\s+(?:vs\.?|versus|or|and|with)\s+([\w@/.-]+)", "i"),
    compat_words: fixed(
        r"\b(?:does|do|can\s+i\s+use|browsers?|supports?|supported|compatibility|works?|caniuse|which|chrome|firefox|safari|edge|opera|in|on)\b",
        "g",
    ),
    spaces: fixed(r"\s+", "g"),
    split_batch: fixed(r"[\s,]+", ""),
    batch_junk: fixed(r"[^\w@/.-]", "g"),
});

/// `/\bv?\d+(?:\.\d+)*\b/.test(raw)`.
pub fn mentions_version(raw: &str) -> bool {
    P.any_version.test(&u(raw))
}

/// The version after the library mention ("react 19", "next v15.1"), else a "v15" token anywhere.
pub fn changelog_version(raw: &str, surface: &str) -> Option<String> {
    let lowered = crate::util::lower(raw);
    let after = lowered.split(&crate::util::lower(surface)).nth(1).unwrap_or_default();
    let after = u(after);
    let group = |rx: &Rx, text: &[u16]| rx.find(text, 0).and_then(|m| m.get(text, 1).map(s16::string));
    group(&P.after_version, &after).or_else(|| group(&P.v_version, &u(raw)))
}

/// Both sides of "X vs Y" when each resolves to a library.
pub fn compare_sides(raw: &str) -> Option<[String; 2]> {
    let text = u(raw);
    let m = P.compare.find(&text, 0)?;
    let (left, right) = (s16::string(m.get(&text, 1)?), s16::string(m.get(&text, 2)?));
    (!left.is_empty() && !right.is_empty() && resolves(&left) && resolves(&right)).then_some([left, right])
}

/// The feature a compatibility question is about, when no topic names it.
pub fn compat_feature(text: &str) -> String {
    let stripped = P.compat_words.replace_all_lit(&u(text), &u(" "));
    let squeezed = P.spaces.replace_all_lit(&stripped, &u(" "));
    s16::string(s16::trim(&squeezed))
}

/// `text.split(/\s+/)[0] ?? ""`.
pub fn first_word(text: &str) -> String {
    let text = u(text);
    P.spaces.split(&text).first().map(|w| s16::string(w)).unwrap_or_default()
}

/// The words of a batch request that are registry names.
pub fn batch_names(text: &str) -> Vec<String> {
    let text = u(text);
    P.split_batch
        .split(&text)
        .into_iter()
        .map(|t| P.batch_junk.replace_all_lit(t, &[]))
        .map(|t| s16::string(&t))
        .filter(|t| (2..=60).contains(&crate::util::js_len(t)) && lookup_alias(t).is_some())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_follow_the_mention() {
        assert!(mentions_version("upgrade react to 19") && !mentions_version("upgrade react"));
        assert_eq!(changelog_version("what's new in React 19", "react").as_deref(), Some("19"));
        assert_eq!(changelog_version("next v15.1 notes", "zzz").as_deref(), Some("15.1"));
        assert_eq!(changelog_version("release notes for react", "react"), None);
    }

    #[test]
    fn compare_needs_two_known_libraries() {
        assert_eq!(compare_sides("react vs vue"), Some(["react".to_string(), "vue".to_string()]));
        assert_eq!(compare_sides("react vs zzzqqq"), None);
        assert_eq!(compare_sides("nothing here"), None);
    }

    #[test]
    fn compat_strips_the_question_words() {
        assert_eq!(compat_feature("does chrome support css grid"), "css grid");
        assert_eq!(compat_feature("browsers"), "");
        assert_eq!(first_word("react docs"), "react");
        assert_eq!(first_word(""), "");
    }

    #[test]
    fn batch_keeps_registry_names_only() {
        assert_eq!(batch_names("batch lookup react, vue and zzzqqq"), ["react", "vue"]);
        assert!(batch_names("lookup zzzqqq").is_empty());
    }
}
