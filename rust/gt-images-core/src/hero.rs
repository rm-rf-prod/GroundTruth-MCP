//! Hero and social preview, 1280x640: wordmark, claim, live stat chips, and a motif of several
//! sources converging onto one point on a measured baseline (hero.mjs).

use crate::jsv::{R, V, get, n, round, to_s};
use crate::shapes::{line_n, rect_n, t};
use crate::theme::{self, CARD, LINE, LINE2, TEAL, TEXT, TEXT2};
use serde_json::json;

pub const W: f64 = 1280.0;
pub const H: f64 = 640.0;

/// Row B sits in the gaps of row A, so every strand runs clear of the other pills.
const SOURCES: [&[&str]; 2] = [
    &["llms.txt", "docs", "GitHub"],
    &["npm", "PyPI", "MDN", "OWASP"],
];
const PILL_W: f64 = 84.0;
const PITCH: f64 = 104.0;

pub fn hero_svg(stats: &V) -> R<String> {
    let (mx, dy) = (88.0, 22.0);
    let top = 76.0 + dy;
    let ground_y = 412.0 + dy;
    let (px, py) = (990.0, ground_y);
    let mut parts: Vec<String> = Vec::new();

    // Measured baseline: the "ground" every answer is checked against.
    parts.push(line_n(mx, ground_y + 0.5, W - mx, ground_y + 0.5, LINE2));
    let (mut x, mut i) = (mx, 0);
    while x <= W - mx {
        let major = i % 5 == 0;
        parts.push(line_n(
            x + 0.5,
            ground_y + 1.0,
            x + 0.5,
            ground_y + if major { 11.0 } else { 5.0 },
            if major { LINE2 } else { LINE },
        ));
        x += 16.0;
        i += 1;
    }

    // Sources fan in from above and meet at P.
    let (mut pills, mut strands) = (Vec::new(), Vec::new());
    for (r, row) in SOURCES.iter().enumerate() {
        let y = top + r as f64 * 58.0;
        for (i, label) in row.iter().enumerate() {
            let cx = px + (i as f64 - (row.len() as f64 - 1.0) / 2.0) * PITCH;
            pills.push(rect_n(
                cx - PILL_W / 2.0,
                y,
                PILL_W,
                32.0,
                json!({ "r": 16, "fill": CARD, "stroke": LINE2 }),
            )?);
            pills.push(t(
                cx,
                y + 21.0,
                *label,
                json!({ "size": 14, "mono": true, "fill": TEXT2, "anchor": "middle" }),
            )?);
            let y0 = y + 32.0;
            strands.push(format!(
                "<path d=\"M{},{} C{},{} {},{} {},{}\" fill=\"none\" stroke=\"url(#strand)\" stroke-width=\"1.25\"/>",
                n(cx), n(y0), n(cx), n(y0 + (py - y0) * 0.55), n(px), n(py - (py - y0) * 0.5), n(px), n(py - 9.0)
            ));
        }
    }
    parts.extend(strands);
    parts.extend(pills);

    // The one glow: the verified answer on the baseline.
    parts.push(format!("<circle cx=\"{}\" cy=\"{}\" r=\"15\" fill=\"none\" stroke=\"{TEAL}\" stroke-opacity=\"0.3\"/>", n(px), n(py)));
    parts.push(format!(
        "<circle cx=\"{}\" cy=\"{}\" r=\"6\" fill=\"{TEAL}\" filter=\"url(#glow)\"/>",
        n(px),
        n(py)
    ));
    parts.push(t(
        px,
        py + 40.0,
        "verified answer",
        json!({ "size": 15, "mono": true, "fill": TEAL, "anchor": "middle" }),
    )?);

    // Copy.
    parts.push(format!(
        "<circle cx=\"{}\" cy=\"{}\" r=\"4\" fill=\"{TEAL}\"/>",
        n(mx + 4.0),
        n(121.0 + dy)
    ));
    parts.push(t(
        mx + 18.0,
        127.0 + dy,
        "MCP server  /  @groundtruth-mcp/gt-mcp",
        json!({ "size": 16, "mono": true, "fill": TEXT2 }),
    )?);
    parts.push(t(
        mx - 5.0,
        236.0 + dy,
        "GroundTruth",
        json!({ "size": 108, "weight": 700, "ls": -3 }),
    )?);
    parts.push(t(
        mx,
        296.0 + dy,
        "Live, official documentation and code audits",
        json!({ "size": 30, "weight": 500, "fill": TEXT }),
    )?);
    parts.push(t(
        mx,
        336.0 + dy,
        "for AI coding agents.",
        json!({ "size": 30, "weight": 500, "fill": TEXT2 }),
    )?);

    // Stat chips, every number read from source.
    let (libraries, tool_count, audit) = (
        to_s(&get(stats, "libraries")?),
        to_s(&get(stats, "toolCount")?),
        to_s(&get(stats, "auditPatterns")?),
    );
    let ecosystems = to_s(&get(&get(stats, "ecosystems")?, "length")?);
    let chips = [
        (libraries.clone(), "libraries"),
        (tool_count.clone(), "MCP tools"),
        (audit.clone(), "audit rules"),
        (ecosystems.clone(), "ecosystems"),
    ];
    let (mut cx, chip_y) = (mx, 468.0 + dy);
    for (num, label) in &chips {
        let cw =
            round(theme::width(num, 21.0, 700.0)? + 8.0 + theme::width(label, 18.0, 400.0)? + 44.0);
        parts.push(rect_n(
            cx,
            chip_y,
            cw,
            52.0,
            json!({ "r": 12, "fill": CARD, "stroke": LINE2 }),
        )?);
        let spans = json!([[num, { "weight": 700, "fill": TEXT, "size": 21 }], [format!("  {label}"), { "fill": TEXT2, "size": 18 }]]);
        parts.push(t(
            cx + cw / 2.0,
            chip_y + 33.0,
            spans,
            json!({ "anchor": "middle" }),
        )?);
        cx += cw + 12.0;
    }

    let defs = format!(
        "{}\n<linearGradient id=\"strand\" gradientUnits=\"userSpaceOnUse\" x1=\"0\" y1=\"{}\" x2=\"0\" y2=\"{}\">\n<stop offset=\"0\" stop-color=\"{LINE2}\"/><stop offset=\"0.6\" stop-color=\"{TEAL}\" stop-opacity=\"0.28\"/><stop offset=\"1\" stop-color=\"{TEAL}\" stop-opacity=\"0.85\"/>\n</linearGradient>\n<radialGradient id=\"halo\" cx=\"{}\" cy=\"{}\" r=\"320\" gradientUnits=\"userSpaceOnUse\">\n<stop offset=\"0\" stop-color=\"{TEAL}\" stop-opacity=\"0.07\"/><stop offset=\"1\" stop-color=\"{TEAL}\" stop-opacity=\"0\"/>\n</radialGradient>",
        theme::glow("glow", 7.0, 0.9),
        n(top + 30.0),
        n(py),
        n(px),
        n(py)
    );
    let desc = format!(
        "GroundTruth MCP server (@groundtruth-mcp/gt-mcp). {libraries} libraries, {tool_count} MCP tools, {audit} audit rules, {ecosystems} ecosystems. Sources such as llms.txt, official docs, GitHub, npm, PyPI and OWASP converge on one verified answer."
    );
    theme::svg_doc(&json!({
        "w": W, "h": H, "id": "hero",
        "title": "GroundTruth: live, official documentation and code audits for AI coding agents",
        "desc": desc, "defs": defs,
        "body": format!("<rect width=\"{}\" height=\"{}\" fill=\"url(#halo)\"/>\n{}", n(W), n(H), parts.join("\n")),
    }))
}
