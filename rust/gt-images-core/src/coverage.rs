//! Coverage, 1280 wide: everything the server covers, counted from src/ at render time (coverage.mjs).

use crate::coverage_parts::{audit_panel, ecosystem_panel, surface_panel};
use crate::coverage_text::describe;
use crate::jsv::{
    R, V, destructure_err, get, iter, nullish, num, round, st, to_n, to_s, type_error,
};
use crate::parts::{footer, header, kpi};
use crate::svg::svg_doc;
use crate::theme::{M, W};
use serde_json::{Value, json};

const GAP: f64 = 16.0;

/// v.key.length
pub(crate) fn length(v: &V, key: &str) -> R<V> {
    get(&get(v, key)?, "length")
}

/// [...list, ...extra]
fn spread(list: &V, path: &str, extra: &[&str]) -> R<V> {
    let mut items = iter(list).ok_or_else(|| type_error(&format!("{path} is not iterable")))?;
    items.extend(extra.iter().map(|s| st(*s)));
    Ok(Value::Array(items))
}

pub fn coverage_svg(stats: &V) -> R<String> {
    if nullish(stats) {
        return Err(destructure_err(stats, "audit", Some("stats")));
    }
    let (audit, surface) = (get(stats, "audit")?, get(stats, "surface")?);
    let intro = json!({
        "eyebrow": "Coverage",
        "title": "What GroundTruth covers",
        "subtitle": "Libraries, audit rules, search topics and the MCP surface, as counted in the repository.",
    });
    let (mut p, bottom) = header(&intro)?;

    let tiles = [
        (get(stats, "libraries")?, "Libraries", "registry".to_owned()),
        (
            length(stats, "ecosystems")?,
            "Ecosystems",
            "by language".to_owned(),
        ),
        (
            get(&audit, "total")?,
            "Audit rules",
            format!("{} categories", to_s(&length(&audit, "categories")?)),
        ),
        (
            get(&surface, "topics")?,
            "Search topics",
            format!("{} hosts", to_s(&get(&surface, "topicHosts")?)),
        ),
        (get(stats, "toolCount")?, "Tools", "MCP and CLI".to_owned()),
        (
            length(&surface, "prompts")?,
            "Prompts",
            "templates".to_owned(),
        ),
        (
            length(&surface, "resources")?,
            "Resources",
            "gt:// URIs".to_owned(),
        ),
    ];
    let count = tiles.len() as f64;
    let tw = (W - 2.0 * M - GAP * (count - 1.0)) / count;
    let mut y = bottom + 14.0;
    for (i, (v, label, note)) in tiles.iter().enumerate() {
        let x = round(M + i as f64 * (tw + GAP));
        p.extend(kpi(
            &num(x),
            &num(y),
            &num(round(tw)),
            &num(108.0),
            v,
            &st(*label),
            &st(note.as_str()),
        )?);
    }
    y += 108.0 + 20.0;

    let pw = (W - 2.0 * M - GAP) / 2.0;
    let eco_pitch = 22.0;
    let eco_len = to_n(&length(stats, "ecosystems")?);
    let audit_pitch = round((eco_pitch * eco_len) / to_n(&length(&audit, "categories")?));
    let ph = 74.0 + eco_pitch * eco_len + 62.0;
    p.extend(ecosystem_panel(
        &num(M),
        &num(y),
        &num(pw),
        &num(ph),
        stats,
        &num(eco_pitch),
    )?);
    p.extend(audit_panel(
        &num(M + pw + GAP),
        &num(y),
        &num(pw),
        &num(ph),
        stats,
        &num(audit_pitch),
    )?);
    y += ph + GAP;

    let manifests = spread(
        &get(&surface, "manifests")?,
        "surface.manifests",
        &["*.ipynb"],
    )?;
    let row =
        |label: &str, note: &str, items: V| json!({ "label": label, "note": note, "items": items });
    let rows = json!([
        row("Dependency manifests", "read by gt_auto_scan", manifests),
        row(
            "Audited file types",
            "scanned by gt_audit",
            get(&audit, "extensions")?
        ),
        row(
            "Prompts",
            "MCP workflow templates",
            get(&surface, "prompts")?
        ),
        row(
            "Resources",
            "browsable over MCP",
            get(&surface, "resources")?
        ),
        row(
            "Name resolution",
            "when the registry has no match",
            get(&surface, "fallbacks")?
        ),
    ]);
    let (parts, height) = surface_panel(&num(M), &num(y), &num(W - 2.0 * M), &rows)?;
    p.extend(parts);
    y += height + 24.0;

    let h = y + 56.0;
    p.extend(footer(&num(h))?);
    let (title, desc) = describe(stats, &audit, &surface)?;
    svg_doc(
        &json!({ "w": W, "h": num(h), "id": "coverage", "title": title, "desc": desc, "body": p.join("\n") }),
    )
}
