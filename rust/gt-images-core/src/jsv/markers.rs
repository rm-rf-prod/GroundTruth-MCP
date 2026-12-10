//! How JSON carries what it cannot: undefined, non-finite and negative-zero numbers, UTF-16 strings.

use crate::jsnum::{number_to_string, to_number};
use serde_json::{Value, json};

pub fn undefined() -> Value {
    json!({ "$undefined": true })
}

pub fn is_undefined(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|o| o.len() == 1 && o.get("$undefined") == Some(&Value::Bool(true)))
}

/// A JS number: NaN, Infinity and -0 cross as `{"$num": "NaN"}` and friends.
pub fn number(n: f64) -> Value {
    if !n.is_finite() {
        json!({ "$num": number_to_string(n) })
    } else if n == 0.0 && n.is_sign_negative() {
        json!({ "$num": "-0" })
    } else if n.fract() == 0.0 && n.abs() < (1u64 << 53) as f64 {
        Value::from(n as i64)
    } else {
        Value::from(n)
    }
}

/// A number received from JS, plain or marked; only the markers `number` writes.
pub fn as_number(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::Object(o) if o.len() == 1 => {
            let marker = o.get("$num")?.as_str()?;
            let n = to_number(marker);
            (number(n).get("$num").and_then(Value::as_str) == Some(marker)).then_some(n)
        }
        _ => None,
    }
}

/// The text of a string received from JS, plain or as `{"$utf16": [...]}` (lone surrogates become U+FFFD).
pub fn string_text(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        Value::Object(o) if o.len() == 1 => {
            let units: Option<Vec<u16>> = o
                .get("$utf16")?
                .as_array()?
                .iter()
                .map(|u| u.as_u64().and_then(|u| u16::try_from(u).ok()))
                .collect();
            Some(String::from_utf16_lossy(&units?))
        }
        _ => None,
    }
}
