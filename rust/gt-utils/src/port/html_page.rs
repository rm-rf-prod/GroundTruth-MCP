//! html-to-md.ts: tag density, visible text and the page-level conversion entry point.

use super::html_md::html_to_markdown;
use gt_core::html_clean::strip_noisy_elements;
use gt_core::html_links::{replace_until_stable, strip_tags};
use gt_core::html_main::extract_main_content;
use gt_core::rx::{Rx, fixed};
use gt_core::s16::U;
use std::sync::LazyLock;

fn rx(p: &str, f: &str) -> Rx {
    fixed(p, f)
}

static SCRIPT_STYLE: LazyLock<Rx> = LazyLock::new(|| {
    rx(
        r"<script\b[\s\S]*?<\/script\b[^>]*>|<style\b[\s\S]*?<\/style\b[^>]*>",
        "i",
    )
});
static NON_HTML_TYPE: LazyLock<Rx> =
    LazyLock::new(|| rx(r"^\s*text\/(?:markdown|x-markdown|plain)\b", "i"));
static OPEN_TAG: LazyLock<Rx> = LazyLock::new(|| rx(r"<[a-z]", "i"));
static SPACES: LazyLock<Rx> = LazyLock::new(|| rx(r"\s+", ""));
static BODY: LazyLock<Rx> = LazyLock::new(|| rx(r"<body[^>]*>([\s\S]*?)<\/body>", "i"));
static HTML_START: LazyLock<Rx> = LazyLock::new(|| rx(r"^\s*<(?:!doctype\s+html|html)\b", "i"));
static DOCTYPE: LazyLock<Rx> = LazyLock::new(|| rx(r"<!DOCTYPE\s+[^>]*>", "i"));
static HEAD: LazyLock<Rx> = LazyLock::new(|| rx(r"<head\b[^>]*>[\s\S]*?<\/head>", "i"));
static RESIDUAL: LazyLock<Rx> = LazyLock::new(|| rx(r"<(?:html|body|meta|link)\b", "i"));

/// markupDensity.
pub fn markup_density(text: &[u16]) -> f64 {
    let markup = replace_until_stable(text, &SCRIPT_STYLE);
    OPEN_TAG.all(&markup).len() as f64 / (markup.len().max(1) as f64)
}

/// visibleTextLength.
pub fn visible_text_length(html: &[u16]) -> usize {
    let text = strip_tags(&replace_until_stable(html, &SCRIPT_STYLE));
    SPACES.replace_all_lit(&text, &[]).len()
}

fn content_region(cleaned: &[u16]) -> U {
    let main = extract_main_content(cleaned);
    let body = BODY
        .find(cleaned, 0)
        .and_then(|m| m.get(cleaned, 1).map(<[u16]>::to_vec))
        .unwrap_or_else(|| cleaned.to_vec());
    if (visible_text_length(&main) * 3) < visible_text_length(&body) {
        body
    } else {
        main
    }
}

/// looksLikeHtml.
pub fn looks_like_html(text: &[u16], content_type: &[u16]) -> bool {
    if HTML_START.test(text) {
        return true;
    }
    if NON_HTML_TYPE.test(content_type) {
        return false;
    }
    markup_density(text) >= 0.005
}

/// convertHtmlToMarkdown.
pub fn convert_html_to_markdown(html: &[u16]) -> Result<U, String> {
    if html.len() < 50 || !looks_like_html(html, &[]) {
        return Ok(if html.len() < 50 {
            vec![]
        } else {
            html.to_vec()
        });
    }
    let pre = HEAD.replace_all_lit(&DOCTYPE.replace_all_lit(html, &[]), &[]);
    let cleaned = strip_noisy_elements(&pre)?;
    let markdown = html_to_markdown(&content_region(&cleaned))?;
    if markdown.len() < 100 {
        return Ok(vec![]);
    }
    if !RESIDUAL.all(&markdown).is_empty() && markdown.len() < 500 {
        return Ok(vec![]);
    }
    Ok(markdown)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gt_core::s16;
    use gt_core::s16::u;

    #[test]
    fn converts_a_page() {
        let page = "<html><body><main><h1>Title</h1><p>".to_owned()
            + &"word ".repeat(60)
            + "</p><pre><code class=\"language-js\">a &lt; b</code></pre></main></body></html>";
        let out = s16::string(&convert_html_to_markdown(&u(&page)).unwrap_or_default());
        assert!(out.starts_with("# Title\n\nword"));
        assert!(out.ends_with("```js\na < b\n```"));
        assert!(markup_density(&u("<b>x</b>")) > 0.005);
    }
}
