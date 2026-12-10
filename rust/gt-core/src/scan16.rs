//! Direct scans for the patterns that run over a whole page (evidence, link stripping, fences). Each one matches
//! exactly what its regex does, leftmost and non-overlapping, and scan16_tests.rs checks that against the matcher.

use super::re_scan::next_one;
use super::s16::{U, is_ws};

fn find(x: &[u16], from: usize, c: u16) -> Option<usize> {
    (from <= x.len()).then(|| next_one(x, from, c)).flatten()
}

/// `x.replace(/([a-z0-9])([A-Z])/g, "$1 $2")`.
pub fn split_humps(x: &[u16]) -> U {
    let mut out = U::with_capacity(x.len() + x.len() / 16);
    let (mut done, mut i) = (0, 0);
    while i + 1 < x.len() {
        if matches!(x[i + 1], 65..=90) && matches!(x[i], 97..=122 | 48..=57) {
            out.extend_from_slice(&x[done..=i]);
            out.push(32);
            // The capital starts the next copied run; the match consumed it, so the scan resumes after it.
            (done, i) = (i + 1, i + 2);
        } else {
            i += 1;
        }
    }
    out.extend_from_slice(&x[done..]);
    out
}

/// `x.replace(/\]\([^)]*\)/g, "]")`.
pub fn strip_link_targets(x: &[u16]) -> U {
    let mut out = U::with_capacity(x.len());
    let (mut i, mut copied) = (0, 0);
    while let Some(s) = find(x, i, 93) {
        i = s + 1;
        if x.get(i) == Some(&40) {
            // With no `)` left, no later `](` can close either.
            let Some(e) = find(x, i + 1, 41) else { break };
            out.extend_from_slice(&x[copied..=s]);
            (copied, i) = (e + 1, e + 1);
        }
    }
    out.extend_from_slice(&x[copied..]);
    out
}

/// `x.replace(/\[[^\]]*\]\([^)]*\)/g, "")`.
pub fn strip_md_links(x: &[u16]) -> U {
    let mut out = U::with_capacity(x.len());
    let (mut i, mut copied) = (0, 0);
    while let Some(s) = find(x, i, 91) {
        // `[^\]]*` stops at the first `]`, so every `[` before it fails the same way.
        let Some(q) = find(x, s + 1, 93) else { break };
        i = q + 1;
        if x.get(i) == Some(&40) {
            let Some(e) = find(x, i + 1, 41) else { break };
            out.extend_from_slice(&x[copied..s]);
            (copied, i) = (e + 1, e + 1);
        }
    }
    out.extend_from_slice(&x[copied..]);
    out
}

/// The end of `https?:\/\/\S+` starting at `s`.
fn url_end(x: &[u16], s: usize) -> Option<usize> {
    if x.get(s..s + 4)? != [104, 116, 116, 112] {
        return None;
    }
    let mut p = s + 4;
    if x.get(p) == Some(&115) {
        p += 1;
    }
    if x.get(p..p + 3)? != [58, 47, 47] {
        return None;
    }
    p += 3;
    let n = x[p..].iter().take_while(|&&c| !is_ws(c)).count();
    (n > 0).then_some(p + n)
}

/// `x.replace(/https?:\/\/\S+/g, with)`.
pub fn strip_bare_urls(x: &[u16], with: &[u16]) -> U {
    let mut out = U::with_capacity(x.len());
    let (mut i, mut copied) = (0, 0);
    while let Some(s) = find(x, i, 104) {
        match url_end(x, s) {
            Some(end) => {
                out.extend_from_slice(&x[copied..s]);
                out.extend_from_slice(with);
                (copied, i) = (end, end);
            }
            None => i = s + 1,
        }
    }
    out.extend_from_slice(&x[copied..]);
    out
}

fn fence_from(x: &[u16], from: usize) -> Option<usize> {
    let mut i = from;
    while let Some(p) = find(x, i, 96) {
        if x.get(p + 1) == Some(&96) && x.get(p + 2) == Some(&96) {
            return Some(p);
        }
        i = p + 1;
    }
    None
}

/// The (start, end) of the first `limit` matches of `/```[\s\S]*?```/g`.
pub fn fence_blocks(x: &[u16], limit: usize) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut i = 0;
    while out.len() < limit
        && let Some(s) = fence_from(x, i)
    {
        let Some(e) = fence_from(x, s + 3) else { break };
        out.push((s, e + 3));
        i = e + 3;
    }
    out
}

#[cfg(test)]
#[path = "scan16_tests.rs"]
mod tests;
