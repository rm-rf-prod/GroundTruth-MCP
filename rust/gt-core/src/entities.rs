//! decode-entities.ts: HTML entities and Cloudflare email obfuscation.

use super::rx::{Rx, fixed};
use super::s16::{self, U, u};
use super::tables::NAMED;
use std::sync::LazyLock;

static ENTITY: LazyLock<Rx> =
    LazyLock::new(|| fixed(r"&(#[xX][0-9a-fA-F]+|#\d+|[a-zA-Z][a-zA-Z0-9]{1,31});", ""));
static CF_TAG: LazyLock<Rx> = LazyLock::new(|| {
    fixed(
        r#"<(a|span)\b[^>]*\bdata-cfemail="([0-9a-fA-F]+)"[^>]*>[\s\S]*?<\/\1>"#,
        "i",
    )
});
static CF_HREF: LazyLock<Rx> = LazyLock::new(|| {
    fixed(
        r#"<a\b[^>]*\bhref="[^"]*\/cdn-cgi\/l\/email-protection#([0-9a-fA-F]+)"[^>]*>[\s\S]*?<\/a>"#,
        "i",
    )
});
static CF_SCRIPT: LazyLock<Rx> = LazyLock::new(|| {
    fixed(
        r"<script\b[^>]*\/cdn-cgi\/scripts\/[^>]*>[\s\S]*?<\/script\b[^>]*>",
        "i",
    )
});
static CF_MD_URL: LazyLock<Rx> = LazyLock::new(|| {
    fixed(
        r"\((?:https?:\/\/[^)\s]*)?\/cdn-cgi\/l\/email-protection(?:#([0-9a-fA-F]+))?\)",
        "i",
    )
});
static CF_MD_TEXT: LazyLock<Rx> =
    LazyLock::new(|| fixed(r"\[?\[\s*email\s+protected\s*\]\]?", "i"));
static CF_MD_PLACEHOLDER: LazyLock<Rx> = LazyLock::new(|| fixed(r"\[email\s*protected\]", "i"));

fn parse_int(digits: &[u16], radix: u32) -> f64 {
    digits.iter().fold(0.0, |a, c| {
        let d = char::from_u32(u32::from(*c))
            .and_then(|c| c.to_digit(radix))
            .unwrap_or(0);
        a * f64::from(radix) + f64::from(d)
    })
}

fn numeric(body: &[u16], whole: &[u16]) -> U {
    let hex = matches!(body.get(1), Some(120 | 88));
    let cp = if hex {
        parse_int(&body[2..], 16)
    } else {
        parse_int(&body[1..], 10)
    };
    if !cp.is_finite() || cp > 1_114_111.0 {
        return whole.to_vec();
    }
    let cp = cp as u32;
    match cp {
        127 => vec![],
        0..=8 | 11..=31 | 128..=159 => vec![32],
        0xA0 | 0x2007 | 0x202F | 0x2000..=0x200A => vec![32],
        _ => match char::from_u32(cp) {
            Some(c) => c.to_string().encode_utf16().collect(),
            None => vec![cp as u16],
        },
    }
}

fn named(body: &[u16], whole: &[u16]) -> U {
    let key = s16::string(body);
    // Inherited Object.prototype names (constructor, toString, ...) are not in the table: BREAKS.md.
    match NAMED.get(&key) {
        None => whole.to_vec(),
        Some(v) if v.encode_utf16().count() == 1 && v.starts_with('\u{a0}') => vec![32],
        Some(v) => u(v),
    }
}

/// decodeHtmlEntities.
pub fn decode_html_entities(text: &[u16]) -> Result<U, String> {
    if text.is_empty() || !text.contains(&38) {
        return Ok(text.to_vec());
    }
    let mut out = U::with_capacity(text.len());
    let mut last = 0;
    for m in ENTITY.all(text) {
        out.extend_from_slice(&text[last..m.start()]);
        let body = m.get(text, 1).unwrap_or(&[]);
        let whole = &text[m.start()..m.end()];
        out.extend(if body.first() == Some(&35) {
            numeric(body, whole)
        } else {
            named(body, whole)
        });
        last = m.end();
    }
    out.extend_from_slice(&text[last..]);
    Ok(out)
}

/// decodeCfEmail.
pub fn decode_cf_email(hex: &[u16]) -> U {
    let ok = hex.len() >= 4
        && hex.len().is_multiple_of(2)
        && hex
            .iter()
            .all(|c| char::from_u32(u32::from(*c)).is_some_and(|c| c.is_ascii_hexdigit()));
    if !ok {
        return vec![];
    }
    let byte = |i: usize| (parse_int(&hex[i..i + 2], 16)) as u8;
    let key = byte(0);
    let bytes: Vec<u8> = (2..hex.len()).step_by(2).map(|i| byte(i) ^ key).collect();
    match String::from_utf8(bytes.clone()) {
        Ok(s) => u(&s),
        Err(_) => bytes.iter().map(|b| u16::from(*b)).collect(),
    }
}

/// decodeCloudflareEmails.
pub fn decode_cloudflare_emails(html: &[u16]) -> U {
    let has = |s: &str| s16::includes(html, s);
    if html.is_empty() || (!has("cf_email") && !has("/cdn-cgi/l/email-protection")) {
        return html.to_vec();
    }
    let out = CF_TAG.replace_all_t(html, |m, t| decode_cf_email(m.get(t, 2).unwrap_or(&[])));
    let out = CF_HREF.replace_all_t(&out, |m, t| decode_cf_email(m.get(t, 1).unwrap_or(&[])));
    CF_SCRIPT.until_stable(&out, &[])
}

/// stripCloudflareEmailMarkdown.
pub fn strip_cloudflare_email_markdown(md: &[u16]) -> U {
    if md.is_empty()
        || (!s16::includes(md, "/cdn-cgi/l/email-protection") && !CF_MD_PLACEHOLDER.test(md))
    {
        return md.to_vec();
    }
    let out = CF_MD_URL.replace_all_t(md, |m, t| match m.get(t, 1) {
        Some(hex) => [&u(" ")[..], &decode_cf_email(hex), &u(" ")[..]].concat(),
        None => vec![],
    });
    CF_MD_TEXT.replace_all_lit(&out, &[])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dec(s: &str) -> String {
        s16::string(&decode_html_entities(&u(s)).unwrap_or_default())
    }

    #[test]
    fn entities_numeric_named_and_inherited_names_stay_literal() {
        assert_eq!(
            dec("&copy; &#169; &#xA9; &#160;|&#8203;|&#127;|&bogus;"),
            "\u{a9} \u{a9} \u{a9}  |\u{200b}||&bogus;"
        );
        for name in [
            "constructor",
            "hasOwnProperty",
            "isPrototypeOf",
            "propertyIsEnumerable",
            "toString",
            "toLocaleString",
            "valueOf",
            "__defineGetter__",
        ] {
            let text = format!("a &{name}; b");
            assert_eq!(dec(&text), text, "{name}");
        }
    }

    #[test]
    fn cloudflare_email_roundtrip() {
        assert_eq!(s16::string(&decode_cf_email(&u("5a3f22"))), "ex");
        assert_eq!(decode_cf_email(&u("zz")), Vec::<u16>::new());
    }
}
