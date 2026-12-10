//! html-to-md.ts: raw HTML documentation pages to readable markdown.

use gt_core::entities::decode_html_entities;
use gt_core::html_links::{convert_table, is_safe_href, normalize_href, strip_tags};
use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, U, u};
use std::sync::LazyLock;

fn rx(p: &str, f: &str) -> Rx {
    fixed(p, f)
}

static LINE_TAG: LazyLock<Rx> = LazyLock::new(|| {
    rx(
        r#"<(?:span|div)\s[^>]*?class=["']?(?:token-)?line(?=[\s"'>])[^>]*>"#,
        "i",
    )
});
static BR: LazyLock<Rx> = LazyLock::new(|| rx(r"<br\s*\/?>", "i"));
static LEADING_NL: LazyLock<Rx> = LazyLock::new(|| rx(r"^\n+", ""));
static TRAILING_NL: LazyLock<Rx> = LazyLock::new(|| rx(r"\n$", ""));
static BACKTICKS: LazyLock<Rx> = LazyLock::new(|| rx("`{3,}", ""));
static CODE_SLOT: LazyLock<Rx> = LazyLock::new(|| rx(r"\n*(\d+)\n*", ""));
static HEADINGS: LazyLock<Vec<Rx>> = LazyLock::new(|| {
    (1..=6)
        .map(|n| rx(&format!(r"<h{n}[^>]*>([\s\S]*?)<\/h{n}>"), "i"))
        .collect()
});
static PRE_CODE: LazyLock<Rx> = LazyLock::new(|| {
    rx(
        r"<pre\b[^>]*>\s*<code([^>]*)>([\s\S]*?)<\/code>\s*<\/pre>",
        "i",
    )
});
static PRE: LazyLock<Rx> = LazyLock::new(|| rx(r"<pre\b[^>]*>([\s\S]*?)<\/pre>", "i"));
static LANG: LazyLock<Rx> = LazyLock::new(|| rx(r#"class="[^"]*language-(\w+)"#, ""));
static INLINE_CODE: LazyLock<Rx> =
    LazyLock::new(|| rx(r"<code(?:\s[^>]*)?>([\s\S]*?)<\/code>", "i"));
static LINK: LazyLock<Rx> =
    LazyLock::new(|| rx(r#"<a\s[^>]*?href="([^"]*)"[^>]*>([\s\S]*?)<\/a>"#, "i"));
static BOLD: LazyLock<Rx> =
    LazyLock::new(|| rx(r"<(?:strong|b)(?:\s[^>]*)?>([\s\S]*?)<\/(?:strong|b)>", "i"));
static ITALIC: LazyLock<Rx> =
    LazyLock::new(|| rx(r"<(?:em|i)(?:\s[^>]*)?>([\s\S]*?)<\/(?:em|i)>", "i"));
static LI: LazyLock<Rx> = LazyLock::new(|| rx(r"<li(?:\s[^>]*)?>([\s\S]*?)<\/li>", "i"));
static LIST_TAG: LazyLock<Rx> = LazyLock::new(|| rx(r"<\/?[ou]l[^>]*>", "i"));
static PARA: LazyLock<Rx> = LazyLock::new(|| rx(r"<p(?:\s[^>]*)?>([\s\S]*?)<\/p>", "i"));
static HR: LazyLock<Rx> = LazyLock::new(|| rx(r"<hr\s*\/?>", "i"));
static TABLE: LazyLock<Rx> = LazyLock::new(|| rx(r"<table[^>]*>([\s\S]*?)<\/table>", "i"));
static QUOTE: LazyLock<Rx> =
    LazyLock::new(|| rx(r"<blockquote[^>]*>([\s\S]*?)<\/blockquote>", "i"));
static DT: LazyLock<Rx> = LazyLock::new(|| rx(r"<dt[^>]*>([\s\S]*?)<\/dt>", "i"));
static DD: LazyLock<Rx> = LazyLock::new(|| rx(r"<dd[^>]*>([\s\S]*?)<\/dd>", "i"));
static MANY_NL: LazyLock<Rx> = LazyLock::new(|| rx(r"\n{4,}", ""));
static BLANKS: LazyLock<Rx> = LazyLock::new(|| rx(r"[ \t]+", ""));
static LEADING_SP: LazyLock<Rx> = LazyLock::new(|| rx(r"^ +", "m"));

fn code_text(html: &[u16]) -> Result<U, String> {
    let parts = LINE_TAG.split(html);
    let head = parts.first().copied().unwrap_or(&[]);
    let lines = &parts[1.min(parts.len())..];
    let text = if lines.is_empty() {
        strip_tags(&BR.replace_all_lit(html, &u("\n")))
    } else {
        let cleaned: Vec<U> = lines
            .iter()
            .map(|l| {
                TRAILING_NL.replace_first(&strip_tags(&BR.replace_all_lit(l, &[])), |_| vec![])
            })
            .collect();
        let refs: Vec<&[u16]> = cleaned.iter().map(Vec::as_slice).collect();
        [strip_tags(head), s16::join(&refs, "\n")].concat()
    };
    let decoded = decode_html_entities(&text)?;
    Ok(s16::trim_end(&LEADING_NL.replace_all_lit(&decoded, &[])).to_vec())
}

fn fenced(code: &[u16], lang: &[u16]) -> U {
    let longest = BACKTICKS
        .all(code)
        .iter()
        .map(|m| m.end() - m.start())
        .fold(2, usize::max);
    let fence = u(&"`".repeat(longest + 1));
    [
        fence.clone(),
        lang.to_vec(),
        u("\n"),
        code.to_vec(),
        u("\n"),
        fence,
    ]
    .concat()
}

fn simple(md: &[u16], re: &Rx, wrap: impl Fn(&[u16]) -> U) -> U {
    re.replace_all_t(md, |m, t| wrap(&strip_tags(m.get(t, 1).unwrap_or(&[]))))
}

pub fn html_to_markdown(html: &[u16]) -> Result<U, String> {
    let mut blocks: Vec<U> = Vec::new();
    let mut stash = |code: &[u16], lang: &[u16]| -> Result<U, String> {
        blocks.push(fenced(&code_text(code)?, lang));
        Ok([
            u("\n\u{E000}"),
            u(&(blocks.len() - 1).to_string()),
            u("\u{E001}\n"),
        ]
        .concat())
    };
    let mut md = html.to_vec();
    for (i, re) in HEADINGS.iter().enumerate() {
        let hashes = u(&"#".repeat(i + 1));
        md = simple(&md, re, |c| {
            [
                u("\n"),
                hashes.clone(),
                u(" "),
                s16::trim(c).to_vec(),
                u("\n"),
            ]
            .concat()
        });
    }
    md = PRE_CODE.try_replace_all(&md, |m, t| {
        let attrs = m.get(t, 1).unwrap_or(&[]);
        let lang = LANG
            .find(attrs, 0)
            .and_then(|l| l.get(attrs, 1).map(<[u16]>::to_vec))
            .unwrap_or_default();
        stash(m.get(t, 2).unwrap_or(&[]), &lang)
    })?;
    md = PRE.try_replace_all(&md, |m, t| stash(m.get(t, 1).unwrap_or(&[]), &[]))?;
    md = INLINE_CODE.replace_all_t(&md, |m, t| {
        let text = s16::trim(&strip_tags(m.get(t, 1).unwrap_or(&[]))).to_vec();
        if text.contains(&10) {
            text
        } else {
            [u("`"), text, u("`")].concat()
        }
    });
    md = LINK.try_replace_all(&md, |m, t| {
        let link_text = s16::trim(&strip_tags(m.get(t, 2).unwrap_or(&[]))).to_vec();
        if link_text.is_empty() {
            return Ok(vec![]);
        }
        let href = normalize_href(m.get(t, 1).unwrap_or(&[]))?;
        if href.is_empty() || href[0] == 35 || !is_safe_href(&href) {
            return Ok(link_text);
        }
        Ok([u("["), link_text, u("]("), href, u(")")].concat())
    })?;
    md = simple(&md, &BOLD, |c| {
        [u("**"), s16::trim(c).to_vec(), u("**")].concat()
    });
    md = simple(&md, &ITALIC, |c| {
        [u("*"), s16::trim(c).to_vec(), u("*")].concat()
    });
    md = simple(&md, &LI, |c| {
        [u("- "), s16::trim(c).to_vec(), u("\n")].concat()
    });
    md = LIST_TAG.replace_all_lit(&md, &u("\n"));
    md = simple(&md, &PARA, |c| {
        [u("\n"), s16::trim(c).to_vec(), u("\n")].concat()
    });
    md = BR.replace_all_lit(&md, &u("\n"));
    md = HR.replace_all_lit(&md, &u("\n---\n"));
    md = TABLE.replace_all_t(&md, |m, t| convert_table(m.get(t, 1).unwrap_or(&[])));
    md = simple(&md, &QUOTE, |c| {
        let text = s16::trim(c).to_vec();
        let quoted: Vec<U> = s16::split_lit(&text, "\n")
            .iter()
            .map(|l| [u("> "), l.to_vec()].concat())
            .collect();
        let refs: Vec<&[u16]> = quoted.iter().map(Vec::as_slice).collect();
        [s16::join(&refs, "\n"), u("\n")].concat()
    });
    md = simple(&md, &DT, |c| {
        [u("\n**"), s16::trim(c).to_vec(), u("**\n")].concat()
    });
    md = simple(&md, &DD, |c| {
        [u(": "), s16::trim(c).to_vec(), u("\n")].concat()
    });
    md = decode_html_entities(&strip_tags(&md))?;
    md = MANY_NL.replace_all_lit(&md, &u("\n\n\n"));
    md = BLANKS.replace_all_lit(&md, &u(" "));
    md = LEADING_SP.replace_all_lit(&md, &[]);
    md = CODE_SLOT.replace_all_t(&md, |m, t| {
        let idx: usize = s16::string(m.get(t, 1).unwrap_or(&[]))
            .parse()
            .unwrap_or(usize::MAX);
        let block = blocks.get(idx).cloned().unwrap_or_default();
        [u("\n\n"), block, u("\n\n")].concat()
    });
    Ok(s16::trim(&md).to_vec())
}
