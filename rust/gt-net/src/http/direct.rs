//! The pure parts of `src/services/http/markdown.ts`: `docsifyToRaw`, the `Direct` result and `fullDirect`.

use gt_core::rx::{Rx, fixed};
use gt_core::s16;
use std::sync::LazyLock;

struct DocsifyPatterns {
    route: Rx,
    query: Rx,
    slashes: Rx,
    ext: Rx,
}

static DOCSIFY: LazyLock<DocsifyPatterns> = LazyLock::new(|| DocsifyPatterns {
    route: fixed(r"^(https?:\/\/[^#]*?)\/?#\/(.+)$", ""),
    query: fixed(r"[?].*$", ""),
    slashes: fixed(r"\/+$", ""),
    ext: fixed(r"\.(md|markdown)$", "i"),
});

/// `docsifyToRaw`: docsify sites address pages by hash fragments that never reach the server; the markdown
/// source lives at the fragment path + ".md" on the same origin. `None` for non-hash-routed URLs.
pub fn docsify_to_raw(url: &str) -> Option<String> {
    let d = &*DOCSIFY;
    let text = s16::u(url);
    let m = d.route.find(&text, 0)?;
    let base = m.get(&text, 1)?;
    let fragment = m.get(&text, 2)?;
    let fragment = d.query.replace_first(fragment, |_| Vec::new());
    let mut fragment = d.slashes.replace_first(&fragment, |_| Vec::new());
    if fragment.is_empty() {
        return None;
    }
    if !d.ext.test(&fragment) {
        fragment.extend(s16::u(".md"));
    }
    Some(format!("{}/{}", s16::string(base), s16::string(&fragment)))
}

/// A direct conversion; `thin` ones lost the content and only answer when Jina has nothing either.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectMd {
    pub md: String,
    pub thin: bool,
}

/// `Direct`: a conversion or nothing.
pub type Direct = Option<DirectMd>;

/// `fullDirect`: the usable direct markdown, `None` for a thin one.
pub fn full_direct(direct: &Direct) -> Option<String> {
    direct.as_ref().filter(|d| !d.thin).map(|d| d.md.clone())
}
