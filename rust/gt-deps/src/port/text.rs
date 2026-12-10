//! Small JS string and regex helpers the manifest parsers share, on UTF-16 text.

use gt_core::rx::Rx;
use gt_core::s16::{self, U};

/// text.split("\n").
pub fn lines(t: &[u16]) -> Vec<&[u16]> {
    s16::split_lit(t, "\n")
}

/// Capture group 1 of the first match of `rx`, None when it does not match.
pub fn cap(rx: &Rx, t: &[u16]) -> Option<U> {
    rx.find(t, 0)?.get(t, 1).map(<[u16]>::to_vec)
}

/// `cap` read as an if condition: an empty capture counts as no match.
pub fn cap_truthy(rx: &Rx, t: &[u16]) -> Option<U> {
    cap(rx, t).filter(|c| !c.is_empty())
}

/// path.split("/").at(-1): the text after the last slash.
pub fn last_segment(p: &[u16]) -> U {
    match p.iter().rposition(|c| *c == 47) {
        Some(i) => p[i + 1..].to_vec(),
        None => p.to_vec(),
    }
}

/// [...new Set(items)]: first occurrences, in order.
pub fn dedupe(items: Vec<U>) -> Vec<U> {
    let mut seen = std::collections::HashSet::new();
    items
        .into_iter()
        .filter(|i| seen.insert(i.clone()))
        .collect()
}

/// The text before the first unit `stop` accepts (split(...)[0]).
pub fn before(t: &[u16], stop: impl Fn(u16) -> bool) -> &[u16] {
    &t[..t.iter().position(|c| stop(*c)).unwrap_or(t.len())]
}

pub use gt_core::s16::starts_with as starts;
