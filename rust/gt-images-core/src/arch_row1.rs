//! The first row of the request-flow image: client, tools, resolve and cache-and-fetch cards (architecture.mjs).

use crate::arch_cards::{
    BODY, Card, FETCH_STEPS, H1, Lines, PAD, PLAIN, RESOLVE_STEPS, lines, owned, pan,
};
use crate::jsv::{R, V, get, iter, len16, method, to_s};
use crate::parts::fits;
use crate::shapes::{circle_n, line_n, t};
use crate::theme::{LINE2, LINE3, MUTED, TEAL, TEXT2};
use serde_json::json;

/// The tool names without their gt_ prefix, in two columns.
pub fn tool_card(stats: &V, tools: Card) -> R<Vec<String>> {
    let title = format!("{} tools", to_s(&get(stats, "toolCount")?));
    let mut p = pan(tools, H1, &title, "02")?;
    let list = get(stats, "toolNames")?;
    method(&list, "stats.toolNames", "map")?;
    let mut names = Vec::new();
    for n in iter(&list).unwrap_or_default() {
        method(&n, "n", "replace")?;
        let s = to_s(&n);
        names.push(s.strip_prefix("gt_").unwrap_or(&s).to_owned());
    }
    let half = (names.len() as f64 / 2.0).ceil() as usize;
    let longest = names
        .iter()
        .map(|n| len16(n) as f64)
        .fold(f64::NEG_INFINITY, f64::max);
    let col_w = (longest * 14.0 * 0.56).ceil() + 18.0;
    let o = Lines {
        size: 14.0,
        pitch: 28.0,
        mono: true,
        start: BODY,
    };
    for (i, col) in [&names[..half], &names[half..]].into_iter().enumerate() {
        let shift = i as f64 * col_w;
        p.extend(lines(
            Card {
                x: tools.x + shift,
                y: tools.y,
                w: tools.w - shift,
            },
            col,
            &o,
            TEXT2,
        )?);
    }
    Ok(p)
}

pub fn resolve_card(stats: &V, c: Card) -> R<Vec<String>> {
    let mut p = pan(c, H1, "Resolve", "03")?;
    p.push(t(
        c.x + PAD,
        c.y + BODY,
        "Registry",
        json!({ "size": 17, "weight": 600 }),
    )?);
    let count = to_s(&get(stats, "libraries")?);
    p.push(t(
        c.x + c.w - PAD,
        c.y + BODY,
        count,
        json!({ "size": 16, "mono": true, "fill": TEAL, "anchor": "end" }),
    )?);
    let mut rows = vec!["no match, tries in turn"];
    rows.extend(RESOLVE_STEPS);
    let o = Lines {
        start: BODY + 32.0,
        ..PLAIN
    };
    for (i, row) in lines(c, &owned(&rows), &o, TEXT2)?.into_iter().enumerate() {
        let quiet =
            row.replacen(TEXT2, MUTED, 1)
                .replacen("font-size=\"17\"", "font-size=\"15\"", 1);
        p.push(if i == 0 { quiet } else { row });
    }
    Ok(p)
}

pub fn fetch_card(c: Card) -> R<Vec<String>> {
    let mut p = pan(c, H1, "Cache and fetch", "04")?;
    p.push(t(
        c.x + PAD,
        c.y + BODY,
        "Cache",
        json!({ "size": 17, "weight": 600 }),
    )?);
    let o = json!({ "size": 15, "mono": true, "fill": MUTED, "anchor": "end" });
    p.push(t(c.x + c.w - PAD, c.y + BODY, "memory LRU, disk", o)?);
    p.push(line_n(
        c.x + PAD,
        c.y + BODY + 16.5,
        c.x + c.w - PAD,
        c.y + BODY + 16.5,
        LINE2,
    ));
    let sy = c.y + BODY + 54.0;
    let rail = c.x + PAD + 11.0;
    p.push(line_n(
        rail + 0.5,
        sy - 6.0,
        rail + 0.5,
        sy - 6.0 + (FETCH_STEPS.len() as f64 - 1.0) * 31.0,
        LINE3,
    ));
    for (i, s) in FETCH_STEPS.iter().enumerate() {
        let ty = sy + i as f64 * 31.0;
        p.push(circle_n(
            rail,
            ty - 6.0,
            11.0,
            json!({ "fill": crate::theme::CARD2, "stroke": LINE3 }),
        ));
        let o = json!({ "size": 12, "mono": true, "fill": TEXT2, "anchor": "middle" });
        p.push(t(rail, ty - 1.5, (i + 1).to_string(), o)?);
        let shown = fits(s, 17.0, c.w - 2.0 * PAD - 26.0, false)?;
        p.push(t(
            rail + 26.0,
            ty,
            shown,
            json!({ "size": 17, "fill": TEXT2 }),
        )?);
    }
    p.push(t(
        c.x + PAD,
        c.y + H1 - 20.0,
        "first good hit wins",
        json!({ "size": 14, "mono": true, "fill": MUTED }),
    )?);
    Ok(p)
}
