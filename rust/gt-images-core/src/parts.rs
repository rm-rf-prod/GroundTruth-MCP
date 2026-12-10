//! Reusable pieces: brand mark, panel, page header, footer, stat tile (parts.mjs).

use crate::jsv::{
    R, V, add, destructure_err, dflt, get, is_str, method, nullish, num, st, to_n, to_s, truthy,
    undef,
};
use crate::metrics;

pub use crate::fit::{assert_fits, fits};
pub use crate::mark::mark;
use crate::shapes::{line, rect, text};
use crate::theme::{LINE, LINE2, M, MUTED, TEAL, TEXT2, W};
use serde_json::json;

const GAP_TEXT: &str = "(intermediate value)(intermediate value)(intermediate value)";

pub fn plus(v: &V, d: f64) -> V {
    add(v, &num(d))
}

/// v - d, with the number coercion of the operator.
pub fn minus(v: &V, d: f64) -> V {
    num(to_n(v) - d)
}

/// Lighter card: gradient fill, hairline border, soft lift. Title row and tag are optional.
pub fn panel(x: &V, y: &V, w: &V, h: &V, opts: &V) -> R<Vec<String>> {
    let o = dflt(opts, json!({}));
    if o.is_null() {
        return Err(destructure_err(&o, "title", Some(GAP_TEXT)));
    }
    let (title, tag) = (get(&o, "title")?, get(&o, "tag")?);
    let lift = dflt(&get(&o, "lift")?, V::Bool(true));
    let filter = if truthy(&lift) {
        st("url(#lift)")
    } else {
        undef()
    };
    let frame = json!({ "r": 16, "fill": "url(#panelfill)", "stroke": LINE2, "filter": filter });
    let mut out = vec![rect(x, y, w, h, &frame)?];
    let right = |d: f64| minus(&add(x, w), d);
    let hair = json!({ "stroke-opacity": 0.07 });
    let (y1, none) = (plus(y, 1.5), json!({}));
    out.push(line(
        &plus(x, 16.0),
        &y1,
        &right(16.0),
        &y1,
        &st("#ffffff"),
        &num(1.0),
        &hair,
    ));
    if truthy(&title) {
        let o = json!({ "size": 20, "weight": 600 });
        out.push(text(&plus(x, 24.0), &plus(y, 38.0), &title, &o)?);
        let rule = plus(y, 58.5);
        out.push(line(
            &plus(x, 1.0),
            &rule,
            &right(1.0),
            &rule,
            &st(LINE),
            &undef(),
            &none,
        ));
    }
    if truthy(&tag) {
        let o = json!({ "size": 14, "mono": true, "fill": MUTED, "anchor": "end" });
        out.push(text(&right(24.0), &plus(y, 37.0), &tag, &o)?);
    }
    Ok(out)
}

/// Stat tile: big value, one label line, optional note.
pub fn kpi(x: &V, y: &V, w: &V, h: &V, value: &V, label: &V, note: &V) -> R<Vec<String>> {
    let mut out = panel(x, y, w, h, &json!({}))?;
    let big = json!({ "size": 42, "weight": 700, "cls": "t" });
    out.push(text(
        &plus(x, 22.0),
        &plus(y, 52.0),
        &st(to_s(value)),
        &big,
    )?);
    let name = json!({ "size": 17, "fill": TEXT2 });
    out.push(text(&plus(x, 22.0), &plus(y, 82.0), label, &name)?);
    if truthy(note) {
        let o = json!({ "size": 14, "mono": true, "fill": MUTED });
        out.push(text(&plus(x, 22.0), &plus(y, 104.0), note, &o)?);
    }
    Ok(out)
}

/// Page header: eyebrow, title, one-line subtitle. Gives the lines and the y where content may start.
pub fn header(o: &V) -> R<(Vec<String>, f64)> {
    if nullish(o) {
        return Err(destructure_err(o, "eyebrow", None));
    }
    let (eyebrow, title, subtitle) = (get(o, "eyebrow")?, get(o, "title")?, get(o, "subtitle")?);
    method(&eyebrow, "eyebrow", "toUpperCase")?;
    let (mx, upper) = (num(M), st(to_s(&eyebrow).to_uppercase()));
    let small = json!({ "size": 14, "weight": 600, "mono": true, "fill": TEAL, "ls": 2.2 });
    let mut out = vec![text(&mx, &num(82.0), &upper, &small)?];
    out.push(text(
        &mx,
        &num(130.0),
        &title,
        &json!({ "size": 40, "weight": 700, "ls": -0.8 }),
    )?);
    if truthy(&subtitle) {
        out.push(text(
            &mx,
            &num(166.0),
            &subtitle,
            &json!({ "size": 20, "fill": TEXT2 }),
        )?);
    }
    out.extend(lockup(&num(W - M), &num(64.0), &st("end"))?);
    Ok((out, if truthy(&subtitle) { 190.0 } else { 150.0 }))
}

/// Small brand lockup, right-aligned at x when anchor is "end".
pub fn lockup(x: &V, y: &V, anchor: &V) -> R<Vec<String>> {
    let anchor = dflt(anchor, st("start"));
    let tw = metrics::width("GroundTruth", 18.0, 700.0).ceil();
    let x0 = if is_str(&anchor, "end") {
        num(to_n(x) - 30.0 - 10.0 - tw)
    } else {
        x.clone()
    };
    let word = json!({ "size": 18, "weight": 700, "ls": -0.2 });
    let label = text(
        &plus(&plus(&x0, 30.0), 10.0),
        &plus(y, 18.0),
        &st("GroundTruth"),
        &word,
    )?;
    Ok(vec![mark(&x0, &minus(y, 4.0), &num(30.0))?, label])
}

/// Bottom rail: divider plus package name and repository.
pub fn footer(h: &V) -> R<Vec<String>> {
    let (y, mx) = (minus(h, 56.5), num(M));
    let small = json!({ "size": 14, "mono": true, "fill": MUTED });
    let right = json!({ "size": 14, "mono": true, "fill": MUTED, "anchor": "end" });
    let base = minus(h, 26.0);
    Ok(vec![
        line(&mx, &y, &num(W - M), &y, &st(LINE), &undef(), &json!({})),
        text(&mx, &base, &st("@groundtruth-mcp/gt-mcp"), &small)?,
        text(
            &num(W - M),
            &base,
            &st("github.com/rm-rf-prod/GroundTruth-MCP"),
            &right,
        )?,
    ])
}
