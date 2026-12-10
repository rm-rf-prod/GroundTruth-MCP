//! Shared visual tokens and SVG string helpers for the README images (theme.mjs).

use crate::jsv::{
    self, Props, R, V, dflt, get, is_str, is_undef, iter, num, st, to_n, to_s, truthy, type_error,
};
use serde_json::json;

pub const BG: &str = "#0a0d0c";
pub const CARD: &str = "#111715";
pub const CARD2: &str = "#161e1b";
pub const LINE: &str = "#1f2925";
pub const LINE2: &str = "#2b3833";
pub const TEXT: &str = "#f1f5f3";
pub const TEXT2: &str = "#a9b5b0";
pub const MUTED: &str = "#808d88";
pub const TEAL: &str = "#00d4aa";
pub const GRAY: &str = "#66736e";
pub const BAR: &str = "#00ae8b";
pub const BAR_MUTED: &str = "#5d6b66";

pub const SANS: &str = "Inter, -apple-system, BlinkMacSystemFont, 'Segoe UI', 'Ubuntu Sans', 'Helvetica Neue', Ubuntu, Arial, sans-serif";
pub const MONO: &str = "'JetBrains Mono', 'SF Mono', SFMono-Regular, Menlo, Consolas, 'Ubuntu Sans Mono', 'Ubuntu Mono', 'DejaVu Sans Mono', monospace";

pub fn esc_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
    out
}

pub fn esc(v: &V) -> String {
    esc_str(&to_s(v))
}

/// Key="value" pairs of an object literal: undefined, null and false values are left out.
pub fn attrs(p: Props) -> String {
    let kept = p
        .ordered()
        .into_iter()
        .filter(|(_, v)| !is_undef(v) && !v.is_null() && *v != V::Bool(false));
    kept.map(|(k, v)| format!("{k}=\"{}\"", esc(&v)))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Horizontal bar, square at the baseline, rounded data-end.
pub fn hbar(x: &V, y: &V, w: &V, h: &V, fill: &V, r: &V) -> String {
    let r = dflt(r, num(4.0));
    let rr = jsv::min(jsv::min(to_n(&r), to_n(w) / 2.0), to_n(h) / 2.0);
    if to_n(w) <= 0.0 {
        return String::new();
    }
    let (xw, yh, yr) = (jsv::add(x, w), jsv::add(y, h), jsv::add(y, &num(rr)));
    let back = |v: &V| to_s(&num(to_n(v) - rr));
    let yh_back = to_s(&num(to_n(&yh) - rr));
    format!(
        "<path d=\"M{},{}H{}Q{},{} {},{}V{}Q{},{} {},{}H{}Z\" fill=\"{}\"/>",
        to_s(x),
        to_s(y),
        back(&xw),
        to_s(&xw),
        to_s(y),
        to_s(&xw),
        to_s(&yr),
        yh_back,
        to_s(&xw),
        to_s(&yh),
        back(&xw),
        to_s(&yh),
        to_s(x),
        to_s(fill)
    )
}

pub fn hbar_n(x: f64, y: f64, w: f64, h: f64, fill: &str) -> String {
    hbar(&num(x), &num(y), &num(w), &num(h), &st(fill), &jsv::undef())
}

/// Rough advance width, used to size chips and place trailing labels.
pub fn text_width(s: &V, size: &V, opts: &V) -> R<f64> {
    let o = dflt(opts, json!({}));
    let mono = dflt(&get(&o, "mono")?, V::Bool(false));
    let weight = dflt(&get(&o, "weight")?, num(400.0));
    if truthy(&mono) {
        return Ok(to_n(&get(s, "length")?) * to_n(size) * 0.6);
    }
    let items = iter(s).ok_or_else(|| type_error("str is not iterable"))?;
    let mut em = 0.0;
    for ch in &items {
        let t = to_s(ch);
        let has = |set: &str| t.chars().any(|c| set.contains(c));
        em += if has("ilj.,:;'|!") || is_str(ch, " ") {
            0.27
        } else if has("mwMW") {
            0.86
        } else if t.chars().any(|c| c.is_ascii_uppercase()) {
            0.66
        } else if t.chars().any(|c| c.is_ascii_digit()) {
            0.57
        } else {
            0.53
        };
    }
    Ok(em * to_n(size) * if to_n(&weight) >= 600.0 { 1.05 } else { 1.0 })
}

/// textWidth for a string, a size and a weight, with the plain-number result the drawing code uses.
pub fn width(s: &str, size: f64, weight: f64) -> R<f64> {
    text_width(&st(s), &num(size), &json!({ "weight": weight }))
}

/// Full SVG document with accessible name and description and the font classes.
pub fn svg_doc(o: &V) -> R<String> {
    if o.is_null() || is_undef(o) {
        let what = if o.is_null() {
            "'object null' as it is null"
        } else {
            "'undefined' as it is undefined"
        };
        return Err(type_error(&format!(
            "Cannot destructure property 'w' of {what}."
        )));
    }
    let (w, h, id) = (
        to_s(&get(o, "w")?),
        to_s(&get(o, "h")?),
        to_s(&get(o, "id")?),
    );
    let (title, desc) = (esc(&get(o, "title")?), esc(&get(o, "desc")?));
    let defs = to_s(&dflt(&get(o, "defs")?, st("")));
    let body = to_s(&get(o, "body")?);
    Ok(format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\" role=\"img\" aria-labelledby=\"{id}-title {id}-desc\">\n<title id=\"{id}-title\">{title}</title>\n<desc id=\"{id}-desc\">{desc}</desc>\n<defs>\n<style>\ntext {{ font-family: {SANS}; }}\n.m {{ font-family: {MONO}; }}\n.t {{ font-variant-numeric: tabular-nums; }}\n</style>\n{defs}\n</defs>\n<rect width=\"{w}\" height=\"{h}\" fill=\"{BG}\"/>\n{body}\n</svg>\n"
    ))
}

/// Soft glow filter; used once per image at most, on the element that carries the meaning.
pub fn glow_filter(id: &V, blur: &V, opacity: &V) -> String {
    let (blur, opacity) = (dflt(blur, num(8.0)), dflt(opacity, num(0.55)));
    format!(
        "<filter id=\"{}\" x=\"-100%\" y=\"-100%\" width=\"300%\" height=\"300%\">\n<feGaussianBlur in=\"SourceGraphic\" stdDeviation=\"{}\" result=\"b\"/>\n<feComponentTransfer in=\"b\" result=\"g\"><feFuncA type=\"linear\" slope=\"{}\"/></feComponentTransfer>\n<feMerge><feMergeNode in=\"g\"/><feMergeNode in=\"SourceGraphic\"/></feMerge>\n</filter>",
        to_s(id),
        to_s(&blur),
        to_s(&opacity)
    )
}

pub fn glow(id: &str, blur: f64, opacity: f64) -> String {
    glow_filter(&st(id), &num(blur), &num(opacity))
}
