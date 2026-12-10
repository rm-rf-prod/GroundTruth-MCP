//! JS value semantics over serde_json values. The drawing code is called with JSON-shaped
//! arguments of any type; the original's coercions and TypeErrors are part of what it returns.

use gt_core::{js, jsnum};
use serde_json::{Map, Value};

mod ops;
pub use ops::{
    Props, add, iter, max, min, own_entries, pattern_err, same_value_zero, slice, strict_eq,
};

pub type V = Value;
pub type R<T> = Result<T, String>;

pub enum Kind<'a> {
    Undef,
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(&'a [V]),
    Set(&'a [V]),
    Obj(&'a Map<String, V>),
    Fun(String),
}

pub fn kind(v: &V) -> Kind<'_> {
    if js::is_undefined(v) {
        return Kind::Undef;
    }
    if let Some(n) = js::as_number(v) {
        return Kind::Num(n);
    }
    match v {
        Value::Null => Kind::Null,
        Value::Bool(b) => Kind::Bool(*b),
        Value::String(s) => Kind::Str(s.clone()),
        Value::Array(a) => Kind::Arr(a),
        Value::Object(o) => {
            if let Some(u) = js::string_units(v) {
                return Kind::Str(String::from_utf16_lossy(&u));
            }
            if let (1, Some(Value::String(name))) = (o.len(), o.get("$fn")) {
                return Kind::Fun(name.clone());
            }
            match o.get("$set") {
                Some(Value::Array(a)) if o.len() == 1 => Kind::Set(a),
                _ => Kind::Obj(o),
            }
        }
        Value::Number(_) => Kind::Num(f64::NAN), // INFALLIBLE: as_number reads every JSON number
    }
}

/// A built-in method read off a value (Array fill, String anchor): it prints as native code.
fn fun(name: &str) -> V {
    serde_json::json!({ "$fn": name })
}

pub fn undef() -> V {
    js::undefined()
}
pub fn num(n: f64) -> V {
    js::number(n)
}
pub fn st(s: impl Into<String>) -> V {
    Value::String(s.into())
}
pub fn is_undef(v: &V) -> bool {
    js::is_undefined(v)
}
pub fn nullish(v: &V) -> bool {
    v.is_null() || is_undef(v)
}
pub fn type_error(msg: &str) -> String {
    format!("TypeError: {msg}")
}
pub fn len16(s: &str) -> usize {
    s.encode_utf16().count()
}

/// A parameter default: only undefined takes it, null stays.
pub fn dflt(v: &V, d: V) -> V {
    if is_undef(v) { d } else { v.clone() }
}

/// String(v).
pub fn to_s(v: &V) -> String {
    match kind(v) {
        Kind::Undef => "undefined".into(),
        Kind::Null => "null".into(),
        Kind::Bool(b) => b.to_string(),
        Kind::Num(n) => js::number_to_string(n),
        Kind::Str(s) => s,
        Kind::Arr(a) => {
            let parts: Vec<String> = a
                .iter()
                .map(|x| if nullish(x) { String::new() } else { to_s(x) })
                .collect();
            parts.join(",")
        }
        Kind::Set(_) => "[object Set]".into(),
        Kind::Obj(_) => "[object Object]".into(),
        Kind::Fun(name) => format!("function {name}() {{ [native code] }}"),
    }
}

/// Number(v).
pub fn to_n(v: &V) -> f64 {
    match kind(v) {
        Kind::Undef | Kind::Set(_) | Kind::Obj(_) | Kind::Fun(_) => f64::NAN,
        Kind::Null => 0.0,
        Kind::Bool(b) => f64::from(u8::from(b)),
        Kind::Num(n) => n,
        Kind::Str(s) => jsnum::to_number(&s),
        Kind::Arr(_) => jsnum::to_number(&to_s(v)),
    }
}

pub fn truthy(v: &V) -> bool {
    match kind(v) {
        Kind::Undef | Kind::Null => false,
        Kind::Bool(b) => b,
        Kind::Num(n) => n != 0.0 && !n.is_nan(),
        Kind::Str(s) => !s.is_empty(),
        Kind::Arr(_) | Kind::Set(_) | Kind::Obj(_) | Kind::Fun(_) => true,
    }
}

pub fn is_str(v: &V, s: &str) -> bool {
    matches!(kind(v), Kind::Str(x) if x == s)
}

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
        Kind::Arr(_) if key == "fill" => fun(key),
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
    get(v, &js::number_to_string(i))
}

/// Whether the call v.name() finds a function: arrays and strings have the ones the originals use.
pub fn method(v: &V, path: &str, name: &str) -> R<()> {
    let found = match kind(v) {
        Kind::Undef | Kind::Null => return Err(read_err(v, name)),
        Kind::Arr(_) => matches!(
            name,
            "map" | "flatMap" | "filter" | "slice" | "some" | "forEach"
        ),
        Kind::Str(_) => matches!(name, "slice" | "split" | "replace" | "toLowerCase"),
        _ => false,
    };
    if found {
        Ok(())
    } else {
        Err(type_error(&format!("{path}.{name} is not a function")))
    }
}

/// A number as the template literal prints it.
pub fn n(x: f64) -> String {
    js::number_to_string(x)
}

/// Math.round.
pub fn round(x: f64) -> f64 {
    js::math_round(x)
}
