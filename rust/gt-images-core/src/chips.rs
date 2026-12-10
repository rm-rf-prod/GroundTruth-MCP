//! Chip rows of the coverage image (coverage-parts.mjs): wrapped labels and the surface panel around them.

use crate::jsv::{
    R, V, destructure_err, dflt, get, iter, max, nullish, num, to_n, type_error, undef,
};
use crate::metrics::{self};
use crate::parts::{panel, plus};
use crate::shapes::{rect, text};
use crate::theme::{CARD, LINE2, MUTED, TEXT2};
use serde_json::json;

use crate::coverage_parts::PAD;

/// Wraps chips into rows inside maxW; gives the elements and the height used.
pub fn chips(x: &V, y: &V, max_w: &V, labels: &V, opts: &V) -> R<(Vec<String>, f64)> {
    let o = dflt(opts, json!({}));
    let size = dflt(&get(&o, "size")?, num(14.0));
    let pitch = dflt(&get(&o, "pitch")?, num(36.0));
    let items = iter(labels).ok_or_else(|| type_error("labels is not iterable"))?;
    let (mut out, mut cx, mut row) = (Vec::new(), 0.0_f64, 0.0_f64);
    for label in &items {
        let cw = metrics::text_width(label, &size, &json!({ "mono": true }))?.ceil() + 22.0;
        if cx > 0.0 && cx + cw > to_n(max_w) {
            cx = 0.0;
            row += 1.0;
        }
        let (rx, ry) = (plus(x, cx), plus(y, row * to_n(&pitch)));
        let o = json!({ "r": 8, "fill": CARD, "stroke": LINE2 });
        out.push(rect(&rx, &ry, &num(cw), &num(28.0), &o)?);
        let o = json!({ "size": size, "mono": true, "fill": TEXT2 });
        out.push(text(&plus(&rx, 11.0), &plus(&ry, 19.0), label, &o)?);
        cx += cw + 8.0;
    }
    let p = to_n(&pitch);
    Ok((out, (row + 1.0) * p - (p - 28.0)))
}

/// Labelled chip rows ("what else is covered"), with the panel around them.
pub fn surface_panel(x: &V, y: &V, w: &V, rows: &V) -> R<(Vec<String>, f64)> {
    let items = iter(rows).ok_or_else(|| type_error("rows is not iterable"))?;
    let (mut body, mut cy) = (Vec::new(), plus(&plus(y, 58.0), 22.0));
    for r in &items {
        if nullish(r) {
            return Err(destructure_err(r, "label", Some(".for")));
        }
        let (label, note, list) = (get(r, "label")?, get(r, "note")?, get(r, "items")?);
        let room = num(to_n(w) - PAD * 2.0 - 236.0);
        let (found, height) = chips(&plus(&plus(x, PAD), 236.0), &cy, &room, &list, &undef())?;
        body.push(text(
            &plus(x, PAD),
            &plus(&cy, 18.0),
            &label,
            &json!({ "size": 16, "weight": 600 }),
        )?);
        body.push(text(
            &plus(x, PAD),
            &plus(&cy, 38.0),
            &note,
            &json!({ "size": 14, "fill": MUTED }),
        )?);
        body.extend(found);
        cy = plus(&cy, max(height, 44.0) + 18.0);
    }
    let h = to_n(&cy) - to_n(y);
    let mut parts = panel(x, y, w, &num(h), &json!({ "title": "Inputs and surfaces" }))?;
    parts.extend(body);
    Ok((parts, h))
}
