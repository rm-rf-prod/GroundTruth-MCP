//! `decodeURIComponent` and `encodeURIComponent` with V8's accept and reject rules.

use std::fmt::Write;

fn hex(unit: u16) -> Option<u8> {
    char::from_u32(u32::from(unit))?
        .to_digit(16)
        .and_then(|d| u8::try_from(d).ok())
}

/// The byte a `%XX` escape at `at` stands for.
fn escaped_byte(text: &[u16], at: usize) -> Option<u8> {
    if *text.get(at)? != u16::from(b'%') {
        return None;
    }
    Some(hex(*text.get(at + 1)?)? << 4 | hex(*text.get(at + 2)?)?)
}

/// `decodeURIComponent`: `None` where V8 throws URIError (a lone `%`, bad hex digits, a UTF-8 sequence that
/// is truncated, overlong, a surrogate or past U+10FFFF). Text outside escapes passes through unchanged.
pub fn decode_uri_component(text: &[u16]) -> Option<Vec<u16>> {
    let mut out = Vec::with_capacity(text.len());
    let mut i = 0;
    while i < text.len() {
        if text[i] != u16::from(b'%') {
            out.push(text[i]);
            i += 1;
            continue;
        }
        let first = escaped_byte(text, i)?;
        let extra = match first {
            0..=0x7F => 0,
            0xC0..=0xDF => 1,
            0xE0..=0xEF => 2,
            0xF0..=0xF7 => 3,
            _ => return None,
        };
        let mut bytes = vec![first];
        for n in 1..=extra {
            bytes.push(escaped_byte(text, i + 3 * n)?);
        }
        out.extend(std::str::from_utf8(&bytes).ok()?.encode_utf16());
        i += 3 * (extra + 1);
    }
    Some(out)
}

/// `encodeURIComponent`: everything except letters, digits and `-_.!~*'()` as UTF-8 percent escapes.
pub fn encode_uri_component(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            out.push(char::from(byte));
        } else {
            // INFALLIBLE: writing to a String cannot fail.
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use gt_core::s16::u;

    fn decode(text: &str) -> Option<String> {
        decode_uri_component(&u(text)).map(|d| String::from_utf16_lossy(&d))
    }

    #[test]
    fn decodes_escapes_and_rejects_what_v8_rejects() {
        assert_eq!(decode("a%2Fb%2e%2E").as_deref(), Some("a/b.."));
        assert_eq!(
            decode("%C3%A9%E2%82%AC%F0%9F%98%80").as_deref(),
            Some("\u{e9}\u{20ac}\u{1f600}")
        );
        assert_eq!(decode("plain / text").as_deref(), Some("plain / text"));
        for bad in [
            "%",
            "%2",
            "%zz",
            "%C3",
            "%C3%28",
            "%C0%80",
            "%ED%A0%80",
            "%F4%90%80%80",
            "%80",
            "%FF",
            "%E2%82",
        ] {
            assert_eq!(decode(bad), None, "{bad}");
        }
        assert_eq!(
            decode_uri_component(&[0xD800, 0x25, 0x34, 0x31]),
            Some(vec![0xD800, 0x41])
        );
    }

    #[test]
    fn encodes_like_encode_uri_component() {
        assert_eq!(
            encode_uri_component("@scope/pkg name"),
            "%40scope%2Fpkg%20name"
        );
        assert_eq!(
            encode_uri_component("a-b_c.d!e~f*g'h(i)"),
            "a-b_c.d!e~f*g'h(i)"
        );
        assert_eq!(
            encode_uri_component("\u{e9}\u{1f600}"),
            "%C3%A9%F0%9F%98%80"
        );
    }
}
