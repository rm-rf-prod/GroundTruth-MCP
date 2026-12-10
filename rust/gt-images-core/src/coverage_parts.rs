//! Coverage image panels: libraries per ecosystem, audit rules per category and severity, chip rows (coverage-parts.mjs).

use crate::jsv::{
    R, V, add, destructure_err, get, is_str, iter, max, method, nullish, num, st, to_n, to_s,
    truthy, undef,
};
use crate::metrics::{self, width};
use crate::parts::{minus, panel, plus};
use crate::shapes::{rect, text};
use crate::svg::{esc, hbar};
use crate::theme::{BAR, BAR_MUTED, MUTED, SEVERITIES, TEXT, TEXT2, sev};
use serde_json::json;

pub(crate) const PAD: f64 = 24.0;

pub use crate::chips::{chips, surface_panel};

/// rows.map(...): the elements of an array, or the TypeError of calling map on anything else.
fn each(v: &V, path: &str) -> R<Vec<V>> {
    method(v, path, "map")?;
    Ok(iter(v).unwrap_or_default())
}

fn widest(items: &[V], key: &str, size: f64) -> R<f64> {
    let mut top = f64::NEG_INFINITY;
    for r in items {
        top = max(
            top,
            metrics::text_width(&get(r, key)?, &num(size), &undef())?,
        );
    }
    Ok(top)
}

fn largest(items: &[V], key: &str) -> R<f64> {
    let counts = items.iter().map(|r| get(r, key)).collect::<R<Vec<V>>>()?;
    Ok(counts
        .iter()
        .fold(f64::NEG_INFINITY, |a, c| max(a, to_n(c))))
}

/// The row's center line: top + pitch * i + pitch / 2.
fn center(top: &V, pitch: &V, i: usize) -> V {
    plus(&plus(top, to_n(pitch) * i as f64), to_n(pitch) / 2.0)
}

/// Libraries per language ecosystem: one bar per ecosystem, value at the tip.
pub fn ecosystem_panel(x: &V, y: &V, w: &V, h: &V, stats: &V, pitch: &V) -> R<Vec<String>> {
    let tag = format!("{} entries", to_s(&get(stats, "libraries")?));
    let title = "Libraries by language ecosystem";
    let mut out = panel(x, y, w, h, &json!({ "title": title, "tag": tag }))?;
    let rows = get(stats, "ecosystems")?;
    let items = each(&rows, "rows")?;
    let label_w = widest(&items, "label", 16.0)?.ceil() + 16.0;
    let x0 = plus(&plus(x, PAD), label_w);
    let scale = (to_n(&add(x, w)) - PAD - 44.0 - to_n(&x0)) / largest(&items, "count")?;
    let top = plus(y, 74.0);
    for (i, r) in items.iter().enumerate() {
        let cy = center(&top, pitch, i);
        let (label, count) = (get(r, "label")?, get(r, "count")?);
        let agnostic = is_str(&label, "Language-agnostic");
        let len = max(2.0, crate::jsv::round(to_n(&count) * scale));
        out.push(format!(
            "<g><title>{}: {}</title>",
            esc(&label),
            to_s(&count)
        ));
        let o = json!({ "size": 16, "fill": if agnostic { TEXT2 } else { TEXT } });
        out.push(text(&plus(x, PAD), &plus(&cy, 5.5), &label, &o)?);
        let fill = st(if agnostic { BAR_MUTED } else { BAR });
        out.push(hbar(
            &x0,
            &minus(&cy, 6.0),
            &num(len),
            &num(12.0),
            &fill,
            &num(3.0),
        ));
        let o = json!({ "size": 15, "weight": 600, "cls": "t" });
        out.push(text(
            &plus(&plus(&x0, len), 10.0),
            &plus(&cy, 5.5),
            &st(to_s(&count)),
            &o,
        )?);
        out.push("</g>".to_owned());
    }
    let facts = get(stats, "registryFacts")?;
    let first = format!(
        "{} entries publish an llms.txt, ",
        to_s(&get(&facts, "llmsTxt")?)
    );
    let second = to_s(&get(&get(stats, "registryFacts")?, "bestPractices")?);
    let note = [
        format!("{first}{second} list curated best-practice pages."),
        "An entry for several languages counts in each.".to_owned(),
    ];
    for (i, l) in note.iter().enumerate() {
        let ly = num(to_n(&add(y, h)) - 34.0 + i as f64 * 20.0);
        out.push(text(
            &plus(x, PAD),
            &ly,
            &st(l),
            &json!({ "size": 14, "fill": MUTED }),
        )?);
    }
    Ok(out)
}

