//! The sources panel of the hero image: pills, strands and the ruler that meet at one verified answer (hero.mjs).

use crate::jsv::{R, num, round};
use crate::metrics::mono_width;
use crate::parts::panel;
use crate::shapes::{circle_n, line_n, rect_n, t};
use crate::theme::{BG0, CARD, LINE2, LINE3, TEAL, TEXT, TEXT2};
use serde_json::json;

const SOURCES: [&[&str]; 2] = [
    &["llms.txt", "docs", "GitHub"],
    &["npm", "PyPI", "MDN", "OWASP"],
];

pub fn sources_panel(x: f64, y: f64, w: f64, h: f64) -> R<Vec<String>> {
    let mut out = panel(
        &num(x),
        &num(y),
        &num(w),
        &num(h),
        &json!({ "title": "Sources", "tag": "at request time" }),
    )?;
    let (cx, ground) = (x + w / 2.0, y + 338.0);
    let (mut pills, mut strands) = (Vec::new(), Vec::new());
    for (r, row) in SOURCES.iter().enumerate() {
        let py = y + 96.0 + r as f64 * 52.0;
        for (i, label) in row.iter().enumerate() {
            let px = cx + (i as f64 - (row.len() as f64 - 1.0) / 2.0) * 104.0;
            let pw = round(mono_width(label, 14.0)) + 28.0;
            pills.push(rect_n(
                px - pw / 2.0,
                py,
                pw,
                32.0,
                json!({ "r": 16, "fill": CARD, "stroke": LINE3 }),
            )?);
            let o = json!({ "size": 14, "mono": true, "fill": TEXT2, "anchor": "middle" });
            pills.push(t(px, py + 21.0, *label, o)?);
            let y0 = py + 32.0;
            let span = ground - 10.0 - y0;
            let (c1, c2, bottom) = (y0 + span * 0.55, ground - 10.0 - span * 0.5, ground - 10.0);
            strands.push(format!(
                "<path d=\"M{},{} C{},{} {},{} {},{}\" fill=\"none\" stroke=\"url(#strand)\" stroke-width=\"1.5\"/>",
                n(px), n(y0), n(px), n(c1), n(cx), n(c2), n(cx), n(bottom)
            ));
        }
    }
    out.extend(strands);
    out.extend(pills);

    out.push(line_n(
        x + 28.0,
        ground + 0.5,
        x + w - 28.0,
        ground + 0.5,
        LINE3,
    ));
    let (mut tx, mut i) = (x + 28.0, 0);
    while tx <= x + w - 28.0 {
        let (end, tone) = if i % 5 == 0 {
            (10.0, LINE3)
        } else {
            (5.0, LINE2)
        };
        out.push(line_n(tx + 0.5, ground + 1.0, tx + 0.5, ground + end, tone));
        tx += 14.0;
        i += 1;
    }
    out.push(circle_n(
        cx,
        ground,
        26.0,
        json!({ "fill": TEAL, "fill-opacity": 0.08 }),
    ));
    out.push(circle_n(
        cx,
        ground,
        15.0,
        json!({ "fill": "none", "stroke": TEAL, "stroke-opacity": 0.4 }),
    ));
    out.push(circle_n(
        cx,
        ground,
        6.5,
        json!({ "fill": TEAL, "filter": "url(#glow)" }),
    ));
    let o = json!({ "size": 16, "weight": 600, "mono": true, "fill": TEAL, "anchor": "middle" });
    out.push(t(cx, ground + 46.0, "verified answer", o)?);

    let (bx, bw, by) = (x + 40.0, w - 80.0, ground + 70.0);
    out.push(rect_n(
        bx,
        by,
        bw,
        78.0,
        json!({ "r": 10, "fill": BG0, "stroke": LINE2 }),
    )?);
    for (i, (s, fill, weight)) in [
        ("## Evidence", TEXT, 700),
        ("- Fetched live, sources listed", TEXT2, 400),
        ("- Topic coverage: 1/1 terms", TEXT2, 400),
    ]
    .into_iter()
    .enumerate()
    {
        out.push(t(
            bx + 18.0,
            by + 25.0 + i as f64 * 21.0,
            s,
            json!({ "size": 14, "mono": true, "fill": fill, "weight": weight }),
        )?);
    }
    Ok(out)
}

fn n(x: f64) -> String {
    crate::jsv::n(x)
}
