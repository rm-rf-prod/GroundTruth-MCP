//! The text, rect, line and circle elements (svg.mjs); arguments of any JSON type behave as in JS.

use crate::jsv::{
    self, Kind, Props, R, V, add, dflt, get, is_str, iter, kind, nullish, num, pattern_err, st,
    to_n, truthy, undef,
};
use crate::svg::{attrs, esc};
use crate::theme::{CARD, LINE, LINE2, TEXT};
use serde_json::json;

/// One tspan: [text, { fill, weight, size, mono }] with the style part optional.
fn span(el: &V) -> R<String> {
    let items = iter(el).ok_or_else(|| pattern_err(el))?;
    let s = items.first().cloned().unwrap_or_else(undef);
    let so = dflt(&items.get(1).cloned().unwrap_or_else(undef), json!({}));
    let mut p = Props::default();
    p.set("fill", get(&so, "fill")?);
    p.set("font-weight", get(&so, "weight")?);
    p.set("font-size", get(&so, "size")?);
    p.set(
        "class",
        if truthy(&get(&so, "mono")?) {
            st("m")
        } else {
            undef()
        },
    );
    Ok(format!("<tspan {}>{}</tspan>", attrs(p), esc(&s)))
}

/// One text element. A list of spans lets a single line mix colors and weights.
pub fn text(x: &V, y: &V, content: &V, o: &V) -> R<String> {
    let o = dflt(o, json!({}));
    let size = dflt(&get(&o, "size")?, num(16.0));
    let weight = dflt(&get(&o, "weight")?, num(400.0));
    let fill = dflt(&get(&o, "fill")?, st(TEXT));
    let anchor = dflt(&get(&o, "anchor")?, st("start"));
    let mono = dflt(&get(&o, "mono")?, V::Bool(false));
    let (ls, opacity, cls) = (get(&o, "ls")?, get(&o, "opacity")?, get(&o, "cls")?);
    let body = match kind(content) {
        Kind::Arr(items) => items.iter().map(span).collect::<R<Vec<_>>>()?.concat(),
        _ => esc(content),
    };
    let mut p = Props::default();
    p.set("x", x.clone());
    p.set("y", y.clone());
    p.set("font-size", size);
    p.set(
        "font-weight",
        if matches!(kind(&weight), Kind::Num(n) if n == 400.0) {
            undef()
        } else {
            weight
        },
    );
    p.set("fill", fill);
    p.set(
        "text-anchor",
        if is_str(&anchor, "start") {
            undef()
        } else {
            anchor
        },
    );
    p.set("letter-spacing", ls);
    p.set("opacity", opacity);
    p.set(
        "class",
        if nullish(&cls) {
            if truthy(&mono) { st("m") } else { undef() }
        } else {
            cls
        },
    );
    Ok(format!("<text {}>{body}</text>", attrs(p)))
}

pub fn rect(x: &V, y: &V, w: &V, h: &V, o: &V) -> R<String> {
    let o = dflt(o, json!({}));
    let r = dflt(&get(&o, "r")?, num(12.0));
    let fill = dflt(&get(&o, "fill")?, st(CARD));
    let stroke = dflt(&get(&o, "stroke")?, st(LINE));
    let sw = dflt(&get(&o, "sw")?, num(1.0));
    let (opacity, filter) = (get(&o, "opacity")?, get(&o, "filter")?);
    // Half-pixel offset keeps 1px strokes crisp on integer coordinates.
    let off = if truthy(&stroke) && to_n(&sw) % 2.0 == 1.0 {
        0.5
    } else {
        0.0
    };
    let mut p = Props::default();
    p.set("x", add(x, &num(off)));
    p.set("y", add(y, &num(off)));
    p.set("width", num(to_n(w) - 2.0 * off));
    p.set("height", num(to_n(h) - 2.0 * off));
    p.set("rx", r);
    p.set("fill", fill);
    p.set(
        "stroke",
        if truthy(&stroke) {
            stroke.clone()
        } else {
            undef()
        },
    );
    p.set("stroke-width", if truthy(&stroke) { sw } else { undef() });
    p.set("opacity", opacity);
    p.set("filter", filter);
    Ok(format!("<rect {}/>", attrs(p)))
}

pub fn line(x1: &V, y1: &V, x2: &V, y2: &V, stroke: &V, sw: &V, extra: &V) -> String {
    let mut p = Props::default();
    for (k, v) in [("x1", x1), ("y1", y1), ("x2", x2), ("y2", y2)] {
        p.set(k, v.clone());
    }
    p.set("stroke", dflt(stroke, st(LINE2)));
    p.set("stroke-width", dflt(sw, num(1.0)));
    p.spread(&dflt(extra, json!({})));
    format!("<line {}/>", attrs(p))
}

pub fn circle(cx: &V, cy: &V, r: &V, o: &V) -> String {
    let mut p = Props::default();
    for (k, v) in [("cx", cx), ("cy", cy), ("r", r)] {
        p.set(k, v.clone());
    }
    p.spread(&dflt(o, json!({})));
    format!("<circle {}/>", attrs(p))
}

pub fn circle_n(cx: f64, cy: f64, r: f64, o: V) -> String {
    circle(&num(cx), &num(cy), &num(r), &o)
}

/// text at a numeric position, the form the drawing code uses.
pub fn t(x: f64, y: f64, content: impl Into<V>, o: V) -> R<String> {
    text(&num(x), &num(y), &content.into(), &o)
}

pub fn rect_n(x: f64, y: f64, w: f64, h: f64, o: V) -> R<String> {
    rect(&num(x), &num(y), &num(w), &num(h), &o)
}

pub fn line_n(x1: f64, y1: f64, x2: f64, y2: f64, stroke: &str) -> String {
    let u = jsv::undef();
    line(&num(x1), &num(y1), &num(x2), &num(y2), &st(stroke), &u, &u)
}
