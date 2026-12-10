//! src/utils/comment-map.ts: where block comments sit in a file, and which files the patterns skip.

use gt_core::rx::{Rx, fixed};
use std::sync::LazyLock;

static SKIP_FILE: LazyLock<Rx> = LazyLock::new(|| {
    fixed(
        r"(?:\.test\.[jt]sx?|\.spec\.[jt]sx?|\.d\.ts|__tests__[/\\]|\.stories\.[jt]sx?)$",
        "",
    )
});

/// SKIP_FILE_RE.test(path).
pub fn skip_file(path: &[u16]) -> bool {
    SKIP_FILE.test(path)
}

/// CommentMap: sorted, disjoint inclusive ranges of block comments.
pub struct CommentMap {
    ranges: Vec<(usize, usize)>,
}

impl CommentMap {
    pub fn has(&self, pos: usize) -> bool {
        self.ranges
            .binary_search_by(|&(lo, hi)| {
                if pos < lo {
                    std::cmp::Ordering::Greater
                } else if pos > hi {
                    std::cmp::Ordering::Less
                } else {
                    std::cmp::Ordering::Equal
                }
            })
            .is_ok()
    }

    pub fn size(&self) -> usize {
        self.ranges.len()
    }
}

fn find(content: &[u16], needle: [u16; 2], from: usize) -> Option<usize> {
    content
        .get(from..)?
        .windows(2)
        .position(|w| w == needle)
        .map(|p| p + from)
}

/// buildCommentMap: string literals and `//` comments are skipped so a quoted glob cannot open a bogus range.
pub fn build_comment_map(content: &[u16]) -> CommentMap {
    let (slash, star, newline) = (u16::from(b'/'), u16::from(b'*'), u16::from(b'\n'));
    let at = |i: usize| content.get(i).copied();
    let mut ranges = Vec::new();
    let mut i = 0;
    while i < content.len() {
        let ch = content[i];
        if [u16::from(b'"'), u16::from(b'\''), u16::from(b'`')].contains(&ch) {
            i += 1;
            while i < content.len() {
                if content[i] == u16::from(b'\\') {
                    i += 2;
                    continue;
                }
                if content[i] == ch {
                    i += 1;
                    break;
                }
                i += 1;
            }
            continue;
        }
        if ch == slash && at(i + 1) == Some(slash) {
            i = content[i..]
                .iter()
                .position(|c| *c == newline)
                .map_or(content.len(), |p| p + i);
            continue;
        }
        if ch == slash && at(i + 1) == Some(star) {
            let stop = find(content, [star, slash], i + 2).map_or(content.len() - 1, |end| end + 1);
            ranges.push((i, stop));
            i = stop + 1;
            continue;
        }
        i += 1;
    }
    CommentMap { ranges }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gt_core::s16::u;

    #[test]
    fn block_comments_become_ranges() {
        let map = build_comment_map(&u("a /* x */ b\n/* open"));
        assert_eq!(map.size(), 2);
        assert!(map.has(2) && map.has(8) && !map.has(9) && map.has(14) && map.has(18));
    }

    #[test]
    fn quoted_globs_and_line_comments_open_no_range() {
        assert_eq!(
            build_comment_map(&u(r#"x = "**/*.ts" // a /* b"#)).size(),
            0
        );
        assert_eq!(build_comment_map(&u("'it\\'s /* no */'")).size(), 0);
    }

    #[test]
    fn test_and_declaration_files_are_skipped() {
        for p in [
            "a.test.ts",
            "a.spec.jsx",
            "x.d.ts",
            "a.stories.tsx",
            "src/__tests__/",
        ] {
            assert!(skip_file(&u(p)), "{p}");
        }
        // the end anchor covers every alternative: a file inside __tests__/ is not skipped
        for p in ["src/a.ts", "a.test.ts.bak", "src/__tests__/a.ts"] {
            assert!(!skip_file(&u(p)), "{p}");
        }
    }
}
