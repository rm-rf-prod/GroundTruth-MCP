//! Request flow, 1280 wide. Row 1 runs left to right out to the sources, row 2 runs back right to left,
//! and the answer returns to the client it came from (architecture.mjs).

use crate::arch_cards::{
    Card, H1, PLAIN, RESOLVE_STEPS, arrow, fetch_card, lines, owned, pan, resolve_card, tool_card,
};
use crate::arch_doc::{defs, desc};
use crate::jsv::num;
use crate::jsv::{R, V, destructure_err, get, iter, nullish, to_s, type_error};
use crate::parts::{footer, header};
use crate::shapes::{rect_n, t};
use crate::svg::svg_doc;
use crate::theme::{BG0, LINE2, LINE3, M, TEAL, TEXT2, W};
use serde_json::json;

const COLS: [f64; 4] = [216.0, 304.0, 224.0, 288.0];
const GAP: f64 = 40.0;
const PAD: f64 = 24.0;

pub fn architecture_svg(stats: &V) -> R<String> {
    if nullish(stats) {
        return Err(destructure_err(stats, "surface", Some("stats")));
    }
    let surface = get(stats, "surface")?;
    let fallbacks = iter(&get(&surface, "fallbacks")?)
        .ok_or_else(|| type_error("surface.fallbacks is not iterable"))?;
    let known = RESOLVE_STEPS.join(" ");
    for label in &fallbacks {
        if !known.contains(&to_s(label)) {
            return Err(format!("resolve step list lacks {}", to_s(label)));
        }
    }
    let intro = json!({
        "eyebrow": "How it works",
        "title": "How a request flows",
        "subtitle": "Every answer is fetched from the official source at request time, then cleaned, ranked and checked.",
    });
    let (mut p, bottom) = header(&intro)?;
    let y1 = bottom + 22.0;
    let mut cx = M;
    let c = COLS.map(|w| {
        let card = Card { x: cx, y: y1, w };
        cx += w + GAP;
        card
    });
    let [client, tools, resolve, fetch] = c;

    p.extend(pan(client, H1, "Client", "01")?);
    let rows = owned(&["Any MCP client", "stdio or HTTP", "gt-mcp CLI"]);
    p.extend(lines(client, &rows, &PLAIN, TEXT2)?);
    p.push(rect_n(
        client.x + PAD,
        y1 + H1 - 62.0,
        client.w - 2.0 * PAD,
        38.0,
        json!({ "r": 9, "fill": BG0, "stroke": LINE2 }),
    )?);
    let prompt = crate::parts::fits("use gt for react", 14.0, client.w - 2.0 * PAD - 28.0, true)?;
    p.push(t(
        client.x + PAD + 14.0,
        y1 + H1 - 38.0,
        prompt,
        json!({ "size": 14, "mono": true, "fill": TEXT2 }),
    )?);
    p.extend(tool_card(stats, tools)?);
    p.extend(resolve_card(stats, resolve)?);
    p.extend(fetch_card(fetch)?);

    let a1 = y1 + 29.0;
    for i in 0..3 {
        p.push(arrow(
            c[i].x + c[i].w + 6.0,
            a1,
            c[i + 1].x - 8.0,
            a1,
            LINE3,
            "ah",
        ));
    }

    let (y2, h2) = (y1 + H1 + 72.0, 172.0);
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
                "in the source text, or",
                "the answer is a miss",
            ],
        ),
    ];
    p.push(arrow(
        fetch.x + fetch.w / 2.0,
        y1 + H1 + 6.0,
        fetch.x + fetch.w / 2.0,
        y2 - 8.0,
        LINE3,
        "ah",
    ));
    for (col, tag, title, rows) in row2 {
        let col = Card { y: y2, ..col };
        p.extend(pan(col, h2, title, tag)?);
        p.extend(lines(col, &owned(&rows), &PLAIN, TEXT2)?);
    }
    let ans = Card { y: y2, ..client };
    p.extend(pan(ans, h2, "Answer", "08")?);
    let ring =
        json!({ "r": 16, "fill": "none", "stroke": TEAL, "sw": 1.5, "filter": "url(#glow)" });
    p.push(rect_n(ans.x, y2, ans.w, h2, ring)?);
    p.extend(lines(
        ans,
        &owned(&["Ranked excerpts", "Sources and date", "Topic coverage"]),
        &PLAIN,
        TEXT2,
    )?);

    let a2 = y2 + 29.0;
    p.push(arrow(
        fetch.x - 6.0,
        a2,
        resolve.x + resolve.w + 8.0,
        a2,
        LINE3,
        "ah",
    ));
    p.push(arrow(
        resolve.x - 6.0,
        a2,
        tools.x + tools.w + 8.0,
        a2,
        LINE3,
        "ah",
    ));
    p.push(arrow(
        tools.x - 6.0,
        a2,
        client.x + client.w + 8.0,
        a2,
        TEAL,
        "aht",
    ));
    let ax = client.x + 44.0;
    p.push(arrow(ax, y2 - 6.0, ax, y1 + H1 + 8.0, TEAL, "aht"));
    let o = json!({ "size": 14, "mono": true, "fill": TEAL });
    p.push(t(
        ax + 16.0,
        (y2 + y1 + H1) / 2.0 + 5.0,
        "returned with sources",
        o,
    )?);

    let note_y = y2 + h2 + 40.0;
    let o = json!({ "size": 16, "fill": TEXT2 });
    p.push(t(M, note_y, "Runs as a native Rust binary. Platforms without a prebuilt binary, or GT_RUNTIME=node, use the Node.js", o.clone())?);
    p.push(t(
        M,
        note_y + 24.0,
        "implementation: same flow, same output.",
        o,
    )?);
    let h = note_y + 24.0 + 84.0;
    p.extend(footer(&num(h))?);
    let (tool_count, libraries) = (
        to_s(&get(stats, "toolCount")?),
        to_s(&get(stats, "libraries")?),
    );
    svg_doc(
        &json!({ "w": W, "h": num(h), "id": "architecture", "title": "GroundTruth request flow", "desc": desc(&tool_count, &libraries), "defs": defs(), "body": p.join("\n") }),
    )
}
