//! The JS string operations the pattern tests use, on UTF-16 text.

use gt_core::rx::Rx;
use gt_core::s16::{self, U, u};
use gt_core::utf16;

pub(super) use gt_core::s16::trim;

/// `x.slice(start, end)` for non-negative bounds.
pub(super) fn slice(x: &[u16], start: usize, end: usize) -> &[u16] {
    utf16::slice_units(x, start, end)
}

/// `x.includes(needle)`.
pub(super) fn has(x: &[u16], needle: &str) -> bool {
    s16::includes(x, needle)
}

/// `x.includes(needle, from)`.
pub(super) fn has_from(x: &[u16], needle: &str, from: usize) -> bool {
    s16::index_of(x, needle, from).is_some()
}

/// `x.trim().startsWith(prefix)`.
pub(super) fn starts_trimmed(x: &[u16], prefix: &str) -> bool {
    s16::starts_with(s16::trim(x), prefix)
}

/// `x.search(re)`: the offset of the first match.
pub(super) fn search(re: &Rx, x: &[u16]) -> Option<usize> {
    re.find(x, 0).map(|m| m.start())
}

/// `x.lastIndexOf(needle, from)`: the last match that starts at or before `from`.
pub(super) fn last_index_of(x: &[u16], needle: &str, from: usize) -> Option<usize> {
    let needle = u(needle);
    let last_start = x.len().checked_sub(needle.len())?;
    (0..=from.min(last_start))
        .rev()
        .find(|&i| x[i..i + needle.len()] == needle[..])
}

/// `lines.slice(start, end).join(sep)` for non-negative bounds.
pub(super) fn join_lines(lines: &[&[u16]], start: usize, end: usize, sep: &str) -> U {
    let end = end.min(lines.len());
    s16::join(&lines[start.min(end)..end], sep)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last_index_of_follows_js() {
        let x = u("useEffect a useEffect b");
        assert_eq!(last_index_of(&x, "useEffect", 100), Some(12));
        assert_eq!(last_index_of(&x, "useEffect", 12), Some(12));
        assert_eq!(last_index_of(&x, "useEffect", 11), Some(0));
        assert_eq!(last_index_of(&x, "useEffect", 0), Some(0));
        assert_eq!(last_index_of(&u("xuseEffect"), "useEffect", 0), None);
        assert_eq!(last_index_of(&u("use"), "useEffect", 5), None);
    }

    #[test]
    fn slices_and_joins_clamp_like_js() {
        let x = u("abcdef");
        assert_eq!(slice(&x, 2, 4), u("cd"));
        assert_eq!(slice(&x, 4, 2), u(""));
        assert_eq!(slice(&x, 3, 99), u("def"));
        assert_eq!(slice(&x, 99, 100), u(""));
        let (a, b, c) = (u("a"), u("b"), u("c"));
        let lines: Vec<&[u16]> = vec![&a, &b, &c];
        assert_eq!(join_lines(&lines, 0, 2, " "), u("a b"));
        assert_eq!(join_lines(&lines, 1, 99, " "), u("b c"));
        assert_eq!(join_lines(&lines, 5, 7, " "), u(""));
        assert_eq!(join_lines(&lines, 2, 1, " "), u(""));
    }

    #[test]
    fn includes_from_and_search() {
        let x = u("Image a src=b");
        assert!(has_from(&x, "src=", 8));
        assert!(!has_from(&x, "src=", 9));
        assert!(!has_from(&x, "src=", 99));
        let re = gt_core::rx::fixed(r"\bImage\b", "");
        assert_eq!(search(&re, &x), Some(0));
        assert_eq!(search(&re, &u("none")), None);
        assert!(starts_trimmed(&u("  // note"), "//"));
        assert!(!starts_trimmed(&u("a // note"), "//"));
    }
}
