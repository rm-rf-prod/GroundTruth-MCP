//! JS values that JSON cannot express: `undefined`, UTF-16 strings, numbers.

#![forbid(unsafe_code)]

mod fmt;
mod sort;

pub use fmt::{math_round, number_to_string};
pub use sort::sort;

/// JS `undefined` inside a structured value: `{ a: undefined }` is not `{ a: null }`.
pub fn undefined() -> serde_json::Value {
    serde_json::json!({ "$undefined": true })
}

/// Whether a structured value received from JS was `undefined`.
pub fn is_undefined(value: &serde_json::Value) -> bool {
    value.as_object().is_some_and(|o| {
        o.len() == 1 && o.get("$undefined") == Some(&serde_json::Value::Bool(true))
    })
}

/// A JS string from UTF-16 code units: a plain string when well-formed, else a marker that
/// `index.cjs` turns into the exact JS string, lone surrogates included.
pub fn utf16_string(units: &[u16]) -> serde_json::Value {
    match crate::s16::string_exact(units) {
        Some(s) => serde_json::Value::String(s),
        None => serde_json::json!({ "$utf16": units }),
    }
}

/// The UTF-16 code units of a string received from JS, plain or marked.
pub fn string_units(value: &serde_json::Value) -> Option<Vec<u16>> {
    match value {
        serde_json::Value::String(s) => Some(crate::s16::u(s)),
        serde_json::Value::Object(o) if o.len() == 1 => o
            .get("$utf16")?
            .as_array()?
            .iter()
            .map(|u| u.as_u64().and_then(|u| u16::try_from(u).ok()))
            .collect(),
        _ => None,
    }
}

/// A JS number inside a structured value. JSON has no NaN, Infinity or -0: those cross as
/// `{"$num": "NaN"}` and friends, which `index.cjs` turns back into numbers.
pub fn number(n: f64) -> serde_json::Value {
    if !n.is_finite() {
        // The marker holds String(n): "NaN", "Infinity" or "-Infinity".
        serde_json::json!({ "$num": number_to_string(n) })
    } else if n == 0.0 && n.is_sign_negative() {
        serde_json::json!({ "$num": "-0" })
    } else if n.fract() == 0.0 && n.abs() < (1u64 << 53) as f64 {
        serde_json::Value::from(n as i64)
    } else {
        serde_json::Value::from(n)
    }
}

/// A number received from JS inside a structured value, plain or marked.
pub fn as_number(value: &serde_json::Value) -> Option<f64> {
    match value {
        serde_json::Value::Number(n) => n.as_f64(),
        serde_json::Value::Object(o) if o.len() == 1 => {
            let marker = o.get("$num")?.as_str()?;
            let n = crate::jsnum::to_number(marker);
            // Only the markers number() writes.
            (number(n).get("$num").and_then(serde_json::Value::as_str) == Some(marker)).then_some(n)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{as_number, number};
    use serde_json::json;

    #[test]
    fn number_markers_round_trip_and_nothing_else_reads_as_one() {
        for n in [f64::INFINITY, f64::NEG_INFINITY, -0.0] {
            let back = as_number(&number(n)).expect("a marker");
            assert_eq!(back.to_bits(), n.to_bits(), "{n}");
        }
        assert!(as_number(&number(f64::NAN)).is_some_and(f64::is_nan));
        assert_eq!(number(-0.0), json!({ "$num": "-0" }));
        assert_eq!(number(f64::NEG_INFINITY), json!({ "$num": "-Infinity" }));
        for bad in ["1", "+Infinity", " NaN", "Infinity ", "-NaN", ""] {
            assert_eq!(as_number(&json!({ "$num": bad })), None, "{bad:?}");
        }
        assert_eq!(as_number(&json!(2.5)), Some(2.5));
    }
}
