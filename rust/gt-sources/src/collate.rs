//! `a.localeCompare(b)` as V8 runs it (ICU root collation, strength tertiary, punctuation not
//! ignored, lowercase before uppercase), for the ASCII text the registry ids are made of: the
//! fixture tests/fixtures/collate.json holds the order node produced.

use std::cmp::Ordering;

/// Printable ASCII in ICU primary order; letters sort case-insensitively at this level.
const PRIMARY: &str = " _-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$0123456789abcdefghijklmnopqrstuvwxyz";

fn primary(c: char) -> u32 {
    let lower = c.to_ascii_lowercase();
    match PRIMARY.find(lower) {
        // INFALLIBLE: PRIMARY is ASCII, so a byte offset is a char index.
        Some(i) => i as u32,
        // shortcut: text outside printable ASCII sorts after it by code point, ids are ASCII
        None => 1000 + u32::from(c),
    }
}

/// `a.localeCompare(b)` as an ordering.
pub fn locale_compare(a: &str, b: &str) -> Ordering {
    let by_primary = a.chars().map(primary).cmp(b.chars().map(primary));
    // Same letters: the first difference in case decides, lowercase first.
    by_primary.then_with(|| {
        a.chars()
            .map(|c| c.is_ascii_uppercase())
            .cmp(b.chars().map(|c| c.is_ascii_uppercase()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn fixture() -> Value {
        serde_json::from_str(include_str!("../tests/fixtures/collate.json"))
            .unwrap_or_else(|e| panic!("collate.json does not parse: {e}"))
    }

    fn sorted(list: &Value) -> (Vec<String>, Vec<String>) {
        let want: Vec<String> = list
            .as_array()
            .unwrap_or_else(|| panic!("fixture list"))
            .iter()
            .map(|s| s.as_str().unwrap_or_default().to_owned())
            .collect();
        let mut got: Vec<String> = want.iter().rev().cloned().collect();
        got.sort_by(|a, b| locale_compare(a, b));
        (got, want)
    }

    #[test]
    fn printable_ascii_sorts_as_icu_does() {
        let (got, want) = sorted(&fixture()["ascii"]);
        assert_eq!(got.concat(), want.concat());
    }

    #[test]
    fn every_registry_id_sorts_as_icu_does() {
        let (got, want) = sorted(&fixture()["ids"]);
        assert_eq!(got.len(), 795);
        assert_eq!(got, want);
    }

    #[test]
    fn synthetic_strings_sort_as_icu_does() {
        let (got, want) = sorted(&fixture()["synthetic"]);
        assert!(want.len() > 1500);
        assert_eq!(got, want);
    }

    #[test]
    fn case_only_pairs_put_lowercase_first() {
        assert_eq!(locale_compare("a-b", "A-b"), Ordering::Less);
        assert_eq!(locale_compare("a-B", "A-b"), Ordering::Less);
        assert_eq!(locale_compare("aA", "Aa"), Ordering::Less);
        assert_eq!(locale_compare("Aa", "ab"), Ordering::Less);
        assert_eq!(locale_compare("x", "x"), Ordering::Equal);
        assert_eq!(locale_compare("a", "a-"), Ordering::Less);
    }
}
