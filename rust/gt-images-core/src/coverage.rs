//! Coverage, 1600x900: libraries per language ecosystem as one ranked bar series (coverage.mjs).
//! Every bar carries its value at the tip, so no value axis is drawn.

use crate::ecos::top_ecosystems;
use crate::jsv::{self, Kind, R, V, get, kind, method, num, round, to_n, to_s, truthy, undef};
use crate::shapes::{line_n, t, text};
use crate::theme::{self, BAR, BAR_MUTED, MUTED, TEXT, TEXT2, esc, hbar_n};
use serde_json::json;

pub const W: f64 = 1600.0;
pub const H: f64 = 900.0;

fn label_count(m: &V) -> R<String> {
    Ok(format!(
        "{} {}",
        to_s(&get(m, "label")?),
        to_s(&get(m, "count")?)
    ))
}

fn members(r: &V) -> R<String> {
    let list = get(r, "members")?;
    method(&list, "r.members", "map")?;
    let Kind::Arr(items) = kind(&list) else {
        return Ok(String::new());
    };
    Ok(items
        .iter()
        .map(label_count)
        .collect::<R<Vec<_>>>()?
        .join(", "))
}

pub fn coverage_svg(stats: &V) -> R<String> {
    let rows = top_ecosystems(stats, &undef())?;
    let mut p: Vec<String> = Vec::new();
    let eco_count =
        |stats: &V| -> R<String> { Ok(to_s(&get(&get(stats, "ecosystems")?, "length")?)) };

    let heading = format!(
        "{} libraries across {} ecosystems",
        to_s(&get(stats, "libraries")?),
        eco_count(stats)?
    );
    p.push(t(
        72.0,
        104.0,
        heading,
        json!({ "size": 36, "weight": 600 }),
    )?);
    let sub = "Registry entries per language ecosystem. A library that supports several ecosystems counts in each.";
    p.push(t(72.0, 144.0, sub, json!({ "size": 21, "fill": TEXT2 }))?);

    let (top, bottom) = (206.0, H - 72.0);
    let len = to_n(&get(&rows, "length")?);
    let pitch = jsv::min(44.0, (bottom - top) / len);
    let bar_h = jsv::min(24.0, round(pitch * 0.58));
    method(&rows, "rows", "map")?;
    let Kind::Arr(items) = kind(&rows) else {
        return Ok(String::new());
    }; // INFALLIBLE: method() passed, rows is an array
    let widths = items
        .iter()
        .map(|r| theme::text_width(&get(r, "label")?, &num(20.0), &undef()))
        .collect::<R<Vec<_>>>()?;
    let label_right = 72.0
        + (widths
            .iter()
            .fold(f64::NEG_INFINITY, |a, b| jsv::max(a, *b))
            + 8.0)
            .ceil();
    let x0 = label_right + 24.0;
    let counts = items
        .iter()
        .map(|r| get(r, "count").map(|c| to_n(&c)))
        .collect::<R<Vec<_>>>()?;
    let max = counts
        .iter()
        .fold(f64::NEG_INFINITY, |a, b| jsv::max(a, *b));
    let scale = (W - 72.0 - 80.0 - x0) / max;

    for (i, r) in items.iter().enumerate() {
        let cy = round(top + pitch * i as f64 + pitch / 2.0);
        let count = get(r, "count")?;
        let bar_len = jsv::max(2.0, round(to_n(&count) * scale));
        let other = truthy(&get(r, "other")?);
        let label = get(r, "label")?;
        p.push(format!(
            "<g><title>{}: {}</title>",
            esc(&label),
            to_s(&count)
        ));
        let fill = json!({ "size": 20, "fill": if other { TEXT2 } else { TEXT }, "anchor": "end" });
        p.push(text(&num(label_right), &num(cy + 7.0), &label, &fill)?);
        p.push(hbar_n(
            x0,
            cy - bar_h / 2.0,
            bar_len,
            bar_h,
            if other { BAR_MUTED } else { BAR },
        ));
        p.push(t(
            x0 + bar_len + 12.0,
            cy + 7.0,
            to_s(&count),
            json!({ "size": 19, "weight": 600, "fill": TEXT }),
        )?);
        if other {
            let detail = members(r)?;
            let dx = x0 + bar_len + 12.0 + theme::width(&to_s(&count), 19.0, 600.0)? + 22.0;
            p.push(t(
                dx,
                cy + 6.0,
                detail,
                json!({ "size": 16, "mono": true, "fill": MUTED }),
            )?);
        }
        p.push("</g>".to_owned());
    }

    // Baseline the bars grow from.
    p.push(line_n(
        x0 + 0.5,
        top - 8.0,
        x0 + 0.5,
        top + pitch * len + 8.0,
        theme::LINE2,
    ));

    let listed = items
        .iter()
        .map(label_count)
        .collect::<R<Vec<_>>>()?
        .join(", ");
    let mut other_row = None;
    for r in items {
        if truthy(&get(r, "other")?) {
            other_row = Some(r);
            break;
        }
    }
    let other = match other_row {
        Some(r) => format!(" Other combines {}.", members(r)?),
        None => String::new(),
    };
    let desc = format!(
        "Horizontal bar chart of registry libraries per language ecosystem; a library that supports several ecosystems counts in each. {listed}.{other}"
    );
    theme::svg_doc(&json!({
        "w": W, "h": H, "id": "coverage",
        "title": format!("GroundTruth coverage: {} libraries across {} ecosystems", to_s(&get(stats, "libraries")?), eco_count(stats)?),
        "desc": desc, "body": p.join("\n"),
    }))
}
