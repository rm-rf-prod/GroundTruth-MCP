//! Property reads and method lookups over the dynamic values, with V8's TypeError texts.

use super::{Kind, R, V, fun, kind, len16, num, st, type_error, undef};
use crate::jsnum;

pub fn read_err(v: &V, key: &str) -> String {
    let what = if v.is_null() { "null" } else { "undefined" };
    type_error(&format!(
        "Cannot read properties of {what} (reading '{key}')"
    ))
}

/// A canonical array index: "0", "17", never "01" or "-1".
pub fn array_index(key: &str) -> Option<usize> {
    let n: u32 = key.parse().ok()?;
    (n != u32::MAX && n.to_string() == key).then_some(n as usize)
}

/// v.key, with V8's TypeError for null and undefined.
pub fn get(v: &V, key: &str) -> R<V> {
    Ok(match kind(v) {
        Kind::Undef | Kind::Null => return Err(read_err(v, key)),
        Kind::Str(s) if key == "length" => num(len16(&s) as f64),
        Kind::Str(_) if key == "anchor" => fun(key),
        Kind::Str(s) => array_index(key)
            .and_then(|i| s.encode_utf16().nth(i))
            .map_or_else(undef, |u| st(String::from_utf16_lossy(&[u]))),
        Kind::Arr(a) if key == "length" => num(a.len() as f64),
        Kind::Arr(_) if matches!(key, "fill" | "filter") => fun(key),
        Kind::Arr(a) => array_index(key)
            .and_then(|i| a.get(i))
            .cloned()
            .unwrap_or_else(undef),
        Kind::Set(a) if key == "size" => num(a.len() as f64),
        Kind::Obj(o) => o.get(key).cloned().unwrap_or_else(undef),
        Kind::Set(_) | Kind::Bool(_) | Kind::Num(_) | Kind::Fun(_) => undef(),
    })
}

/// v[i] for a number index: only whole non-negative numbers name an element.
pub fn at(v: &V, i: f64) -> R<V> {
    get(v, &jsnum::number_to_string(i))
}

/// Whether the call v.name() finds a function: arrays and strings have the ones the originals use.
pub fn method(v: &V, path: &str, name: &str) -> R<()> {
    let found = match kind(v) {
        Kind::Undef | Kind::Null => return Err(read_err(v, name)),
        Kind::Arr(_) => matches!(
            name,
            "map" | "flatMap" | "filter" | "slice" | "some" | "forEach" | "join"
        ),
        Kind::Str(_) => matches!(
            name,
            "slice" | "split" | "replace" | "toLowerCase" | "toUpperCase"
        ),
        _ => false,
    };
    if found {
        Ok(())
    } else {
        Err(type_error(&format!("{path}.{name} is not a function")))
    }
}

/// The TypeError of a destructuring pattern over null or undefined; src is how V8 names the source.
pub fn destructure_err(v: &V, key: &str, src: Option<&str>) -> String {
    let (shown, what) = if v.is_null() {
        (src.unwrap_or("object null"), "null")
    } else {
        (src.unwrap_or("undefined"), "undefined")
    };
    type_error(&format!(
        "Cannot destructure property '{key}' of '{shown}' as it is {what}."
    ))
}
