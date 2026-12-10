//! Request flow, 1600x900. Row 1 runs left to right out to the sources, row 2 runs back right to
//! left, and the answer returns to the client it came from (architecture.mjs).

use crate::arch_parts::{Geo, STEPS, at, marker};
use crate::arch_row1::{cache_beside_fetch, client_and_tools, resolve_and_fetch, row_one_arrows};
use crate::archcard::{HEAD, ROW1, ROW2, arrow, arrow_gray, body, card, lines};
use crate::jsv::{R, V, get, to_s};
use crate::shapes::{rect_n, t};
use crate::theme::{self, GRAY, TEAL, TEXT2};
use serde_json::json;

pub const W: f64 = 1600.0;
pub const H: f64 = 900.0;

fn heading(p: &mut Vec<String>) -> R<()> {
    p.push(t(
        72.0,
        104.0,
        "How a request flows",
        json!({ "size": 36, "weight": 600 }),
    )?);
    p.push(t(72.0, 144.0, "Every answer is fetched from the official source at request time, then cleaned, ranked and checked.", json!({ "size": 21, "fill": TEXT2 }))?);

    Ok(())
}

fn row_two(g: &Geo, p: &mut Vec<String>, fetch_h: f64) -> R<()> {
    let Geo {
        client,
        tools,
        resolve,
        fetch,
        client_h,
        ..
    } = *g;
    // Row 2: back toward the client.
    let fx = fetch.0 + fetch.1 / 2.0;
    p.push(arrow_gray(fx, ROW1 + fetch_h + 4.0, fx, ROW2 - 6.0));
    let row2 = [
        (
            fetch,
            "05",
            "Sanitize",
            [
                "Prompt-injection filter",
                "SSRF guard",
                "Boilerplate stripped",
            ],
        ),
        (
            resolve,
            "06",
            "BM25 ranking",
            ["Scores sections", "for the topic", "Fits a token budget"],
        ),
        (
            tools,
            "07",
            "Evidence gate",
            [
                "Topic terms must appear",
                "in the source text,",
                "or it reports a miss",
            ],
        ),
    ];
    for (col, num, title, text_lines) in row2 {
        p.extend(card(&at(col, ROW2, client_h, num, title, false))?);
        p.extend(body(
            col.0 + 24.0,
            ROW2 + 104.0,
            &lines(&text_lines),
            21.0,
            false,
        )?);
    }
    let glow_rect = rect_n(
        client.0,
        ROW2,
        client.1,
        client_h,
        json!({ "r": 14, "fill": "none", "stroke": TEAL, "opacity": 0.6 }),
    )?;
    p.push(glow_rect.replacen("/>", " filter=\"url(#glow)\"/>", 1));
    p.extend(card(&at(client, ROW2, client_h, "08", "Answer", true))?);
    p.extend(body(
        client.0 + 24.0,
        ROW2 + 104.0,
        &lines(&["Ranked excerpts", "Sources + date", "Topic coverage"]),
        21.0,
        false,
    )?);

    let a2 = ROW2 + HEAD;
    p.push(arrow_gray(
        fetch.0 - 4.0,
        a2,
        resolve.0 + resolve.1 + 6.0,
        a2,
    ));
    p.push(arrow_gray(resolve.0 - 4.0, a2, tools.0 + tools.1 + 6.0, a2));
    p.push(arrow(
        tools.0 - 4.0,
        a2,
        client.0 + client.1 + 6.0,
        a2,
        TEAL,
        "aht",
    ));

    Ok(())
}

fn answer_path(g: &Geo, p: &mut Vec<String>) -> R<()> {
    let Geo {
        client, client_h, ..
    } = *g;
    // The verified answer goes back to the client: the one accent path and the one glow.
    let ax = client.0 + 40.0;
    p.push(arrow(
        ax,
        ROW2 - 6.0,
        ax,
        ROW1 + client_h + 8.0,
        TEAL,
        "aht",
    ));
    let mid_y = (ROW2 + ROW1 + client_h) / 2.0;
    p.push(t(
        ax + 18.0,
        mid_y - 4.0,
        "returned",
        json!({ "size": 17, "mono": true, "fill": TEAL }),
    )?);
    p.push(t(
        ax + 18.0,
        mid_y + 20.0,
        "with sources",
        json!({ "size": 17, "mono": true, "fill": TEAL }),
    )?);

    Ok(())
}

pub fn architecture_svg(stats: &V) -> R<String> {
    let (g, mut p) = (Geo::default(), Vec::new());
    heading(&mut p)?;
    client_and_tools(stats, &g, &mut p)?;
    let fetch_h = resolve_and_fetch(stats, &g, &mut p)?;
    cache_beside_fetch(&g, &mut p, fetch_h)?;
    row_one_arrows(&g, &mut p)?;
    row_two(&g, &mut p, fetch_h)?;
    answer_path(&g, &mut p)?;
    let defs = [
        marker("ah", GRAY, false),
        marker("ahs", GRAY, true),
        marker("aht", TEAL, false),
        theme::glow("glow", 6.0, 0.9),
    ]
    .join("\n");
    let tool_count = to_s(&get(stats, "toolCount")?);
    let libraries = to_s(&get(stats, "libraries")?);
    let desc = format!(
        "01 Client (any MCP agent over stdio or HTTP, or the gt-mcp CLI) calls one of {tool_count} tools. 03 Resolve maps the name through the registry of {libraries} libraries, npm, PyPI, crates.io or Go modules. 04 Fetch chain tries {}; the first good hit wins, with a memory LRU and disk cache beside it. 05 Sanitize filters prompt injection, blocks SSRF and strips boilerplate. 06 BM25 ranks sections against the topic within a token budget. 07 Evidence gate requires the topic terms in the source text or reports an honest miss. 08 The answer returns to the client with ranked excerpts, sources, fetch date and topic coverage.",
        STEPS.join(", ")
    );
    theme::svg_doc(
        &json!({ "w": W, "h": H, "id": "architecture", "title": "GroundTruth request flow", "desc": desc, "defs": defs, "body": p.join("\n") }),
    )
}
