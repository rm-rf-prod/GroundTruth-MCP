//! SVG string helpers and the document frame (svg.mjs): escaping, attributes, bars, the glow filter.

use crate::jsv::{
    self, Props, R, V, add, destructure_err, dflt, get, is_undef, num, st, to_n, to_s,
};
use crate::theme::{BG0, BG1, CARD, CARD2, LINE3, MONO, SANS, TEAL};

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

/// Horizontal bar, square at the baseline, rounded data end.
pub fn hbar(x: &V, y: &V, w: &V, h: &V, fill: &V, r: &V) -> String {
    if to_n(w) <= 0.0 {
        return String::new();
    }
    let r = dflt(r, num(4.0));
    let rr = jsv::min(jsv::min(to_n(&r), to_n(w) / 2.0), to_n(h) / 2.0);
    let (xw, yh, yr) = (add(x, w), add(y, h), add(y, &num(rr)));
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

const FRAME_R: f64 = 20.0;

/// Full SVG document: accessible name and description, font classes, frame, dot grid and a top wash.
pub fn svg_doc(o: &V) -> R<String> {
    if o.is_null() || is_undef(o) {
        return Err(destructure_err(o, "w", None));
    }
    let (w, h, id) = (
        to_s(&get(o, "w")?),
        to_s(&get(o, "h")?),
        to_s(&get(o, "id")?),
    );
    let (title, desc) = (esc(&get(o, "title")?), esc(&get(o, "desc")?));
    let defs = to_s(&dflt(&get(o, "defs")?, st("")));
    let body = to_s(&get(o, "body")?);
    let (w1, h1) = (
        to_s(&num(to_n(&get(o, "w")?) - 1.0)),
        to_s(&num(to_n(&get(o, "h")?) - 1.0)),
    );
    let fr = to_s(&num(FRAME_R - 0.5));
    Ok(format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\" role=\"img\" aria-labelledby=\"{id}-title {id}-desc\">\n<title id=\"{id}-title\">{title}</title>\n<desc id=\"{id}-desc\">{desc}</desc>\n<defs>\n<style>\ntext {{ font-family: {SANS}; }}\n.m {{ font-family: {MONO}; }}\n.t {{ font-variant-numeric: tabular-nums; }}\n</style>\n<linearGradient id=\"bgfill\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"{BG1}\"/><stop offset=\"1\" stop-color=\"{BG0}\"/></linearGradient>\n<linearGradient id=\"aura\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"{TEAL}\" stop-opacity=\"0.11\"/><stop offset=\"0.35\" stop-color=\"{TEAL}\" stop-opacity=\"0.035\"/><stop offset=\"0.7\" stop-color=\"{TEAL}\" stop-opacity=\"0\"/></linearGradient>\n<pattern id=\"dots\" width=\"24\" height=\"24\" patternUnits=\"userSpaceOnUse\"><circle cx=\"1\" cy=\"1\" r=\"1\" fill=\"#ffffff\" fill-opacity=\"0.055\"/></pattern>\n<linearGradient id=\"panelfill\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"{CARD2}\"/><stop offset=\"1\" stop-color=\"{CARD}\"/></linearGradient>\n<linearGradient id=\"markfill\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"1\"><stop offset=\"0\" stop-color=\"#1b2d28\"/><stop offset=\"1\" stop-color=\"{CARD}\"/></linearGradient>\n<filter id=\"lift\" x=\"-5%\" y=\"-5%\" width=\"110%\" height=\"120%\"><feDropShadow dx=\"0\" dy=\"8\" stdDeviation=\"10\" flood-color=\"#000000\" flood-opacity=\"0.38\"/></filter>\n<clipPath id=\"frame\"><rect width=\"{w}\" height=\"{h}\" rx=\"{FRAME_R}\"/></clipPath>\n{defs}\n</defs>\n<g clip-path=\"url(#frame)\">\n<rect width=\"{w}\" height=\"{h}\" fill=\"url(#bgfill)\"/>\n<rect width=\"{w}\" height=\"{h}\" fill=\"url(#dots)\"/>\n<rect width=\"{w}\" height=\"{h}\" fill=\"url(#aura)\"/>\n{body}\n</g>\n<rect x=\"0.5\" y=\"0.5\" width=\"{w1}\" height=\"{h1}\" rx=\"{fr}\" fill=\"none\" stroke=\"{LINE3}\"/>\n</svg>\n"
    ))
}

/// Soft glow filter, used once per image at most, on the element that carries the meaning.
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
