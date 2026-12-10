//! `assemblePages` of `src/services/deep-fetch-pages.ts`: pages as one text, repeated paragraphs shown once.

use super::Page;
use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, U, u};
use gt_core::scan16_lines::fence_lines;
use std::sync::LazyLock;

/// `simpleHash`: `hash * 31 + unit` over the UTF-16 units, wrapping at 32 bits.
fn simple_hash(text: &[u16]) -> i32 {
    text.iter().fold(0i32, |hash, unit| {
        hash.wrapping_shl(5)
            .wrapping_sub(hash)
            .wrapping_add(i32::from(*unit))
    })
}

static PARAGRAPH_GAP: LazyLock<Rx> = LazyLock::new(|| fixed(r"\n{2,}", ""));

/// Code fences span blank lines: their pieces are rejoined so a code block dedups whole or not at all. Dropping
/// one repeated piece unbalanced every fence after it.
fn blocks(content: &[u16]) -> Vec<U> {
    let mut out: Vec<U> = Vec::new();
    let mut open = false;
    for para in PARAGRAPH_GAP.split(content) {
        match out.last_mut().filter(|_| open) {
            Some(last) => {
                last.extend(u("\n\n"));
                last.extend_from_slice(para);
            }
            None => out.push(para.to_vec()),
        }
        if fence_lines(para) % 2 == 1 {
            open = !open;
        }
    }
    out
}

/// `assemblePages`: the pages as one text, each under a `## Source:` heading, a paragraph of 50 units or more
/// shown once across all of them.
pub fn assemble_pages(pages: &[Page]) -> String {
    let mut seen: Vec<i32> = Vec::new();
    let sections: Vec<U> = pages
        .iter()
        .map(|page| {
            let unique: Vec<U> = blocks(&u(&page.content))
                .into_iter()
                .filter(|para| {
                    if para.len() < 50 {
                        return true;
                    }
                    let hash = simple_hash(s16::trim(para));
                    if seen.contains(&hash) {
                        return false;
                    }
                    seen.push(hash);
                    true
                })
                .collect();
            let refs: Vec<&[u16]> = unique.iter().map(Vec::as_slice).collect();
            [
                u(&format!("## Source: {}\n\n", page.url)),
                s16::join(&refs, "\n\n"),
            ]
            .concat()
        })
        .collect();
    let refs: Vec<&[u16]> = sections.iter().map(Vec::as_slice).collect();
    s16::string(&s16::join(&refs, "\n\n---\n\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(content: &str, url: &str) -> Page {
        Page {
            content: content.to_string(),
            url: url.to_string(),
        }
    }

    #[test]
    fn the_hash_is_the_java_style_32_bit_hash() {
        assert_eq!(simple_hash(&u("")), 0);
        assert_eq!(simple_hash(&u("a")), 97);
        assert_eq!(simple_hash(&u("hello")), 99_162_322);
        assert_eq!(
            simple_hash(&u("hello world, this wraps around the 32 bit range")),
            -556_284_246
        );
        assert_eq!(simple_hash(&u("\u{1F600} emoji")), -1_572_615_351);
    }

    #[test]
    fn fences_with_blank_lines_stay_whole_and_repeated_paragraphs_show_once() {
        let long = "x".repeat(60);
        let first = format!("# A\n\n{long}\n\n```js\none\n\ntwo\n```\n\ntail");
        let second = format!("{long}\n\nnew paragraph");
        let text = assemble_pages(&[page(&first, "https://a/1"), page(&second, "https://a/2")]);
        assert_eq!(
            text,
            format!(
                "## Source: https://a/1\n\n# A\n\n{long}\n\n```js\none\n\ntwo\n```\n\ntail\n\n---\n\n## Source: https://a/2\n\nnew paragraph"
            )
        );
        assert_eq!(assemble_pages(&[]), "");
    }
}
