//! String.prototype.localeCompare for the default ICU collation, ASCII exact.

use std::cmp::Ordering;

/// ASCII punctuation, symbols and digits in ICU root order: whitespace first, then these.
const ORDER: &str = "\t\n\u{b}\u{c}\r _-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$0123456789";

/// (primary weight, upper case) per character; None for the ignorable ASCII controls.
fn key(c: char) -> Option<(u32, bool)> {
    if let Some(i) = ORDER.find(c) {
        return Some((i as u32, false));
    }
    if c.is_ascii_alphabetic() {
        return Some((
            100 + u32::from(c.to_ascii_lowercase()) - u32::from('a'),
            c.is_ascii_uppercase(),
        ));
    }
    // shortcut: outside ASCII the order is by code point after the letters, not ICU's; upgrade with ICU4X when a label needs it
    (!c.is_ascii()).then_some((1000 + u32::from(c), false))
}

pub fn locale_compare(a: &str, b: &str) -> Ordering {
    let (ka, kb): (Vec<_>, Vec<_>) = (
        a.chars().filter_map(key).collect(),
        b.chars().filter_map(key).collect(),
    );
    let primary = ka.iter().map(|k| k.0).cmp(kb.iter().map(|k| k.0));
    primary.then_with(|| ka.iter().map(|k| k.1).cmp(kb.iter().map(|k| k.1)))
}
