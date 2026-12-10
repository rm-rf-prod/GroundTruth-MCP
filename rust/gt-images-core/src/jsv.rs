//! JS value semantics over serde_json values. The drawing code is called with JSON-shaped
//! arguments of any type; the original's coercions and TypeErrors are part of what it returns.

use crate::jsnum;
use serde_json::{Map, Value};

mod markers;
mod ops;
mod props;
pub use ops::{
    Props, add, entries, iter, join, max, min, own_entries, pattern_err, same_value_zero, slice,
    strict_eq,
};
pub use props::{array_index, at, destructure_err, get, method, read_err};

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
    if is_undef(v) {
        return Kind::Undef;
    }
    if let Some(n) = markers::as_number(v) {
        return Kind::Num(n);
    }
    match v {
        Value::Null => Kind::Null,
        Value::Bool(b) => Kind::Bool(*b),
        Value::String(s) => Kind::Str(s.clone()),
        Value::Array(a) => Kind::Arr(a),
        Value::Object(o) => {
            if let Some(s) = markers::string_text(v) {
                return Kind::Str(s);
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
pub(crate) fn fun(name: &str) -> V {
    serde_json::json!({ "$fn": name })
}

pub fn undef() -> V {
    markers::undefined()
}
pub fn num(n: f64) -> V {
    markers::number(n)
}
pub fn st(s: impl Into<String>) -> V {
    Value::String(s.into())
}
pub fn is_undef(v: &V) -> bool {
    markers::is_undefined(v)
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
        Kind::Num(n) => jsnum::number_to_string(n),
        Kind::Str(s) => s,
        Kind::Arr(a) => {
            let parts: Vec<String> = a
                .iter()
                .map(|x| if nullish(x) { String::new() } else { to_s(x) })
                .collect();
            parts.join(",")
        }
        Kind::Set(_) => "[object Set]".into(), // recorded-literal: the tag Object.prototype.toString gives a Set
        Kind::Obj(_) => "[object Object]".into(), // recorded-literal: the tag Object.prototype.toString gives a plain object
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

/// A number as the template literal prints it.
pub fn n(x: f64) -> String {
    jsnum::number_to_string(x)
}

/// Math.round.
pub fn round(x: f64) -> f64 {
    jsnum::math_round(x)
}
