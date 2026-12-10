//! JS string operations on UTF-16 code units: trim, case, search and the hand-off back to JS.

pub use super::s16_conv::{lower, string, string_exact, u};
use crate::js;
use serde_json::Value;

pub type U = Vec<u16>;

/// Back to JS exactly, a lone surrogate from a cut included.
pub fn out(x: &[u16]) -> Value {
    js::utf16_string(x)
}

/// JS WhiteSpace and LineTerminator (what trim and the regex class s agree on).
pub fn is_ws(c: u16) -> bool {
    matches!(c, 9..=13 | 32 | 0xA0 | 0x1680 | 0x2000..=0x200A | 0x2028 | 0x2029 | 0x202F | 0x205F | 0x3000 | 0xFEFF)
}

pub fn trim_start(x: &[u16]) -> &[u16] {
    let n = x.iter().take_while(|c| is_ws(**c)).count();
    &x[n..]
}

pub fn trim_end(x: &[u16]) -> &[u16] {
    let n = x.iter().rev().take_while(|c| is_ws(**c)).count();
    &x[..x.len() - n]
}

pub fn trim(x: &[u16]) -> &[u16] {
    trim_end(trim_start(x))
}

pub fn starts_with(x: &[u16], p: &str) -> bool {
    let p = u(p);
    x.starts_with(&p)
}

pub fn ends_with(x: &[u16], p: &str) -> bool {
    let p = u(p);
    x.ends_with(&p)
}

pub fn index_of(x: &[u16], needle: &str, from: usize) -> Option<usize> {
    crate::utf16::index_of(x, &u(needle), from)
}

pub fn includes(x: &[u16], needle: &str) -> bool {
    index_of(x, needle, 0).is_some()
}

/// slice(0, n) clamped.
pub fn head(x: &[u16], n: usize) -> &[u16] {
    &x[..n.min(x.len())]
}

/// The split of a string on a literal separator, as JS split(sep) with a non-empty separator.
pub fn split_lit<'a>(x: &'a [u16], sep: &str) -> Vec<&'a [u16]> {
    let sep = u(sep);
    let mut parts = Vec::new();
    let mut last = 0;
    let mut i = 0;
    while let Some(p) = crate::re_scan::next_one(x, i, sep[0]) {
        if p + sep.len() > x.len() {
            break;
        }
        if x[p..p + sep.len()] == sep[..] {
            parts.push(&x[last..p]);
            i = p + sep.len();
            last = i;
        } else {
            i = p + 1;
        }
    }
    parts.push(&x[last..]);
    parts
}

pub fn join(parts: &[&[u16]], sep: &str) -> U {
    let sep = u(sep);
    let mut out = U::new();
    for (i, p) in parts.iter().enumerate() {
        if i > 0 {
            out.extend_from_slice(&sep);
        }
        out.extend_from_slice(p);
    }
    out
}

#[cfg(test)]
#[path = "s16_tests.rs"]
mod tests;
