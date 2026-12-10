//! JSON.parse over serde_json: lone surrogate escapes become U+FFFD, numbers beyond the f64
//! range become Infinity (as {"$num"} values), and nesting depth is unbounded.

use serde::Deserialize;
use serde_json::Value;
use std::ops::Deref;

/// A parsed document whose teardown does not recurse, so a deep one cannot overflow the stack.
pub struct Parsed(Value);

impl Deref for Parsed {
    type Target = Value;
    fn deref(&self) -> &Value {
        &self.0
    }
}

impl Drop for Parsed {
    fn drop(&mut self) {
        let mut todo = vec![std::mem::take(&mut self.0)];
        while let Some(v) = todo.pop() {
            match v {
                Value::Array(a) => todo.extend(a),
                Value::Object(o) => todo.extend(o.into_iter().map(|(_, v)| v)),
                _ => {}
            }
        }
    }
}

fn hex4(b: &[u8]) -> Option<u32> {
    let digits = std::str::from_utf8(b.get(..4)?).ok()?;
    u32::from_str_radix(digits, 16).ok()
}

/// JSON.parse accepts a lone surrogate escape (it yields a lone surrogate); serde_json rejects
/// it. Each one becomes \uFFFD, a pair stays.
pub(crate) fn fix_lone_surrogates(raw: &str, lone: &dyn Fn(u32) -> String) -> String {
    let b = raw.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] != b'\\' || i + 1 >= b.len() {
            out.push(b[i]);
            i += 1;
            continue;
        }
        let code = if b[i + 1] == b'u' {
            hex4(&b[i + 2..])
        } else {
            None
        };
        let (keep, step) = match code {
            Some(0xD800..=0xDBFF)
                if b.get(i + 6..i + 8) == Some(b"\\u")
                    && hex4(&b[i + 8..]).is_some_and(|c| (0xDC00..=0xDFFF).contains(&c)) =>
            {
                (&b[i..i + 12], 12)
            }
            Some(c @ 0xD800..=0xDFFF) => {
                out.extend_from_slice(lone(c).as_bytes());
                (&b""[..], 6)
            }
            Some(_) => (&b[i..i + 6], 6),
            None => (&b[i..i + 2], 2),
        };
        out.extend_from_slice(keep);
        i += step;
    }
    String::from_utf8(out).unwrap_or_else(|_| raw.to_owned())
}

/// Numbers outside the f64 range, which serde_json rejects, as {"$num":"Infinity"} values.
fn overflow_numbers(text: &str) -> String {
    let b = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let (mut i, mut in_string) = (0, false);
    while i < b.len() {
        let c = b[i];
        if in_string {
            let len = |at: usize| text[at..].chars().next().map_or(0, char::len_utf8);
            let step = if c == b'\\' { 1 + len(i + 1) } else { len(i) };
            in_string = c != b'"';
            out.push_str(&text[i..i + step]);
            i += step;
        } else if c == b'-' || c.is_ascii_digit() {
            let end = i + b[i..]
                .iter()
                .take_while(|x| matches!(x, b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9'))
                .count();
            let token = &text[i..end];
            match token.parse::<f64>() {
                Ok(n) if n.is_infinite() => out.push_str(if n > 0.0 {
                    r#"{"$num":"Infinity"}"#
                } else {
                    r#"{"$num":"-Infinity"}"#
                }),
                _ => out.push_str(token),
            }
            i = end;
        } else {
            in_string = c == b'"';
            out.push(c as char);
            i += 1;
        }
    }
    out
}

fn try_parse(text: &str) -> Result<Parsed, serde_json::Error> {
    let mut de = serde_json::Deserializer::from_str(text);
    de.disable_recursion_limit();
    let value = Value::deserialize(serde_stacker::Deserializer::new(&mut de))?;
    de.end()?;
    Ok(Parsed(value))
}

/// JSON.parse(raw), or None where it throws.
pub fn parse(raw: &str) -> Option<Parsed> {
    parse_fixed(&fix_lone_surrogates(raw, &|_| "\\uFFFD".to_owned()))
}

/// Parse text whose lone surrogate escapes are already replaced.
pub(crate) fn parse_fixed(fixed: &str) -> Option<Parsed> {
    match try_parse(fixed) {
        Ok(v) => Some(v),
        Err(e) if e.to_string().contains("number out of range") => {
            try_parse(&overflow_numbers(fixed)).ok()
        }
        Err(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn lone_surrogates_become_replacement_characters() {
        let got =
            parse(r#"{"s":"x=\ud83d","t":"\ude00!","p":"\ud83d\ude00","e":"\\ud83d"}"#).unwrap();
        assert_eq!(got["s"], "x=\u{fffd}");
        assert_eq!(got["t"], "\u{fffd}!");
        assert_eq!(got["p"], "\u{1f600}");
        assert_eq!(got["e"], "\\ud83d");
    }

    #[test]
    fn numbers_beyond_f64_are_infinity() {
        let got = parse(r#"{"a":1e999,"b":-1e999,"c":[2.5e3],"d":"1e999"}"#).unwrap();
        assert_eq!(got["a"], json!({"$num": "Infinity"}));
        assert_eq!(got["b"], json!({"$num": "-Infinity"}));
        assert_eq!(got["c"], json!([2500.0]));
        assert_eq!(got["d"], "1e999");
    }

    #[test]
    fn overflow_beside_non_ascii_text_parses() {
        let got = parse(r#"{"dé\\é":1e999,"😀":[2]}"#).unwrap();
        assert_eq!(got["dé\\é"], json!({"$num": "Infinity"}));
        assert_eq!(got["😀"], json!([2]));
    }

    #[test]
    fn deep_nesting_parses_and_drops() {
        let deep = format!("{}1{}", "[".repeat(200_000), "]".repeat(200_000));
        assert!(parse(&deep).is_some());
        assert!(parse("[1,").is_none() && parse("{} x").is_none());
    }
}
