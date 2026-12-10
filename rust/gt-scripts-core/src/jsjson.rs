//! JSON.stringify(value, null, indent) over serde_json values, with JS key order and number text.

use gt_core::js;
use serde_json::{Map, Value};

/// A property name that is a canonical array index: those keys come first, in numeric order.
fn index_key(k: &str) -> Option<u32> {
    let canonical =
        k == "0" || (!k.starts_with('0') && !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit()));
    canonical
        .then(|| k.parse::<u32>().ok())
        .flatten()
        .filter(|n| *n != u32::MAX)
}

/// Own property keys in JS order (integer-like keys ascending, then insertion order).
pub fn own_keys(map: &Map<String, Value>) -> Vec<&String> {
    let mut idx: Vec<(u32, &String)> = map
        .keys()
        .filter_map(|k| index_key(k).map(|n| (n, k)))
        .collect();
    idx.sort_by_key(|(n, _)| *n);
    let rest = map.keys().filter(|k| index_key(k).is_none());
    idx.into_iter().map(|(_, k)| k).chain(rest).collect()
}

/// The members of a value that is a JS object. gt-core carries -0, NaN and the infinities as
/// one-key {"$num": ...} objects: those are numbers, so a script that treats a parsed value as an
/// object must ask here and never match Value::Object itself.
pub fn plain_object(v: &Value) -> Option<&Map<String, Value>> {
    match v {
        Value::Object(m) if js::as_number(v).is_none() => Some(m),
        _ => None,
    }
}

pub fn plain_object_mut(v: &mut Value) -> Option<&mut Map<String, Value>> {
    if js::as_number(v).is_some() {
        return None;
    }
    v.as_object_mut()
}

/// JSON.stringify's quoting of one string.
pub fn quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A number as JSON.stringify writes it; gt-core carries NaN, the infinities and -0 as one-key
/// {"$num": ...} objects (js::as_number reads them back).
fn number_text(v: &Value) -> Option<String> {
    let x = js::as_number(v)?;
    Some(if x.is_finite() {
        js::number_to_string(x)
    } else {
        "null".into()
    })
}

fn write(v: &Value, indent: Option<usize>, depth: usize, out: &mut String) {
    let (nl, pad, inner) = match indent {
        Some(n) => (
            "\n".to_owned(),
            " ".repeat(n * depth),
            " ".repeat(n * (depth + 1)),
        ),
        None => (String::new(), String::new(), String::new()),
    };
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(_) => out.push_str(&number_text(v).unwrap_or_else(|| "null".into())),
        Value::String(s) => out.push_str(&quote(s)),
        Value::Array(a) if a.is_empty() => out.push_str("[]"),
        Value::Array(a) => {
            out.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&nl);
                out.push_str(&inner);
                write(x, indent, depth + 1, out);
            }
            out.push_str(&nl);
            out.push_str(&pad);
            out.push(']');
        }
        Value::Object(_) if number_text(v).is_some() => {
            out.push_str(&number_text(v).unwrap_or_default())
        }
        Value::Object(m) if m.is_empty() => out.push_str("{}"),
        Value::Object(m) => {
            out.push('{');
            for (i, k) in own_keys(m).into_iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&nl);
                out.push_str(&inner);
                out.push_str(&quote(k));
                out.push_str(if indent.is_some() { ": " } else { ":" });
                write(&m[k.as_str()], indent, depth + 1, out);
            }
            out.push_str(&nl);
            out.push_str(&pad);
            out.push('}');
        }
    }
}

/// JSON.stringify(v) (`indent` None) or JSON.stringify(v, null, n).
pub fn stringify(v: &Value, indent: Option<usize>) -> String {
    let mut out = String::new();
    write(v, indent, 0, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn compact_and_pretty() {
        let v = json!({"b": [1, 2.5, "x\ny"], "a": {}, "7": null, "1": true, "e": []});
        assert_eq!(
            stringify(&v, None),
            r#"{"1":true,"7":null,"b":[1,2.5,"x\ny"],"a":{},"e":[]}"#
        );
        assert_eq!(
            stringify(&json!({"a": [1], "b": {"c": "d"}}), Some(2)),
            "{\n  \"a\": [\n    1\n  ],\n  \"b\": {\n    \"c\": \"d\"\n  }\n}"
        );
    }

    #[test]
    fn numbers_and_escapes_follow_js() {
        assert_eq!(stringify(&json!(1e21), None), "1e+21");
        assert_eq!(stringify(&json!(0.000001), None), "0.000001");
        assert_eq!(stringify(&json!(1e-7), None), "1e-7");
        assert_eq!(stringify(&json!(-0.0), None), "0");
        assert_eq!(
            quote("a\u{1}\u{7f}\"\\/\u{2028}"),
            "\"a\\u0001\u{7f}\\\"\\\\/\u{2028}\""
        );
    }

    #[test]
    fn non_finite_numbers_stringify_as_null() {
        let v: Value = serde_json::from_str(
            r#"{"a":{"$num":"Infinity"},"b":[{"$num":"NaN"}],"c":{"$num":"x"},"d":{"$num":"-0"}}"#,
        )
        .unwrap_or_default();
        assert_eq!(
            stringify(&v, None),
            r#"{"a":null,"b":[null],"c":{"$num":"x"},"d":0}"#
        );
    }

    #[test]
    fn a_literal_number_marker_object_reads_as_the_number() {
        // The one collision of gt-core's wire form for -0 and the non-finite numbers: a document
        // that really contains {"$num": "-0"} parses to an object that is taken for -0.
        let v: Value = serde_json::from_str(r#"{"$num":"-0"}"#).unwrap_or_default();
        assert!(plain_object(&v).is_none());
        let real: Value = serde_json::from_str(r#"{"$num":"x","a":1}"#).unwrap_or_default();
        assert!(plain_object(&real).is_some());
    }

    #[test]
    fn integer_like_keys_sort_first() {
        let v: Value = serde_json::from_str(r#"{"b":1,"2":1,"a":1,"1":1,"01":1,"4294967295":1}"#)
            .unwrap_or_default();
        assert_eq!(
            stringify(&v, None),
            r#"{"1":1,"2":1,"b":1,"a":1,"01":1,"4294967295":1}"#
        );
    }
}
