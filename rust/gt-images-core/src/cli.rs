//! CLI, 1280 wide: a terminal window showing one docs lookup, excerpted from real output (cli.mjs).
//! Columns sit at fixed x, so they align in any monospace font.

use crate::jsv::R;
use crate::jsv::num;
use crate::parts::fits;
use crate::shapes::{circle_n, line_n, rect_n, t, text};
use crate::svg::svg_doc;
use crate::theme::{CARD2, LINE2, LINE3, MUTED, TEAL, TEAL_DEEP, TEAL_SOFT, W};
use serde_json::json;

use crate::cli_rows::{Row, rows, spans};

const SIZE: f64 = 18.0;
const LH: f64 = 28.0;

pub fn cli_svg() -> R<String> {
    let (wx, wy, ww) = (48.0, 44.0, W - 96.0);
    let left = wx + 40.0;
    let bar_h = 52.0;
    let mut y = wy + bar_h + 44.0;
    let placed: Vec<(Row, f64)> = rows()
        .into_iter()
        .map(|r| {
            let at = y;
            y += LH + r.gap;
            (r, at)
        })
        .collect();
    let win_h = y - wy + 8.0;

    let mut p = vec![
        rect_n(
            wx,
            wy,
            ww,
            win_h,
            json!({ "r": 16, "fill": "#0a100e", "stroke": LINE3, "filter": "url(#lift)" }),
        )?,
        rect_n(
            wx + 1.0,
            wy + 1.0,
            ww - 2.0,
            bar_h - 1.0,
            json!({ "r": 15, "fill": CARD2, "stroke": null }),
        )?,
        rect_n(
            wx + 1.0,
            wy + 30.0,
            ww - 2.0,
            bar_h - 30.0,
            json!({ "r": 0, "fill": CARD2, "stroke": null }),
        )?,
        line_n(
            wx + 1.0,
            wy + bar_h + 0.5,
            wx + ww - 1.0,
            wy + bar_h + 0.5,
            LINE2,
        ),
    ];
    for i in 0..3 {
        p.push(circle_n(
            wx + 28.0 + f64::from(i) * 22.0,
            wy + bar_h / 2.0,
            6.5,
            json!({ "fill": LINE3 }),
        ));
    }
    let o = json!({ "size": 14, "mono": true, "fill": MUTED, "anchor": "middle" });
    p.push(t(wx + ww / 2.0, wy + bar_h / 2.0 + 5.0, "~/my-app", o)?);

    for (r, ry) in &placed {
        if r.band {
            let o = json!({ "r": 8, "fill": CARD2, "stroke": null });
            p.push(rect_n(wx + 18.0, ry - 21.0, ww - 36.0, 32.0, o)?);
        }
        let plain: String = r.spans.iter().map(|s| s.0.as_str()).collect();
        fits(&plain, SIZE, ww - 80.0 - 200.0, true)?;
        let o = json!({ "size": SIZE, "mono": true });
        p.push(text(&num(left), &num(*ry), &spans(r), &o)?);
        if r.cursor {
            let o = json!({ "r": 1, "fill": TEAL, "stroke": null, "opacity": 0.85 });
            p.push(rect_n(left + 2.0 * SIZE * 0.56, ry - 16.0, 10.0, 21.0, o)?);
        }
        if let Some(tag) = r.tag {
            let tw = (tag.chars().count() as f64 * 13.0 * 0.56).ceil() + 24.0;
            let tx = wx + ww - 36.0 - tw;
            let o = json!({ "r": 13, "fill": TEAL_DEEP, "stroke": TEAL, "opacity": 0.9 });
            p.push(rect_n(tx, ry - 19.0, tw, 26.0, o)?);
            let o = json!({ "size": 13, "mono": true, "fill": TEAL_SOFT, "anchor": "middle" });
            p.push(t(tx + tw / 2.0, ry - 1.5, tag, o)?);
        }
    }

    let h = wy + win_h + 44.0;
    let desc = [
        "Terminal output, shortened, of gt-mcp docs react useEffect: the Markdown header with its source and topic, ",
        "the start of the useEffect reference, and an Evidence block listing the fetch date, the source URL and topic coverage.",
    ]
    .concat();
    svg_doc(&json!({
        "w": W, "h": h, "id": "cli",
        "title": "gt-mcp docs react useEffect in a terminal",
        "desc": desc,
        "body": p.join("\n"),
    }))
}
