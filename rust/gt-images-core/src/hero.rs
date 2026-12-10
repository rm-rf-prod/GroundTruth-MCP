//! Hero / social preview, 1280x640: wordmark, claim, install command, live counts, and sources
//! converging on one verified answer that rests on a measured baseline (hero.mjs).

use crate::jsv::{R, V, get, num, round, to_s};
use crate::metrics::{mono_width, width};
use crate::parts::mark;
use crate::shapes::{line_n, rect_n, t};
use crate::svg::{glow, svg_doc};
use crate::theme::{CARD2, LINE2, LINE3, MUTED, TEAL, TEXT2, W};
use serde_json::json;

use crate::hero_sources::sources_panel;

const H: f64 = 640.0;
const LEFT: f64 = 80.0;

pub fn hero_svg(stats: &V) -> R<String> {
    let mut p = vec![mark(&num(LEFT), &num(62.0), &num(40.0))?];
    let o = json!({ "size": 14, "weight": 600, "mono": true, "fill": TEAL, "ls": 1.6 });
    p.push(t(
        LEFT + 56.0,
        88.0,
        "MCP SERVER  /  LIVE DOCUMENTATION  /  CODE AUDITS",
        o,
    )?);
    p.push(t(
        LEFT - 4.0,
        206.0,
        "GroundTruth",
        json!({ "size": 96, "weight": 700, "ls": -3 }),
    )?);
    p.push(t(
        LEFT,
        262.0,
        "Live library documentation, best practices",
        json!({ "size": 28, "weight": 500 }),
    )?);
    p.push(t(
        LEFT,
        300.0,
        "and code audits for every MCP client.",
        json!({ "size": 28, "weight": 500, "fill": TEXT2 }),
    )?);

    let cmd = "npx -y @groundtruth-mcp/gt-mcp@latest";
    let cw = round(mono_width(cmd, 18.0)) + 68.0;
    p.push(rect_n(
        LEFT,
        340.0,
        cw,
        52.0,
        json!({ "r": 12, "fill": CARD2, "stroke": LINE3 }),
    )?);
    p.push(t(
        LEFT + 22.0,
        373.0,
        "$",
        json!({ "size": 18, "mono": true, "fill": TEAL, "weight": 700 }),
    )?);
    p.push(t(
        LEFT + 46.0,
        373.0,
        cmd,
        json!({ "size": 18, "mono": true }),
    )?);

    let stats4 = [
        (get(stats, "libraries")?, "libraries"),
        (get(stats, "toolCount")?, "tools"),
        (get(stats, "auditPatterns")?, "audit rules"),
        (get(&get(stats, "ecosystems")?, "length")?, "ecosystems"),
    ];
    let mut sx = LEFT;
    for (i, (v, label)) in stats4.iter().enumerate() {
        let count = to_s(v);
        let col_w = crate::jsv::max(width(&count, 40.0, 700.0), width(label, 16.0, 400.0)) + 32.0;
        if i > 0 {
            p.push(line_n(sx - 16.5, 440.0, sx - 16.5, 506.0, LINE2));
        }
        p.push(t(
            sx,
            480.0,
            count,
            json!({ "size": 40, "weight": 700, "cls": "t" }),
        )?);
        p.push(t(sx, 506.0, *label, json!({ "size": 16, "fill": TEXT2 }))?);
        sx += col_w;
    }
    let o = json!({ "size": 15, "mono": true, "fill": MUTED });
    p.push(t(
        LEFT,
        572.0,
        "Native Rust binary  /  Node.js fallback  /  Linux, macOS, Windows",
        o,
    )?);
    p.extend(sources_panel(712.0, 48.0, W - 712.0 - 48.0, H - 96.0)?);

    let defs = format!(
        "{}\n<linearGradient id=\"strand\" gradientUnits=\"userSpaceOnUse\" x1=\"0\" y1=\"140\" x2=\"0\" y2=\"378\"><stop offset=\"0\" stop-color=\"{LINE3}\"/><stop offset=\"0.6\" stop-color=\"{TEAL}\" stop-opacity=\"0.35\"/><stop offset=\"1\" stop-color=\"{TEAL}\" stop-opacity=\"0.9\"/></linearGradient>",
        glow("glow", 7.0, 0.9)
    );
    let (libs, tools, rules) = (to_s(&stats4[0].0), to_s(&stats4[1].0), to_s(&stats4[2].0));
    let desc = format!(
        "GroundTruth MCP server (@groundtruth-mcp/gt-mcp), installed with npx. {libs} libraries, {tools} MCP tools, {rules} audit rules, {} ecosystems. Sources such as llms.txt, official docs, GitHub, npm, PyPI, MDN and OWASP converge on one verified answer with an evidence footer.",
        to_s(&stats4[3].0)
    );
    svg_doc(&json!({
        "w": W, "h": H, "id": "hero",
        "title": "GroundTruth: MCP server for live library documentation, best practices and code audits",
        "desc": desc, "defs": defs, "body": p.join("\n"),
    }))
}
