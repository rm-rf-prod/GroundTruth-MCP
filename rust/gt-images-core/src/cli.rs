//! CLI, 1600x700: a terminal window showing one docs lookup end to end (cli.mjs).
//! Columns are placed by x, not by padding spaces, so they align in any monospace font.

use crate::jsv::{R, V, get, n, to_s};
use crate::shapes::{rect_n, t};
use crate::theme::{self, CARD2, LINE, LINE2, MUTED, TEAL, TEXT, TEXT2};
use serde_json::{Value, json};

pub use crate::isodate::iso_date;

pub const W: f64 = 1600.0;
pub const H: f64 = 700.0;

const SIZE: f64 = 22.0;
const LH: f64 = 33.0;

pub fn cli_svg(stats: &V, date: &str) -> R<String> {
    let win = (72.0, 36.0, W - 144.0, H - 72.0);
    let left = win.0 + 40.0;
    let mut p: Vec<String> = Vec::new();

    p.push(rect_n(
        win.0,
        win.1,
        win.2,
        win.3,
        json!({ "r": 14, "fill": "#0d1210", "stroke": LINE2 }),
    )?);
    p.push(format!(
        "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"{LINE}\"/>",
        n(win.0 + 1.0),
        n(win.1 + 48.5),
        n(win.0 + win.2 - 1.0),
        n(win.1 + 48.5)
    ));
    for i in 0..3 {
        p.push(format!(
            "<circle cx=\"{}\" cy=\"{}\" r=\"6\" fill=\"{LINE2}\"/>",
            n(win.0 + 26.0 + f64::from(i) * 22.0),
            n(win.1 + 24.0)
        ));
    }
    p.push(t(
        win.0 + win.2 / 2.0,
        win.1 + 30.0,
        "~/my-app",
        json!({ "size": 15, "mono": true, "fill": MUTED, "anchor": "middle" }),
    )?);

    let mut y = win.1 + 48.0 + 46.0;
    // One mono text at column x; extra keys override the defaults, as the spread does.
    let put = |p: &mut Vec<String>, y: f64, x: f64, s: &str, extra: Value| -> R<()> {
        let mut o = json!({ "size": SIZE, "mono": true, "fill": TEXT2 });
        if let (Some(base), Value::Object(more)) = (o.as_object_mut(), extra) {
            base.extend(more);
        }
        p.push(t(left + x, y, s, o)?);
        Ok(())
    };

    put(&mut p, y, 0.0, "$", json!({ "fill": TEAL }))?;
    put(
        &mut p,
        y,
        28.0,
        "gt-mcp docs react useEffect",
        json!({ "fill": TEXT }),
    )?;
    y += LH + 10.0;

    let libraries = to_s(&get(stats, "libraries")?);
    let steps = [
        (
            "resolve",
            "facebook/react",
            format!("registry of {libraries}"),
            "2 ms",
            TEXT2,
        ),
        (
            "fetch",
            "react.dev/llms.txt",
            "llms-txt".to_owned(),
            "412 ms",
            TEXT2,
        ),
        (
            "rank",
            "6 of 48 sections",
            "bm25".to_owned(),
            "2,140 tokens",
            TEXT2,
        ),
        (
            "gate",
            "topic \"useEffect\"",
            "evidence".to_owned(),
            "pass",
            TEAL,
        ),
    ];
    for (verb, subject, kind, value, value_fill) in &steps {
        put(&mut p, y, 28.0, verb, json!({ "fill": MUTED }))?;
        put(&mut p, y, 180.0, subject, json!({ "fill": TEXT2 }))?;
        put(&mut p, y, 580.0, kind, json!({ "fill": MUTED }))?;
        put(
            &mut p,
            y,
            1000.0,
            value,
            json!({ "fill": value_fill, "anchor": "end" }),
        )?;
        y += LH;
    }
    y += LH + 2.0;

    put(&mut p, y, 0.0, "##", json!({ "fill": MUTED }))?;
    put(
        &mut p,
        y,
        40.0,
        "useEffect",
        json!({ "fill": TEXT, "weight": 700 }),
    )?;
    y += LH;
    put(
        &mut p,
        y,
        0.0,
        "useEffect is a React Hook that lets you synchronize a component with an external system.",
        json!({}),
    )?;
    y += LH + 8.0;
    p.push(rect_n(
        left - 14.0,
        y - 27.0,
        560.0,
        42.0,
        json!({ "r": 8, "fill": CARD2, "stroke": null }),
    )?);
    let sig =
        json!([["useEffect", { "fill": TEXT }], ["(setup, dependencies?)", { "fill": TEXT2 }]]);
    p.push(t(
        left + 4.0,
        y,
        sig,
        json!({ "size": SIZE, "mono": true, "fill": TEXT2 }),
    )?);
    y += LH + 12.0;

    put(&mut p, y, 0.0, "##", json!({ "fill": MUTED }))?;
    put(
        &mut p,
        y,
        40.0,
        "Evidence",
        json!({ "fill": TEXT, "weight": 700 }),
    )?;
    y += LH;
    let evidence = [
        format!(
            "- Fetched live {date} from official sources \u{2014} not from model training data"
        ),
        "- Source: https://react.dev/reference/react/useEffect (llms-txt)".to_owned(),
        "- Topic coverage: 1/1 terms, 23 occurrences, present in headings + code blocks".to_owned(),
    ];
    for l in &evidence {
        put(&mut p, y, 0.0, l, json!({}))?;
        y += LH;
    }
    y += LH + 4.0;
    put(&mut p, y, 0.0, "$", json!({ "fill": TEAL }))?;
    p.push(format!(
        "<rect x=\"{}\" y=\"{}\" width=\"13\" height=\"26\" fill=\"{TEAL}\" opacity=\"0.85\"/>",
        n(left + 28.0),
        n(y - 20.0)
    ));

    theme::svg_doc(&json!({
        "w": W, "h": H, "id": "cli",
        "title": "gt-mcp docs react useEffect in a terminal",
        "desc": format!("Terminal output of gt-mcp docs react useEffect: resolves facebook/react in the registry of {libraries} libraries, fetches react.dev/llms.txt, ranks 6 of 48 sections with BM25, passes the evidence gate, prints the useEffect reference, and ends with an Evidence block listing the fetch date, the source URL and topic coverage."),
        "body": p.join("\n"),
    }))
}
