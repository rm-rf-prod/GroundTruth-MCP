//! Performance, 1280 wide: Node.js and native binary timings per command, drawn as small multiples (performance.mjs).
//! Metrics carry different units, so every row has its own scale (never one shared axis).

use crate::jsnum::split_ws;
use crate::jsv::{self, Kind, R, V, get, kind, method, num, st, to_n, to_s};
use crate::metrics::width;
use crate::parts::{footer, header, panel};
use crate::perf_row::row;
use crate::shapes::{rect_n, t};
use crate::svg::svg_doc;
use crate::theme::{BAR, BAR_MUTED, LINE3, M, TEXT2, W};
use crate::verdict::with_unit;
use serde_json::json;

pub use crate::verdict::{Verdict, verdict, verdict_value};

pub(crate) const PAD: f64 = 28.0;
pub(crate) const PITCH: f64 = 74.0;
pub(crate) const BAR_H: f64 = 17.0;

/// A label broken into at most two lines of about 24 characters.
pub(crate) fn wrap(label: &V) -> R<Vec<String>> {
    method(label, "label", "split").map_err(|e| {
        e.replace(
            "is not a function",
            "is not a function or its return value is not iterable",
        )
    })?;
    let words = split_ws(&to_s(label));
    let mut lines = vec![String::new()];
    for wd in words {
        let cur = lines.last().cloned().unwrap_or_default();
        if !cur.is_empty() && jsv::len16(&format!("{cur} {wd}")) > 24 {
            lines.push(wd);
        } else if let Some(last) = lines.last_mut() {
            *last = if cur.is_empty() {
                wd
            } else {
                format!("{cur} {wd}")
            };
        }
    }
    lines.truncate(2);
    Ok(lines)
}

pub fn performance_svg(metrics: &V) -> R<String> {
    let intro = json!({
        "eyebrow": "Performance",
        "title": "Node.js implementation vs native binary",
        "subtitle": "One CLI call per row, offline cache, median of repeated runs, one machine. Each row has its own scale.",
    });
    let (mut p, bottom) = header(&intro)?;
    let y = bottom + 22.0;
    let len = to_n(&get(metrics, "length")?);
    let h = 58.0 + 12.0 + PITCH * len + 12.0;
    let w = W - 2.0 * M;
    let title = json!({ "title": "One-shot commands, shorter bar is faster" });
    p.extend(panel(&num(M), &num(y), &num(w), &num(h), &title)?);

    let mut lx = M + w - 24.0;
    for (label, color) in [("Native binary", BAR), ("Node.js", BAR_MUTED)] {
        lx -= width(label, 16.0, 400.0);
        p.push(t(
            lx,
            y + 37.0,
            label,
            json!({ "size": 16, "fill": TEXT2 }),
        )?);
        lx -= 24.0;
        p.push(rect_n(
            lx,
            y + 24.0,
            14.0,
            14.0,
            json!({ "r": 3, "fill": color, "stroke": null }),
        )?);
        lx -= 24.0;
    }

    method(metrics, "metrics", "flatMap")?;
    let Kind::Arr(items) = kind(metrics) else {
        return Err(jsv::type_error("metrics.flatMap is not a function"));
    }; // INFALLIBLE: method() passed, only arrays have flatMap
    let mut widest = f64::NEG_INFINITY;
    for m in items {
        for l in wrap(&get(m, "label")?)? {
            widest = jsv::max(widest, width(&l, 18.0, 400.0));
        }
    }
    let x0 = M + PAD + widest.ceil() + 32.0;
    let verdict_right = M + w - PAD;
    let bar_max = verdict_right - 168.0 - 92.0 - x0;
    let top = y + 58.0 + 12.0;

    for (i, m) in items.iter().enumerate() {
        p.extend(row(
            m,
            i,
            top + PITCH * i as f64,
            (x0, bar_max, verdict_right),
        )?);
    }
    let end = top + PITCH * len - 10.0;
    p.push(crate::shapes::line(
        &num(x0 + 0.5),
        &num(top + 10.0),
        &num(x0 + 0.5),
        &num(end),
        &st(LINE3),
        &jsv::undef(),
        &json!({}),
    ));

    let total = y + h + 28.0 + 56.0;
    p.extend(footer(&num(total))?);

    let mut parts = Vec::new();
    for m in items {
        let (v, unit) = (verdict(m)?, get(m, "unit")?);
        let (before, after) = (get(m, "before")?, get(m, "after")?);
        parts.push(format!(
            "{}: Node.js {}, native {}, {} {}",
            to_s(&get(m, "label")?),
            with_unit(&before, &unit),
            with_unit(&after, &unit),
            v.factor,
            v.word
        ));
    }
    svg_doc(&json!({
        "w": num(W), "h": num(total), "id": "performance",
        "title": "GroundTruth performance, Node.js implementation and native binary",
        "desc": format!("Paired horizontal bars per command, Node.js implementation and native binary, each row on its own scale. {}.", parts.join(". ")),
        "body": p.join("\n"),
    }))
}
