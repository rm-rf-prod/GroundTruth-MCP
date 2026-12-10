//! The brand mark (parts.mjs mark): sources converge on one point that rests on a measured baseline.

use crate::intl::to_fixed;
use crate::jsv::{R, V, add, dflt, n, num, st, to_n, type_error};
use crate::shapes::{circle, line, rect};
use crate::theme::{LINE3, TEAL, TEXT2};
use serde_json::json;

/// +(base + f * s).toFixed(2): a sum that came out as a string has no toFixed.
fn at(base: &V, name: &str, f: f64, s: &V) -> R<f64> {
    match add(base, &num(f * to_n(s))) {
        V::String(_) => Err(type_error(&format!(
            "({name} + (f * s)).toFixed is not a function"
        ))),
        sum => Ok(to_n(&st(to_fixed(to_n(&sum), 2)))),
    }
}

/// The mark: sources converge on one point that rests on a measured baseline.
pub fn mark(x: &V, y: &V, s: &V) -> R<String> {
    let s = dflt(s, num(44.0));
    let sn = to_n(&s);
    let fix = |v: f64| to_n(&st(to_fixed(v, 2)));
    let sw = fix(sn * 0.05);
    let opts = json!({ "r": num(sn * 0.26), "fill": "url(#markfill)", "stroke": LINE3 });
    let mut out = vec![rect(x, y, &s, &s, &opts)?];
    for f in [0.22, 0.5, 0.78] {
        out.push(format!(
            "<path d=\"M{},{} L{},{}\" stroke=\"{TEAL}\" stroke-opacity=\"0.6\" stroke-width=\"{}\" stroke-linecap=\"round\" fill=\"none\"/>",
            n(at(x, "x", f, &s)?),
            n(at(y, "y", 0.2, &s)?),
            n(at(x, "x", 0.5, &s)?),
            n(at(y, "y", 0.58, &s)?),
            n(sw)
        ));
    }
    let (x1, y1) = (at(x, "x", 0.2, &s)?, at(y, "y", 0.76, &s)?);
    let (x2, y2) = (at(x, "x", 0.8, &s)?, at(y, "y", 0.76, &s)?);
    let extra = json!({ "stroke-linecap": "round" });
    out.push(line(
        &num(x1),
        &num(y1),
        &num(x2),
        &num(y2),
        &st(TEXT2),
        &num(sw),
        &extra,
    ));
    let (cx, cy) = (at(x, "x", 0.5, &s)?, at(y, "y", 0.58, &s)?);
    out.push(circle(
        &num(cx),
        &num(cy),
        &num(fix(sn * 0.09)),
        &json!({ "fill": TEAL }),
    ));
    Ok(out.join("\n"))
}
