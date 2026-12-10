//! Performance, 1600x900: before/after pairs per metric, drawn as small multiples (performance.mjs).
//! Metrics carry different units, so every row has its own scale (never one shared axis).

use crate::jsv::{self, Kind, R, V, get, is_str, kind, method, n, num, round, to_n, to_s};
use crate::shapes::{rect_n, t, text};
use crate::theme::{self, BAR, BAR_MUTED, MUTED, TEXT, TEXT2, esc, hbar_n};
use crate::verdict::with_unit;
use gt_core::{rx, s16};
use serde_json::json;

pub use crate::verdict::{Verdict, verdict, verdict_value};

pub const W: f64 = 1600.0;
pub const H: f64 = 900.0;

/// A label broken into at most two lines of about max characters.
fn wrap(label: &V) -> R<Vec<String>> {
    method(label, "label", "split")?;
    let text16 = s16::u(&to_s(label));
    let words: Vec<String> = rx::fixed("\\s+", "")
        .split(&text16)
        .into_iter()
        .map(s16::string)
        .collect();
    let mut lines = vec![String::new()];
    for wd in words {
        let cur = lines.last().cloned().unwrap_or_default();
        if !cur.is_empty() && jsv::len16(&format!("{cur} {wd}")) > 28 {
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
    let mut p: Vec<String> = Vec::new();
    p.push(t(
        72.0,
        104.0,
        "Before and after",
        json!({ "size": 36, "weight": 600 }),
    )?);
    p.push(t(
        72.0,
        144.0,
        "Bars are scaled per row. Lower is better unless a row says otherwise.",
        json!({ "size": 21, "fill": TEXT2 }),
    )?);

    // Legend: two series, so it is always present.
    let mut lx = W - 72.0;
    for (label, color) in [("After", BAR), ("Before", BAR_MUTED)] {
        lx -= theme::width(label, 19.0, 400.0)? + 8.0;
        p.push(t(lx, 104.0, label, json!({ "size": 19, "fill": TEXT2 }))?);
        p.push(rect_n(
            lx - 26.0,
            89.0,
            16.0,
            16.0,
            json!({ "r": 4, "fill": color, "stroke": null }),
        )?);
        lx -= 26.0 + 28.0;
    }

    let (top, bottom) = (196.0, H - 64.0);
    let len = to_n(&get(metrics, "length")?);
    let pitch = jsv::min(150.0, (bottom - top) / len);
    let (bar_h, pair_gap) = (22.0, 6.0);
    method(metrics, "metrics", "flatMap")?;
    let Kind::Arr(items) = kind(metrics) else {
        return Err(jsv::type_error("metrics.flatMap is not a function"));
    }; // INFALLIBLE: method() passed
    let mut widest = f64::NEG_INFINITY;
    for m in items {
        for l in wrap(&get(m, "label")?)? {
            widest = jsv::max(widest, theme::width(&l, 21.0, 400.0)?);
        }
    }
    let x0 = 72.0 + widest.ceil() + 56.0;
    let verdict_right = W - 72.0;
    let bar_max = verdict_right - 300.0 - x0;

    for (i, m) in items.iter().enumerate() {
        let y = top + pitch * i as f64;
        let mid = y + pitch / 2.0;
        if i > 0 {
            p.push(format!(
                "<line x1=\"72\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"{}\"/>",
                n(y + 0.5),
                n(W - 72.0),
                n(y + 0.5),
                theme::LINE
            ));
        }
        let lines = wrap(&get(m, "label")?)?;
        let count = lines.len() as f64;
        for (j, l) in lines.iter().enumerate() {
            p.push(t(
                72.0,
                mid + 7.0 + (j as f64 - (count - 1.0) / 2.0) * 28.0,
                l.as_str(),
                json!({ "size": 21, "fill": TEXT }),
            )?);
        }
        if is_str(&get(m, "better")?, "higher") {
            p.push(t(
                72.0,
                mid + 7.0 + ((count + 1.0) / 2.0) * 28.0 - 2.0,
                "higher is better",
                json!({ "size": 15, "mono": true, "fill": MUTED }),
            )?);
        }
        let (before, after, unit, label) = (
            get(m, "before")?,
            get(m, "after")?,
            get(m, "unit")?,
            get(m, "label")?,
        );
        let max = jsv::max(to_n(&before), to_n(&after));
        let bars = [
            (&before, BAR_MUTED, TEXT2, "before"),
            (&after, BAR, TEXT, "after"),
        ];
        for (j, (v, fill, ink, name)) in bars.into_iter().enumerate() {
            let by = round(mid - bar_h - pair_gap / 2.0 + j as f64 * (bar_h + pair_gap));
            let bar_len = jsv::max(2.0, round(to_n(v) / max * bar_max));
            p.push(format!(
                "<g><title>{}, {name}: {}</title>",
                esc(&label),
                theme::esc_str(&with_unit(v, &unit))
            ));
            p.push(hbar_n(x0, by, bar_len, bar_h, fill));
            let weight = if j == 1 { 600 } else { 400 };
            p.push(t(
                x0 + bar_len + 12.0,
                by + 17.0,
                with_unit(v, &unit),
                json!({ "size": 18, "fill": ink, "weight": weight }),
            )?);
            p.push("</g>".to_owned());
        }
        let v = verdict(m)?;
        let spans = json!([[v.factor, { "weight": 700, "fill": TEXT, "size": 30 }], [format!(" {}", v.word), { "fill": TEXT2, "size": 20 }]]);
        p.push(text(
            &num(verdict_right),
            &num(mid + 10.0),
            &spans,
            &json!({ "anchor": "end" }),
        )?);
    }

    p.push(format!(
        "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"{}\"/>",
        n(x0 + 0.5),
        n(top + 12.0),
        n(x0 + 0.5),
        n(top + pitch * len - 12.0),
        theme::LINE2
    ));

    let mut parts = Vec::new();
    for m in items {
        let v = verdict(m)?;
        let unit = get(m, "unit")?;
        parts.push(format!(
            "{}: before {}, after {}, {} {}",
            to_s(&get(m, "label")?),
            with_unit(&get(m, "before")?, &unit),
            with_unit(&get(m, "after")?, &unit),
            v.factor,
            v.word
        ));
    }
    theme::svg_doc(&json!({
        "w": W, "h": H, "id": "performance",
        "title": "GroundTruth performance, before and after",
        "desc": format!("Paired horizontal bars per metric, each row on its own scale. {}.", parts.join(". ")),
        "body": p.join("\n"),
    }))
}
