//! How JS reads fields of arbitrary values: the recorded cases pass non-objects too.

use crate::js;
use gt_core::tokenize::tokenize_str;
use serde_json::Value;

pub fn type_error(msg: &str) -> String {
    format!("TypeError: {msg}")
}

pub fn get<'a>(s: &'a Value, key: &str) -> Option<&'a Value> {
    s.as_object()
        .and_then(|o| o.get(key))
        .filter(|v| !js::is_undefined(v))
}

/// A string field as JS reads it; `None` for non-strings.
pub fn text(v: Option<&Value>) -> Option<String> {
    v.and_then(js::string_units)
        .map(|u| String::from_utf16_lossy(&u))
}

/// `${v}` in a template literal (and `String(v)`).
pub fn template(v: Option<&Value>) -> String {
    match v {
        None => "undefined".into(),
        Some(Value::Null) => "null".into(),
        // Array.prototype.toString: join(","), null and undefined elements as "".
        Some(Value::Array(items)) => items
            .iter()
            .map(|i| match i {
                Value::Null => String::new(),
                i if js::is_undefined(i) => String::new(),
                i => template(Some(i)),
            })
            .collect::<Vec<_>>()
            .join(","),
        Some(Value::Bool(b)) => b.to_string(),
        Some(n) if js::as_number(n).is_some() => {
            js::number_to_string(js::as_number(n).unwrap_or(0.0))
        }
        Some(v) => text(Some(v)).unwrap_or_else(|| "[object Object]".into()),
    }
}

pub fn tokenize(v: Option<&Value>) -> Result<Vec<String>, String> {
    match (v, text(v)) {
        (_, Some(s)) => Ok(tokenize_str(&s)),
        (None, _) => Err(type_error(
            "Cannot read properties of undefined (reading 'toLowerCase')",
        )),
        (Some(Value::Null), _) => Err(type_error(
            "Cannot read properties of null (reading 'toLowerCase')",
        )),
        _ => Err(type_error("text.toLowerCase is not a function")),
    }
}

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
