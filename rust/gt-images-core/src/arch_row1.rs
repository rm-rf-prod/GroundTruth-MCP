//! Row 1 of the request flow: the client, the tools, resolve, the fetch chain and the cache.

use crate::arch_parts::{Geo, STEPS, at, tool_columns};
use crate::archcard::{HEAD, LH, ROW1, arrow_gray, body, card, lines};
use crate::jsv::{R, V, get, n, round, to_n, to_s};
use crate::shapes::t;
use crate::theme::{CARD2, GRAY, LINE2, MUTED, TEAL, TEXT2};
use serde_json::json;

pub fn client_and_tools(stats: &V, g: &Geo, p: &mut Vec<String>) -> R<()> {
    let Geo {
        client,
        tools,
        client_h,
        ..
    } = *g;
    // Row 1: out to the sources.
    p.extend(card(&at(client, ROW1, client_h, "01", "Client", false))?);
    p.extend(body(
        client.0 + 24.0,
        ROW1 + 104.0,
        &lines(&["Any MCP agent", "stdio or HTTP", "gt-mcp CLI"]),
        21.0,
        false,
    )?);

    let tool_len = to_n(&get(&get(stats, "toolNames")?, "length")?);
    let half = (tool_len / 2.0).ceil();
    let tools_h = 104.0 + (half - 1.0) * LH + 30.0;
    let tool_count = to_s(&get(stats, "toolCount")?);
    p.extend(card(&at(
        tools,
        ROW1,
        tools_h,
        "02",
        &format!("{tool_count} tools"),
        false,
    ))?);
    p.push(t(
        tools.0 + tools.1 - 24.0,
        ROW1 + 30.0,
        "gt_*",
        json!({ "size": 16, "mono": true, "fill": MUTED, "anchor": "end" }),
    )?);
    let (first, second) = tool_columns(stats, half as usize)?;
    p.extend(body(tools.0 + 24.0, ROW1 + 104.0, &first, 17.0, true)?);
    p.extend(body(
        tools.0 + 24.0 + 166.0,
        ROW1 + 104.0,
        &second,
        17.0,
        true,
    )?);

    Ok(())
}

pub fn resolve_and_fetch(stats: &V, g: &Geo, p: &mut Vec<String>) -> R<f64> {
    let Geo { resolve, fetch, .. } = *g;
    let libraries = to_s(&get(stats, "libraries")?);
    let resolve_rows = [
        ("Registry", libraries.as_str()),
        ("npm", ""),
        ("PyPI", ""),
        ("crates.io", ""),
        ("Go modules", ""),
    ];
    let resolve_h = 104.0 + (resolve_rows.len() as f64 - 1.0) * 35.0 + 30.0;
    p.extend(card(&at(resolve, ROW1, resolve_h, "03", "Resolve", false))?);
    for (i, (label, value)) in resolve_rows.iter().enumerate() {
        let y = ROW1 + 104.0 + i as f64 * 35.0;
        p.push(t(
            resolve.0 + 24.0,
            y,
            *label,
            json!({ "size": 21, "fill": if i == 0 { crate::theme::TEXT } else { TEXT2 } }),
        )?);
        if !value.is_empty() {
            p.push(t(
                resolve.0 + resolve.1 - 24.0,
                y,
                *value,
                json!({ "size": 18, "mono": true, "fill": TEAL, "anchor": "end" }),
            )?);
        }
    }

    let fetch_h = 104.0 + (STEPS.len() as f64 - 1.0) * 42.0 + 30.0;
    p.extend(card(&at(fetch, ROW1, fetch_h, "04", "Fetch chain", false))?);
    p.push(t(
        fetch.0 + fetch.1 - 24.0,
        ROW1 + 30.0,
        "first good hit wins",
        json!({ "size": 16, "mono": true, "fill": MUTED, "anchor": "end" }),
    )?);
    let rail_x = fetch.0 + 36.0;
    p.push(format!(
        "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"{LINE2}\"/>",
        n(rail_x),
        n(ROW1 + 98.0),
        n(rail_x),
        n(ROW1 + 98.0 + (STEPS.len() as f64 - 1.0) * 42.0)
    ));
    for (i, s) in STEPS.iter().enumerate() {
        let y = ROW1 + 104.0 + i as f64 * 42.0;
        p.push(format!(
            "<circle cx=\"{}\" cy=\"{}\" r=\"11\" fill=\"{CARD2}\" stroke=\"{LINE2}\"/>",
            n(rail_x),
            n(y - 6.0)
        ));
        p.push(t(
            rail_x,
            y - 1.0,
            (i + 1).to_string(),
            json!({ "size": 13, "mono": true, "fill": TEXT2, "anchor": "middle" }),
        )?);
        p.push(t(
            rail_x + 26.0,
            y,
            *s,
            json!({ "size": 21, "fill": TEXT2 }),
        )?);
    }

    Ok(fetch_h)
}

pub fn cache_beside_fetch(g: &Geo, p: &mut Vec<String>, fetch_h: f64) -> R<()> {
    let Geo { fetch, cache, .. } = *g;
    // Cache sits beside the fetch chain: read before, written after.
    let cache_h = 104.0 + LH + 62.0;
    let cache_y = ROW1 + round((fetch_h - cache_h) / 2.0);
    p.extend(card(&at(cache, cache_y, cache_h, "", "Cache", false))?);
    p.push(t(
        cache.0 + 24.0,
        cache_y + 30.0,
        "checked first",
        json!({ "size": 16, "mono": true, "fill": MUTED }),
    )?);
    p.extend(body(
        cache.0 + 24.0,
        cache_y + 104.0,
        &lines(&["Memory LRU", "Disk"]),
        21.0,
        false,
    )?);
    p.push(t(
        cache.0 + 24.0,
        cache_y + 104.0 + LH + 30.0,
        "~/.gt-mcp-cache",
        json!({ "size": 15, "mono": true, "fill": MUTED }),
    )?);
    let cm_y = cache_y + cache_h / 2.0;
    p.push(format!(
        "<path d=\"M{},{} H{}\" stroke=\"{GRAY}\" stroke-width=\"1.5\" marker-start=\"url(#ahs)\" marker-end=\"url(#ah)\"/>",
        n(fetch.0 + fetch.1 + 4.0), n(cm_y), n(cache.0 - 4.0)
    ));

    Ok(())
}

pub fn row_one_arrows(g: &Geo, p: &mut Vec<String>) -> R<()> {
    let Geo {
        client,
        tools,
        resolve,
        fetch,
        ..
    } = *g;
    let a1 = ROW1 + HEAD;
    p.push(arrow_gray(client.0 + client.1 + 4.0, a1, tools.0 - 6.0, a1));
    p.push(arrow_gray(tools.0 + tools.1 + 4.0, a1, resolve.0 - 6.0, a1));
    p.push(arrow_gray(
        resolve.0 + resolve.1 + 4.0,
        a1,
        fetch.0 - 6.0,
        a1,
    ));

    Ok(())
}
