//! html/clean.ts: isolate the main content region of a page.

use super::rx::{Rx, fixed};
use super::s16::U;
use std::sync::LazyLock;

static DIV_TAG: LazyLock<Rx> = LazyLock::new(|| fixed(r"<div\b[^>]*>|<\/div>", "i"));
static BODY: LazyLock<Rx> = LazyLock::new(|| fixed(r"<body[^>]*>([\s\S]*?)<\/body>", "i"));
static MAIN_PATTERNS: LazyLock<Vec<Rx>> = LazyLock::new(|| {
    vec![
        fixed(r"<main[^>]*>([\s\S]*?)<\/main>", "i"),
        fixed(r"<article[^>]*>([\s\S]*?)<\/article>", "i"),
    ]
});
static DIV_OPEN: LazyLock<Vec<Rx>> = LazyLock::new(|| {
    vec![
        fixed(
            r#"<div[^>]+(?:class|id)="[^"]*(?:content|main|docs|documentation|article|post|entry|page-content|markdown-body|prose)[^"]*"[^>]*>"#,
            "i",
        ),
        fixed(r#"<div[^>]+role="main"[^>]*>"#, "i"),
    ]
});

fn balanced_div(html: &[u16], open: &Rx) -> Option<U> {
    let m = open.find(html, 0)?;
    let start = m.end();
    let (mut depth, mut from) = (1i64, start);
    while let Some(t) = DIV_TAG.find(html, from) {
        from = t.end();
        depth += if html.get(t.start() + 1) == Some(&47) {
            -1
        } else {
            1
        };
        if depth == 0 {
            return Some(html[start..t.start()].to_vec());
        }
    }
    None
}

/// extractMainContent.
pub fn extract_main_content(html: &[u16]) -> U {
    for re in MAIN_PATTERNS.iter() {
        if let Some(m) = re.find(html, 0) {
            let content = m.get(html, 1).unwrap_or(&[]);
            if content.len() > 200 {
                return content.to_vec();
            }
        }
    }
    for re in DIV_OPEN.iter() {
        if let Some(content) = balanced_div(html, re)
            && content.len() > 200
        {
            return content;
        }
    }
    if let Some(body) = BODY.find(html, 0).and_then(|m| {
        m.get(html, 1)
            .filter(|b| !b.is_empty())
            .map(<[u16]>::to_vec)
    }) {
        return body;
    }
    html.to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::s16::{string, u};

    #[test]
    fn finds_main_or_body() {
        assert_eq!(string(&extract_main_content(&u("<body>b</body>"))), "b");
    }
}
