//! One metric row of the performance image (performance.mjs).

use crate::jsv::{self, R, V, get, is_str, num, round, st, to_n};
use crate::performance::{BAR_H, PAD, PITCH, wrap};
use crate::shapes::{line_n, t, text};
use crate::svg::{esc, esc_str, hbar};
use crate::theme::{BAR, BAR_MUTED, LINE, M, MUTED, TEAL, TEXT, TEXT2};
use crate::verdict::verdict;
use crate::verdict::with_unit;
use serde_json::json;

/// One metric row: label lines, the two bars with their values and the verdict at the right edge.
pub(crate) fn row(
    m: &V,
    i: usize,
    ry: f64,
    (x0, bar_max, verdict_right): (f64, f64, f64),
) -> R<Vec<String>> {
    let mid = ry + PITCH / 2.0;
    let mut p = Vec::new();
    if i > 0 {
        p.push(line_n(M + PAD, ry + 0.5, verdict_right, ry + 0.5, LINE));
    }
    let lines = wrap(&get(m, "label")?)?;
    let count = lines.len() as f64;
    for (j, l) in lines.iter().enumerate() {
        let ly = mid + 6.0 + (j as f64 - (count - 1.0) / 2.0) * 22.0;
        p.push(t(M + PAD, ly, l.as_str(), json!({ "size": 18 }))?);
    }
    if is_str(&get(m, "better")?, "higher") {
        let ly = mid + 6.0 + ((count + 1.0) / 2.0) * 22.0 - 2.0;
        p.push(t(
            M + PAD,
            ly,
            "higher is better",
            json!({ "size": 14, "mono": true, "fill": MUTED }),
        )?);
    }
    let (before, after) = (get(m, "before")?, get(m, "after")?);
    let max = jsv::max(to_n(&before), to_n(&after));
    let (label, unit) = (get(m, "label")?, get(m, "unit")?);
    let bars = [
        (&before, BAR_MUTED, TEXT2, "Node.js"),
        (&after, BAR, TEXT, "native"),
    ];
    for (j, (v, fill, ink, name)) in bars.into_iter().enumerate() {
        let by = round(mid - BAR_H - 2.0 + j as f64 * (BAR_H + 4.0));
        let len = jsv::max(2.0, round(to_n(v) / max * bar_max));
        p.push(format!(
            "<g><title>{}, {name}: {}</title>",
            esc(&label),
            esc_str(&with_unit(v, &unit))
        ));
        p.push(hbar(
            &num(x0),
            &num(by),
            &num(len),
            &num(BAR_H),
            &st(fill),
            &num(3.0),
        ));
        let weight = if j == 1 { 600 } else { 400 };
        let o = json!({ "size": 15, "fill": ink, "weight": weight, "cls": "t" });
        p.push(t(x0 + len + 10.0, by + 13.5, with_unit(v, &unit), o)?);
        p.push("</g>".to_owned());
    }
    let v = verdict(m)?;
    let tone = if v.improved { TEAL } else { TEXT };
    let spans = json!([[v.factor, { "weight": 700, "fill": tone, "size": 28 }], [format!(" {}", v.word), { "fill": TEXT2, "size": 17 }]]);
    p.push(text(
        &num(verdict_right),
        &num(mid + 9.0),
        &spans,
        &json!({ "anchor": "end", "cls": "t" }),
    )?);
    Ok(p)
}
