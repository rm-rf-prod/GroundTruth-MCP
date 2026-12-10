//! JS string semantics the snippets unit relies on: UTF-16 lengths and slices, `trim`,
//! and the markdown cleanup regexes (gt_core::rx: ECMAScript semantics on the bounded matcher).

use gt_core::rx::{Rx, fixed};
use std::sync::LazyLock;

/// JS `String.prototype.trim` whitespace: White_Space without U+0085, plus U+FEFF.
fn js_ws(c: char) -> bool {
    (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}'
}

pub fn trim(s: &str) -> &str {
    s.trim_matches(js_ws)
}

pub fn len16(s: &str) -> usize {
    s.encode_utf16().count()
}

/// `s.slice(0, n)` in UTF-16 code units; the cut may leave a lone surrogate.
pub fn head16(s: &[u16], n: usize) -> Vec<u16> {
    s[..n.min(s.len())].to_vec()
}

pub fn units(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

static HTML_TAG: LazyLock<Rx> = LazyLock::new(|| fixed("<[^>]+>", ""));
static LINK: LazyLock<Rx> = LazyLock::new(|| fixed(r"\[([^\]]+)\]\([^)]+\)", ""));
static EMPHASIS: LazyLock<Rx> = LazyLock::new(|| fixed("[*_`]+", ""));
static SPACES: LazyLock<Rx> = LazyLock::new(|| fixed(r"\s+", ""));
pub static FENCE: LazyLock<Rx> =
    LazyLock::new(|| fixed(r"^\s*(`{3,}|~{3,})\s*([a-zA-Z0-9_+\-.#]*)[^`]*$", ""));
pub static HEADING: LazyLock<Rx> = LazyLock::new(|| fixed(r"^(#{1,6})\s+(.+?)\s*$", ""));

/// `stripFormatting`: tags removed until stable, links to their text, emphasis marks dropped.
pub fn strip_formatting(text: &str) -> String {
    let mut out = units(text);
    loop {
        let next = HTML_TAG.replace_all_lit(&out, &[]);
        if next == out {
            break;
        }
        out = next;
    }
    let out = LINK.replace_all_t(&out, |m, t| m.get(t, 1).unwrap_or_default().to_vec());
    let out = EMPHASIS.replace_all_lit(&out, &[]);
    let out = SPACES.replace_all_lit(&out, &[u16::from(b' ')]);
    trim(&String::from_utf16_lossy(&out)).to_owned()
}
