//! Operators over the dynamic values: addition, Math.min and max, spread, strict equality, slice.

use super::{
    Kind, R, V, array_index, kind, method, nullish, num, st, to_n, to_s, type_error, undef,
};
use crate::jsnum;

/// The items of an iterable (array, string by code point, Set), None for anything else.
pub fn iter(v: &V) -> Option<Vec<V>> {
    match kind(v) {
        Kind::Arr(a) | Kind::Set(a) => Some(a.to_vec()),
        Kind::Str(s) => Some(s.chars().map(st).collect()),
        _ => None,
    }
}

/// The TypeError of an array pattern over a value that is not iterable.
pub fn pattern_err(v: &V) -> String {
    let what = match kind(v) {
        Kind::Undef => "undefined".into(),
        Kind::Null => "object null".into(),
        Kind::Bool(b) => format!("boolean {b}"),
        Kind::Num(n) => format!("number {}", jsnum::number_to_string(n)),
        _ => "object".into(),
    };
    type_error(&format!(
        "{what} is not iterable (cannot read property Symbol(Symbol.iterator))"
    ))
}

/// JS a + b.
pub fn add(a: &V, b: &V) -> V {
    let text = |v: &V| {
        !matches!(
            kind(v),
            Kind::Undef | Kind::Null | Kind::Bool(_) | Kind::Num(_)
        )
    };
    if text(a) || text(b) {
        st(to_s(a) + &to_s(b))
    } else {
        num(to_n(a) + to_n(b))
    }
}

/// Math.min(a, b) and Math.max(a, b): NaN wins, -0 is below 0.
pub fn min(a: f64, b: f64) -> f64 {
    pick(a, b, a < b || (a == b && a.is_sign_negative()))
}
pub fn max(a: f64, b: f64) -> f64 {
    pick(a, b, a > b || (a == b && !a.is_sign_negative()))
}
fn pick(a: f64, b: f64, first: bool) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if first {
        a
    } else {
        b
    }
}

/// The own enumerable entries an object spread copies.
pub fn own_entries(v: &V) -> Vec<(String, V)> {
    match kind(v) {
        Kind::Str(s) => s
            .encode_utf16()
            .enumerate()
            .map(|(i, u)| (i.to_string(), st(String::from_utf16_lossy(&[u]))))
            .collect(),
        Kind::Arr(a) => a
            .iter()
            .enumerate()
            .map(|(i, x)| (i.to_string(), x.clone()))
            .collect(),
        Kind::Obj(o) => o.iter().map(|(k, x)| (k.clone(), x.clone())).collect(),
        _ => Vec::new(),
    }
}

/// An object literal in progress: set keeps a key's first position, integer keys sort first.
#[derive(Default)]
pub struct Props(Vec<(String, V)>);

impl Props {
    pub fn set(&mut self, k: &str, v: V) {
        match self.0.iter_mut().find(|e| e.0 == k) {
            Some(e) => e.1 = v,
            None => self.0.push((k.to_owned(), v)),
        }
    }
    pub fn spread(&mut self, extra: &V) {
        for (k, v) in own_entries(extra) {
            self.set(&k, v);
        }
    }
    pub fn ordered(self) -> Vec<(String, V)> {
        let (mut ints, rest): (Vec<_>, Vec<_>) = self
            .0
            .into_iter()
            .partition(|(k, _)| array_index(k).is_some());
        ints.sort_by_key(|(k, _)| array_index(k));
        ints.extend(rest);
        ints
    }
}

/// a === b for the JSON-shaped values; two objects are never the same object.
pub fn strict_eq(a: &V, b: &V) -> bool {
    match (kind(a), kind(b)) {
        (Kind::Undef, Kind::Undef) | (Kind::Null, Kind::Null) => true,
        (Kind::Bool(x), Kind::Bool(y)) => x == y,
        (Kind::Num(x), Kind::Num(y)) => x == y,
        (Kind::Str(x), Kind::Str(y)) => x == y,
        _ => false,
    }
}

/// The equality of Set.has: strict, except that NaN equals NaN.
pub fn same_value_zero(a: &V, b: &V) -> bool {
    strict_eq(a, b)
        || matches!((kind(a), kind(b)), (Kind::Num(x), Kind::Num(y)) if x.is_nan() && y.is_nan())
}

/// An index argument of slice, resolved against a length.
fn bound(x: f64, len: usize) -> usize {
    let t = if x.is_nan() { 0.0 } else { x.trunc() };
    if t < 0.0 {
        (len as f64 + t).max(0.0) as usize
    } else {
        t.min(len as f64) as usize
    }
}

/// v.slice(start, end) on an array or a string.
pub fn slice(v: &V, path: &str, start: f64, end: Option<f64>) -> R<V> {
    method(v, path, "slice")?;
    Ok(match kind(v) {
        Kind::Arr(a) => {
            let (s, e) = (
                bound(start, a.len()),
                end.map_or(a.len(), |e| bound(e, a.len())),
            );
            V::Array(if s < e { a[s..e].to_vec() } else { Vec::new() })
        }
        Kind::Str(t) => {
            let units: Vec<u16> = t.encode_utf16().collect();
            let (s, e) = (
                bound(start, units.len()),
                end.map_or(units.len(), |e| bound(e, units.len())),
            );
            st(if s < e {
                String::from_utf16_lossy(&units[s..e])
            } else {
                String::new()
            })
        }
        _ => undef(), // INFALLIBLE: method() accepts only arrays and strings for slice
    })
}

/// v.join(sep) on an array: null and undefined elements print as nothing.
pub fn join(v: &V, path: &str, sep: &str) -> R<String> {
    method(v, path, "join")?;
    let items = iter(v).unwrap_or_default();
    let parts: Vec<String> = items
        .iter()
        .map(|x| if nullish(x) { String::new() } else { to_s(x) })
        .collect();
    Ok(parts.join(sep))
}

/// Object.entries(v): own enumerable string keys, integer keys first.
pub fn entries(v: &V) -> R<Vec<(String, V)>> {
    if nullish(v) {
        return Err(type_error("Cannot convert undefined or null to object"));
    }
    let mut p = Props::default();
    for (k, x) in own_entries(v) {
        p.set(&k, x);
    }
    Ok(p.ordered())
}
