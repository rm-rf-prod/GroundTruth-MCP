//! Direct scans for the line patterns of the markdown helpers (headings, lists, fences, link lines); like scan16.rs
//! each matches exactly what its regex does, and scan16_tests.rs checks that against the matcher.

use super::s16::is_ws;

fn is_term(c: u16) -> bool {
    matches!(c, 10 | 13 | 0x2028 | 0x2029)
}

fn skip_ws(x: &[u16], mut i: usize) -> usize {
    while x.get(i).is_some_and(|&c| is_ws(c)) {
        i += 1;
    }
    i
}

fn line_end(x: &[u16], from: usize) -> usize {
    x[from..]
        .iter()
        .position(|&c| is_term(c))
        .map_or(x.len(), |i| from + i)
}

fn is_digit(c: u16) -> bool {
    c.wrapping_sub(48) < 10
}

/// Where the `[^)]+\)` of `(?:https?:\/\/|\/)[^)]+\)` begins, when the unit run at `k` opens with its prefix.
fn target_start(x: &[u16], k: usize) -> Option<usize> {
    let rest = &x[k..];
    let at = if rest.starts_with(&[104, 116, 116, 112, 58, 47, 47]) {
        7
    } else if rest.starts_with(&[104, 116, 116, 112, 115, 58, 47, 47]) {
        8
    } else if rest.first() == Some(&47) {
        1
    } else {
        return None;
    };
    Some(k + at)
}

/// `/^\s*-?\s*\[.+\]\((?:https?:\/\/|\/)[^)]+\)/.test(line)`.
pub fn link_line(x: &[u16]) -> bool {
    let mut p = skip_ws(x, 0);
    if x.get(p) == Some(&45) {
        p = skip_ws(x, p + 1);
    }
    if x.get(p) != Some(&91) {
        return false;
    }
    // `.+` stops before a line terminator, which is never the `]`.
    let stop = line_end(x, p + 1);
    // The first `)` at or after the last target start: later targets start further on, so it is reused until passed.
    let mut close: Option<usize> = None;
    for j in p + 2..stop {
        if x[j] != 93 || x.get(j + 1) != Some(&40) {
            continue;
        }
        let Some(m) = target_start(x, j + 2) else {
            continue;
        };
        if close.is_none_or(|c| c < m) {
            match x[m..].iter().position(|&c| c == 41) {
                Some(i) => close = Some(m + i),
                // No `)` is left for this target or any later one.
                None => return false,
            }
        }
        if close.is_some_and(|c| c > m) {
            return true;
        }
    }
    false
}

/// `/^\s*(?:```|~~~)/.test(line)`.
pub fn is_fence_line(x: &[u16]) -> bool {
    let p = skip_ws(x, 0);
    matches!(x.get(p..p + 3), Some([96, 96, 96] | [126, 126, 126]))
}

/// `text.match(/^[ \t]*(?:```|~~~)/gm).length`.
pub fn fence_lines(x: &[u16]) -> usize {
    let (mut n, mut p) = (0, 0);
    loop {
        let q = p + x[p..].iter().take_while(|&&c| c == 9 || c == 32).count();
        n += usize::from(matches!(
            x.get(q..q + 3),
            Some([96, 96, 96] | [126, 126, 126])
        ));
        match x[p..].iter().position(|&c| is_term(c)) {
            Some(i) => p += i + 1,
            None => return n,
        }
    }
}

/// `text.match(/^[\s]*[-*]|\d+\.\s/gm).length`.
pub fn count_list_items(x: &[u16]) -> usize {
    let (mut n, mut p) = (0, 0);
    // The whitespace run that ended without a bullet: line starts inside it end at the same unit.
    let mut no_bullet_before = 0;
    while p < x.len() {
        if (p == 0 || is_term(x[p - 1])) && p >= no_bullet_before {
            let q = skip_ws(x, p);
            if matches!(x.get(q), Some(42 | 45)) {
                (n, p) = (n + 1, q + 1);
                continue;
            }
            no_bullet_before = q;
        }
        if is_digit(x[p]) {
            let q = p + x[p..].iter().take_while(|&&c| is_digit(c)).count();
            // Every start inside the digit run meets the same unit after it.
            if x.get(q) == Some(&46) && x.get(q + 1).is_some_and(|&c| is_ws(c)) {
                (n, p) = (n + 1, q + 2);
            } else {
                p = q;
            }
            continue;
        }
        p += 1;
    }
    n
}

/// The end of `^#{1,4}\s+.+$` (multiline) at the line start `p`.
fn heading_end(x: &[u16], p: usize) -> Option<usize> {
    let hashes = x[p..].iter().take_while(|&&c| c == 35).count();
    let a = p + hashes;
    let w = skip_ws(x, a);
    if hashes > 4 || w == a {
        return None;
    }
    if w < x.len() {
        return Some(line_end(x, w));
    }
    // The whitespace runs to the end: `\s+` gives units back until `.+` can take one.
    (a + 1..w)
        .rev()
        .find(|&s| !is_term(x[s]))
        .map(|s| line_end(x, s))
}

/// `text.match(/^#{1,4}\s+.+$/gm).length`.
pub fn count_headings(x: &[u16]) -> usize {
    let (mut n, mut p) = (0, 0);
    while p < x.len() {
        if x[p] == 35
            && (p == 0 || is_term(x[p - 1]))
            && let Some(end) = heading_end(x, p)
        {
            (n, p) = (n + 1, end);
            continue;
        }
        p += 1;
    }
    n
}

#[cfg(test)]
#[path = "scan16_lines_tests.rs"]
mod tests;
