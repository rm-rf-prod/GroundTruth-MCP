//! What JS does with the values the recorded cases pass, wrong types included: property reads, truthiness,
//! `${}` printing, `length`, iteration and V8's TypeErrors.

use gt_core::js;
use gt_core::jsval::{prop, type_error};
use gt_core::s16::U;
use serde_json::Value;

pub use gt_core::jsval::{template, truthy};

pub fn undef() -> Value {
    js::undefined()
}

/// `v.key` for an output object: the property, or `undefined`.
pub fn read(v: &Value, key: &str) -> Result<Value, String> {
    Ok(prop(v, key)?.cloned().unwrap_or_else(undef))
}

/// `v.key` where `v` is itself a property that may be missing.
pub fn member<'a>(v: Option<&'a Value>, key: &str) -> Result<Option<&'a Value>, String> {
    match v {
        Some(v) => prop(v, key),
        None => Err(type_error(&format!(
            "Cannot read properties of undefined (reading '{key}')"
        ))),
    }
}

/// `${v.key}`.
pub fn printed(v: &Value, key: &str) -> Result<U, String> {
    Ok(template(prop(v, key)?))
}

pub fn text(v: Option<&Value>) -> Option<U> {
    v.and_then(js::string_units)
}

/// `const { key } = v`: null and undefined throw.
pub fn destructure(v: &Value, key: &str, name: &str) -> Result<(), String> {
    let what = if v.is_null() {
        "null"
    } else if js::is_undefined(v) {
        "undefined"
    } else {
        return Ok(());
    };
    Err(type_error(&format!(
        "Cannot destructure property '{key}' of '{name}' as it is {what}."
    )))
}

/// The TypeError for `name.method(..)` where `name` holds `v`.
pub fn not_callable(v: Option<&Value>, name: &str, method: &str) -> String {
    match v {
        Some(Value::Null) => type_error(&format!(
            "Cannot read properties of null (reading '{method}')"
        )),
        Some(x) if !js::is_undefined(x) => {
            type_error(&format!("{name}.{method} is not a function"))
        }
        _ => type_error(&format!(
            "Cannot read properties of undefined (reading '{method}')"
        )),
    }
}

/// `v.length`: arrays and strings, else whatever the object holds, else `undefined` (None).
pub fn length(v: Option<&Value>) -> Result<Option<f64>, String> {
    let v = match v {
        Some(v) => v,
        None => {
            return Err(type_error(
                "Cannot read properties of undefined (reading 'length')",
            ));
        }
    };
    let held = prop(v, "length")?.and_then(js::as_number);
    Ok(match v {
        Value::Array(items) => Some(items.len() as f64),
        other => js::string_units(other).map(|u| u.len() as f64).or(held),
    })
}

/// The items of `for (const x of v)` / `[...v]`: arrays, and strings by code point.
pub fn items(v: Option<&Value>, name: &str) -> Result<Vec<Value>, String> {
    match v {
        Some(Value::Array(items)) => Ok(items.clone()),
        Some(other) if js::string_units(other).is_some() => Ok(String::from_utf16_lossy(
            &js::string_units(other).unwrap_or_default(),
        )
        .chars()
        .map(|c| Value::String(c.to_string()))
        .collect()),
        _ => Err(type_error(&format!("{name} is not iterable"))),
    }
}

/// The entries of a `Map` as the bindings carry it.
pub fn map_pairs(v: Option<&Value>) -> Option<Vec<(Value, Value)>> {
    let list = v?
        .as_object()
        .filter(|o| o.len() == 1)?
        .get("$map")?
        .as_array()?;
    list.iter()
        .map(|pair| {
            let pair = pair.as_array()?;
            Some((pair.first()?.clone(), pair.get(1)?.clone()))
        })
        .collect()
}

/// `Array.prototype.join`: null and undefined print as nothing.
pub fn join_items(list: &[Value], sep: &str) -> U {
    let sep: U = sep.encode_utf16().collect();
    let mut out = U::new();
    for (i, item) in list.iter().enumerate() {
        if i > 0 {
            out.extend_from_slice(&sep);
        }
        if !(item.is_null() || js::is_undefined(item)) {
            out.extend(template(Some(item)));
        }
    }
    out
}

/// `v.join(sep)` for a `v` that may not be an array.
pub fn join_of(v: Option<&Value>, name: &str, sep: &str) -> Result<U, String> {
    match v {
        Some(Value::Array(list)) => Ok(join_items(list, sep)),
        other => Err(not_callable(other, name, "join")),
    }
}

/// `a === 0` for a number received from JS.
pub fn is_zero(v: Option<&Value>) -> bool {
    v.and_then(js::as_number) == Some(0.0)
}

/// `a >= limit` / `a > limit` helpers read the number as JS does.
pub fn number(v: Option<&Value>) -> f64 {
    gt_core::jsval::to_number(v)
}
