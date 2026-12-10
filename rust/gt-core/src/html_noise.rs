//! html/clean.ts: remove the class, id and role marked chrome elements of a page. One pass over
//! the tags of each name pairs every opener with its closer, so a page of thousands of nested
//! noise elements is not rescanned once per opener.
//! shortcut: each distinct noisy tag name still costs one pass over the page (names x page size),
//! upgrade to one shared tokenizer pass if pages with thousands of distinct noisy names matter.

use super::rx::{Rx, fixed};
use super::s16::{self, U};
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

static NOISE_WORD: LazyLock<Rx> = LazyLock::new(|| {
    fixed(
        r"(?:^|[-_])(?:sidebar|cookie|banner|newsletter|popup|modal|ads?|social|share|footer|nav|menu|breadcrumb|toc|table-of-contents)(?:$|[-_])",
        "i",
    )
});
static MODIFIER: LazyLock<Rx> =
    LazyLock::new(|| fixed(r"(?:^|[-_])(?:has|with|no)(?:[-_]|$)", "i"));
static NOISE_ROLE: LazyLock<Rx> =
    LazyLock::new(|| fixed(r"^(?:navigation|banner|contentinfo|complementary)$", "i"));
static CLASS: LazyLock<Rx> = LazyLock::new(|| fixed(r#"\sclass="([^"]*)""#, "i"));
static ID: LazyLock<Rx> = LazyLock::new(|| fixed(r#"\sid="([^"]*)""#, "i"));
static ROLE: LazyLock<Rx> = LazyLock::new(|| fixed(r#"\srole="([^"]*)""#, "i"));
static WS: LazyLock<Rx> = LazyLock::new(|| fixed(r"\s+", ""));
static OPEN: LazyLock<Rx> = LazyLock::new(|| fixed(r"<([a-z][\w-]*)\b[^>]*>", "i"));
static MAIN_ARTICLE: LazyLock<Rx> = LazyLock::new(|| fixed(r"<(?:main|article)\b", "i"));

/// A longer tag name is never paired: the closer regex is built from the name (a 1 MB name made
/// a 1M-node pattern), so its opener counts as unclosed.
const MAX_NAME_UNITS: usize = 64;

const CONTENT_TAGS: [&str; 4] = ["main", "article", "body", "html"];
const VOID_TAGS: [&str; 12] = [
    "img", "br", "hr", "input", "meta", "link", "source", "area", "base", "col", "embed", "wbr",
];

fn attr(re: &Rx, tag: &[u16]) -> U {
    re.find(tag, 0)
        .and_then(|m| m.get(tag, 1).map(<[u16]>::to_vec))
        .unwrap_or_default()
}

fn is_noisy_tag(tag: &[u16]) -> bool {
    if NOISE_ROLE.test(&attr(&ROLE, tag)) {
        return true;
    }
    let cls = attr(&CLASS, tag);
    let id = attr(&ID, tag);
    let mut tokens: Vec<&[u16]> = WS.split(&cls);
    tokens.push(&id);
    tokens.iter().any(|t| {
        !t.is_empty() && NOISE_WORD.test(MODIFIER.split(t).first().copied().unwrap_or(&[]))
    })
}

/// Opener start -> end of its matching closer (None when it never closes), for one tag name.
type Pairs = HashMap<usize, Option<usize>>;

fn closer_re(name: &str) -> Result<Rx, String> {
    Rx::try_new(&format!(r"<(\/?){name}\b[^>]*>"), "i")
}

fn is_close(html: &[u16], t: &super::rx::M) -> bool {
    t.get(html, 1).is_some_and(|g| !g.is_empty())
}

fn pairing(html: &[u16], re: &Rx) -> Pairs {
    let (mut open, mut pairs) = (Vec::new(), Pairs::new());
    for t in re.all(html) {
        if !is_close(html, &t) {
            open.push(t.start());
        } else if let Some(p) = open.pop() {
            pairs.insert(p, Some(t.end()));
        }
    }
    pairs.extend(open.into_iter().map(|p| (p, None)));
    pairs
}

/// The end of the element opened by a tag ending at `from`, found by walking the tags.
fn scan_close(html: &[u16], re: &Rx, from: usize) -> Option<usize> {
    let (mut depth, mut from) = (1i64, from);
    while let Some(t) = re.find(html, from) {
        from = t.end();
        depth += if is_close(html, &t) { -1 } else { 1 };
        if depth == 0 {
            return Some(t.end());
        }
    }
    None
}

/// Remove whole class/id/role-marked noise elements, tracking nesting depth of the same tag.
pub fn remove_noisy_by_attr(html: &[u16]) -> Result<U, String> {
    let (mut out, mut last, mut pos) = (U::new(), 0usize, 0usize);
    let mut unclosed: HashSet<U> = HashSet::new();
    let mut tables: HashMap<U, (Rx, Pairs)> = HashMap::new();
    let mains: Vec<(usize, usize)> = MAIN_ARTICLE
        .all(html)
        .iter()
        .map(|m| (m.start(), m.end()))
        .collect();
    while let Some(m) = OPEN.find(html, pos) {
        pos = m.end();
        let whole = &html[m.start()..m.end()];
        let name = s16::lower(m.get(html, 1).unwrap_or(&[]));
        let name_str = s16::string(&name);
        if m.start() < last || CONTENT_TAGS.contains(&name_str.as_str()) || !is_noisy_tag(whole) {
            continue;
        }
        let mut end = m.end();
        if !VOID_TAGS.contains(&name_str.as_str())
            && !s16::ends_with(whole, "/>")
            && !unclosed.contains(&name)
            && name.len() <= MAX_NAME_UNITS
        {
            if !tables.contains_key(&name) {
                let re = closer_re(&name_str)?;
                let pairs = pairing(html, &re);
                tables.insert(name.clone(), (re, pairs));
            }
            let Some((re, pairs)) = tables.get(&name) else {
                continue;
            };
            let closed = match pairs.get(&m.start()) {
                Some(found) => *found,
                None => scan_close(html, re, end),
            };
            match closed {
                Some(e) => end = e,
                None => {
                    unclosed.insert(name.clone());
                }
            }
        }
        let first = mains.partition_point(|x| x.0 < m.end());
        if mains.get(first).is_some_and(|x| x.1 <= end) {
            continue;
        }
        out.extend_from_slice(&html[last..m.start()]);
        last = end;
        pos = end;
    }
    out.extend_from_slice(&html[last..]);
    Ok(out)
}

#[cfg(test)]
#[path = "html_noise_tests.rs"]
mod tests;