/// The count of one severity inside a row: r.severity[s].
fn severity(r: &V, s: &str) -> R<V> {
    get(&get(r, "severity")?, s)
}

/// Audit rules per category, stacked by severity.
pub fn audit_panel(x: &V, y: &V, w: &V, h: &V, stats: &V, pitch: &V) -> R<Vec<String>> {
    if nullish(stats) {
        return Err(destructure_err(stats, "audit", Some("stats")));
    }
    let audit = get(stats, "audit")?;
    let tag = format!("{} rules", to_s(&get(&audit, "total")?));
    let mut out = panel(
        x,
        y,
        w,
        h,
        &json!({ "title": "Audit rules by category", "tag": tag }),
    )?;
    let items = each(&get(&audit, "categories")?, "rows")?;
    let label_w = widest(&items, "name", 16.0)?.ceil() + 18.0;
    let x0 = plus(&plus(x, PAD), label_w);
    let unit = (to_n(&add(x, w)) - PAD - 36.0 - to_n(&x0)) / largest(&items, "total")?;
    let top = plus(y, 74.0);
    for (i, r) in items.iter().enumerate() {
        let cy = center(&top, pitch, i);
        let (name, total) = (get(r, "name")?, get(r, "total")?);
        let mut parts = Vec::new();
        for s in SEVERITIES {
            parts.push(format!("{} {s}", to_s(&severity(r, s)?)));
        }
        out.push(format!(
            "<g><title>{}: {} rules ({})</title>",
            esc(&name),
            to_s(&total),
            parts.join(", ")
        ));
        out.push(text(
            &plus(x, PAD),
            &plus(&cy, 5.5),
            &name,
            &json!({ "size": 16 }),
        )?);
        let mut sx = x0.clone();
        for s in SEVERITIES {
            let n = severity(r, s)?;
            if !truthy(&n) {
                continue;
            }
            let sw = to_n(&n) * unit;
            let o = json!({ "r": 2.5, "fill": sev(s), "stroke": null });
            out.push(rect(
                &sx,
                &minus(&cy, 6.0),
                &num(max(2.0, sw - 2.0)),
                &num(12.0),
                &o,
            )?);
            sx = plus(&sx, sw);
        }
        let o = json!({ "size": 15, "weight": 600, "cls": "t" });
        out.push(text(
            &plus(&sx, 8.0),
            &plus(&cy, 5.5),
            &st(to_s(&total)),
            &o,
        )?);
        out.push("</g>".to_owned());
    }
    let (mut lx, ly) = (plus(x, PAD), to_n(&add(y, h)) - 28.0);
    for s in SEVERITIES {
        let label = format!("{s} {}", to_s(&severity(&audit, s)?));
        let o = json!({ "r": 3, "fill": sev(s), "stroke": null });
        out.push(rect(&lx, &num(ly - 11.0), &num(14.0), &num(14.0), &o)?);
        let o = json!({ "size": 15, "fill": TEXT2, "cls": "t" });
        out.push(text(&plus(&lx, 22.0), &num(ly + 1.0), &st(&label), &o)?);
        lx = plus(&lx, 22.0 + width(&label, 15.0, 400.0) + 26.0);
    }
    Ok(out)
}
