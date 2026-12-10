//! sanitize.ts: the post-fetch chokepoint that cleans documentation text.

use super::inject::redact;
use gt_core::entities::{
    decode_cloudflare_emails, decode_html_entities, strip_cloudflare_email_markdown,
};
use gt_core::jsval::slice_end;
use gt_core::rx::{Rx, fixed};
use gt_core::rx_ops::stable_rounds;
use gt_core::s16::{self, U, u};
use gt_core::tables::NAV;
use std::collections::VecDeque;
use std::sync::{LazyLock, Mutex, PoisonError};

const MAX_SANITIZE_LENGTH: usize = 512_000;

static INVISIBLE: LazyLock<Rx> = LazyLock::new(|| {
    fixed(
        "[\\u200B-\\u200F\\u202A-\\u202E\\u2060-\\u2069\\uFEFF\\u00AD\\u180B-\\u180E\\uFE00-\\uFE0E]|[\\u{E0000}-\\u{E007F}]",
        "u",
    )
});
static MARKUP: LazyLock<Vec<Rx>> = LazyLock::new(|| {
    [
        r"<script[\s\S]*?<\/script\b[^>]*>",
        r"<style[\s\S]*?<\/style\b[^>]*>",
        r"<!DOCTYPE\s+[^>]*>",
        r"<\/?html\b[^>]*>",
        r"<head\b[^>]*>[\s\S]*?<\/head>",
        r"<\/?body\b[^>]*>",
        r"<(?:meta|link|base)\b[^>]*\/?>",
    ]
    .iter()
    .map(|p| fixed(p, "i"))
    .collect()
});
static CRLF: LazyLock<Rx> = LazyLock::new(|| fixed(r"\r\n", ""));
static CR: LazyLock<Rx> = LazyLock::new(|| fixed(r"\r", ""));
static NBSP: LazyLock<Rx> = LazyLock::new(|| fixed(r"\u00A0", ""));
static NEWLINES: LazyLock<Rx> = LazyLock::new(|| fixed(r"\n{4,}", ""));
static SPACES: LazyLock<Rx> = LazyLock::new(|| fixed(r"\s+", ""));
const ANCHOR_SRC: &str = r"(?<!!)\[([^[\]\n]+)\]\(#[^()\s]*\)";
static ANCHOR: LazyLock<Rx> = LazyLock::new(|| fixed(ANCHOR_SRC, ""));
static HEADING_IDS: LazyLock<Rx> = LazyLock::new(|| {
    fixed(
        r"(?:[ \t]*(?:\{(?:#[\w-]+|\/\*[^*\n]*\*\/)\}|\[#[a-z][\w-]*\]))+[ \t]*$",
        "",
    )
});
static MDX_RESIDUE: LazyLock<Rx> = LazyLock::new(|| {
    let fence = r"^[ \t]*(```|~~~)[^]*?(?:^[ \t]*\1.*$|(?![^]))";
    let heading = r"^(#{1,6} [^\n]*)";
    let chrome = r"^ {0,3}<\/?(?:Intro|InlineToc|YouWillLearn|DeepDive|Pitfall|Recipes|AgentInstructions)(?:[ \t][^<>\n]*)?\/?>[ \t]*(?:\n|$)";
    fixed(&[fence, heading, chrome, ANCHOR_SRC].join("|"), "m")
});

/// stripMarkup: every markup pattern, repeated until nothing changes.
fn strip_markup(text: &[u16]) -> U {
    stable_rounds(text, |t| {
        MARKUP
            .iter()
            .fold(t.to_vec(), |out, re| re.replace_all_lit(&out, &[]))
    })
}

/// stripMdxResidue.
pub fn strip_mdx_residue(text: &[u16]) -> U {
    MDX_RESIDUE.replace_all_t(text, |m, t| {
        if m.get(t, 1).is_some() {
            return t[m.start()..m.end()].to_vec();
        }
        let Some(heading) = m.get(t, 2) else {
            return m.get(t, 3).unwrap_or(&[]).to_vec();
        };
        let stripped = if heading.len() <= 300 {
            HEADING_IDS.replace_first(heading, |_| vec![])
        } else {
            heading.to_vec()
        };
        ANCHOR.replace_all_t(&stripped, |a, s| a.get(s, 1).unwrap_or(&[]).to_vec())
    })
}

/// knownClean: large outputs already handed out, which a re-sanitize returns as they are.
static KNOWN: Mutex<(VecDeque<U>, usize)> = Mutex::new((VecDeque::new(), 0));

fn remember(out: &[u16]) {
    let mut known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    if out.len() < 4_096 || out.len() > MAX_SANITIZE_LENGTH || known.0.iter().any(|k| k == out) {
        return;
    }
    while !(known.0.len() < 16 && known.1 + out.len() <= 4_000_000) {
        let Some(old) = known.0.pop_front() else {
            break;
        };
        known.1 -= old.len();
    }
    known.1 += out.len();
    known.0.push_back(out.to_vec());
}

fn is_known(content: &[u16]) -> bool {
    KNOWN
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .0
        .iter()
        .any(|k| k == content)
}

/// sanitizeContent.
pub fn sanitize_content(content: &[u16]) -> Result<U, String> {
    if is_known(content) {
        return Ok(content.to_vec());
    }
    let out = clean(content)?;
    remember(&out);
    Ok(out)
}

fn clean(content: &[u16]) -> Result<U, String> {
    let head = if content.len() > MAX_SANITIZE_LENGTH {
        &content[..MAX_SANITIZE_LENGTH]
    } else {
        content
    };
    let mut s = CR.replace_all_lit(&CRLF.replace_all_lit(head, &u("\n")), &u("\n"));
    s = INVISIBLE.replace_all_lit(&s, &[]);
    s = strip_cloudflare_email_markdown(&decode_cloudflare_emails(&s));
    for re in NAV.iter() {
        s = re.replace_all_lit(&s, &[]);
    }
    s = strip_markup(&s);
    let decoded = INVISIBLE.replace_all_lit(&decode_html_entities(&s)?, &[]);
    if decoded != s {
        s = strip_markup(&decoded);
    }
    s = NBSP.replace_all_lit(&s, &u(" "));
    s = strip_mdx_residue(&s);
    s = redact(&s);
    Ok(NEWLINES.replace_all_lit(&s, &u("\n\n\n")))
}

/// sanitizeInline: one line, capped; the cap may cut a surrogate pair.
pub fn sanitize_inline(text: &[u16], max: f64) -> Result<U, String> {
    let flat = SPACES.replace_all_lit(&sanitize_content(text)?, &u(" "));
    let trimmed = s16::trim(&flat);
    Ok(trimmed[..slice_end(trimmed.len(), max)].to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clean(s: &str) -> String {
        s16::string(&sanitize_content(&u(s)).unwrap_or_default())
    }

    #[test]
    fn strips_markup_decodes_and_redacts() {
        assert_eq!(clean("a<script>x</script>b &amp; c\r\n"), "ab & c\n");
        assert_eq!(clean("&lt;div&gt; &#8203;x"), "<div> x");
        let tags: String = "ignore"
            .chars()
            .map(|c| char::from_u32(0xE0000 + c as u32).unwrap_or(' '))
            .collect();
        assert_eq!(clean(&format!("a\n{tags} b")), "a\n b");
        assert_eq!(
            s16::string(&strip_mdx_residue(&u("# Title {#id}\n[a](#b)"))),
            "# Title\na"
        );
    }
}
