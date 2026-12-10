//! How JS reads and prints arbitrary values: the recorded cases pass wrong types too.

use super::jsnum;
use crate::js;
use serde_json::Value;

pub fn type_error(msg: &str) -> String {
    format!("TypeError: {msg}")
}

/// value.key for a value of any type: null and undefined throw like V8 does.
pub fn prop<'a>(v: &'a Value, key: &str) -> Result<Option<&'a Value>, String> {
    if v.is_null() {
        return Err(type_error(&format!(
            "Cannot read properties of null (reading '{key}')"
        )));
    }
    if js::is_undefined(v) {
        return Err(type_error(&format!(
            "Cannot read properties of undefined (reading '{key}')"
        )));
    }
    Ok(v.as_object()
        .and_then(|o| o.get(key))
        .filter(|x| !js::is_undefined(x)))
}

/// A string value as UTF-16 units, plain or marked.
pub fn units(v: Option<&Value>) -> Option<Vec<u16>> {
    v.and_then(js::string_units)
}

/// Truthiness.
pub fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => !s.is_empty(),
        Some(n) if js::as_number(n).is_some() => {
            js::as_number(n).is_some_and(|x| x != 0.0 && !x.is_nan())
        }
        Some(_) => true,
    }
}

/// String(v), as a template literal prints it.
pub fn template(v: Option<&Value>) -> Vec<u16> {
    let s = match v {
        None => "undefined".to_owned(),
        Some(x) if js::is_undefined(x) => "undefined".to_owned(),
        Some(Value::Null) => "null".to_owned(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(n) if js::as_number(n).is_some() => {
            js::number_to_string(js::as_number(n).unwrap_or(0.0))
        }
        Some(Value::Array(a)) => {
            let parts: Vec<Vec<u16>> = a
                .iter()
                .map(|x| {
                    if x.is_null() || js::is_undefined(x) {
                        vec![]
                    } else {
                        template(Some(x))
                    }
                })
                .collect();
            return parts.join(&44u16);
        }
        Some(x) => match js::string_units(x) {
            Some(u) => return u,
            None => "[object Object]".to_owned(),
        },
    };
    s.encode_utf16().collect()
}

/// Number(v).
pub fn to_number(v: Option<&Value>) -> f64 {
    match v {
        None => f64::NAN,
        Some(x) if js::is_undefined(x) => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(n) if js::as_number(n).is_some() => js::as_number(n).unwrap_or(f64::NAN),
        Some(Value::Array(a)) if a.len() <= 1 => {
            let s = String::from_utf16_lossy(&template(v));
            jsnum::to_number(&s)
        }
        Some(Value::Array(_)) => f64::NAN,
        Some(x) => match js::string_units(x) {
            Some(u) => jsnum::to_number(&String::from_utf16_lossy(&u)),
            None => f64::NAN,
        },
    }
}

/// slice(0, end) end argument: ToIntegerOrInfinity, negative counts from the end.
pub fn slice_end(len: usize, end: f64) -> usize {
    if end.is_nan() {
        return 0;
    }
    let t = end.trunc();
    if t < 0.0 {
        let from_end = len as f64 + t;
        return if from_end < 0.0 { 0 } else { from_end as usize };
    }
    if t >= len as f64 { len } else { t as usize }
}
