//! The Rust port of scripts/images/: thin wrappers over the gt-images-core logic crate.
//!
//! Each export forwards its JSON-shaped arguments to the logic crate, which owns the drawing
//! code and the JS value semantics. After changing a signature, run rust-anything refresh.

#![forbid(unsafe_code)]

#[cfg(test)]
mod tests;

use gt_images_core::jsv::{num, st};
use gt_images_core::{architecture, cli, coverage, coverage_parts, hero, metrics};
use gt_images_core::{parts, performance, shapes, svg};
use serde_json::{Value, json};

fn list(v: Vec<String>) -> Value {
    Value::Array(v.into_iter().map(Value::String).collect())
}

/// Port of architectureSvg (scripts/images/architecture.mjs:24).
pub fn architecture_svg(stats: Value) -> Result<Value, String> {
    architecture::architecture_svg(&stats).map(st)
}

/// Port of cliSvg (scripts/images/cli.mjs:11).
pub fn cli_svg() -> Result<Value, String> {
    cli::cli_svg().map(st)
}

/// Port of coverageSvg (scripts/images/coverage.mjs:9).
pub fn coverage_svg(stats: Value) -> Result<Value, String> {
    coverage::coverage_svg(&stats).map(st)
}

/// Port of heroSvg (scripts/images/hero.mjs:53).
pub fn hero_svg(stats: Value) -> Result<Value, String> {
    hero::hero_svg(&stats).map(st)
}

/// Port of verdict (scripts/images/performance.mjs:13).
pub fn verdict(m: Value) -> Result<Value, String> {
    performance::verdict_value(&m)
}

/// Port of performanceSvg (scripts/images/performance.mjs:36).
pub fn performance_svg(metrics: Value) -> Result<Value, String> {
    performance::performance_svg(&metrics).map(st)
}

/// Port of esc (scripts/images/svg.mjs:6).
pub fn esc(s: Value) -> Result<Value, String> {
    Ok(st(svg::esc(&s)))
}

/// Port of text (scripts/images/svg.mjs:16).
pub fn text(x: Value, y: Value, content: Value, o: Value) -> Result<Value, String> {
    shapes::text(&x, &y, &content, &o).map(st)
}

/// Port of rect (scripts/images/svg.mjs:30).
pub fn rect(x: Value, y: Value, w: Value, h: Value, o: Value) -> Result<Value, String> {
    shapes::rect(&x, &y, &w, &h, &o).map(st)
}

/// Port of line (scripts/images/svg.mjs:37).
pub fn line(
    x1: Value,
    y1: Value,
    x2: Value,
    y2: Value,
    stroke: Value,
    sw: Value,
    extra: Value,
) -> Result<Value, String> {
    Ok(st(shapes::line(&x1, &y1, &x2, &y2, &stroke, &sw, &extra)))
}

/// Port of circle (scripts/images/svg.mjs:40).
pub fn circle(cx: Value, cy: Value, r: Value, o: Value) -> Result<Value, String> {
    Ok(st(shapes::circle(&cx, &cy, &r, &o)))
}

/// Port of hbar (scripts/images/svg.mjs:43).
pub fn hbar(
    x: Value,
    y: Value,
    w: Value,
    h: Value,
    fill: Value,
    r: Value,
) -> Result<Value, String> {
    Ok(st(svg::hbar(&x, &y, &w, &h, &fill, &r)))
}

/// Port of glowFilter (scripts/images/svg.mjs:50).
pub fn glow_filter(id: Value, blur: Value, opacity: Value) -> Result<Value, String> {
    Ok(st(svg::glow_filter(&id, &blur, &opacity)))
}

/// Port of svgDoc (scripts/images/svg.mjs:60).
pub fn svg_doc(arg0: Value) -> Result<Value, String> {
    svg::svg_doc(&arg0).map(st)
}

/// Port of textWidth (scripts/images/metrics.mjs:37).
pub fn text_width(str: Value, size: Value, arg2: Value) -> Result<Value, String> {
    metrics::text_width(&str, &size, &arg2).map(num)
}

/// Port of mark (scripts/images/parts.mjs:6).
pub fn mark(x: Value, y: Value, s: Value) -> Result<Value, String> {
    parts::mark(&x, &y, &s).map(st)
}

/// Port of panel (scripts/images/parts.mjs:20).
pub fn panel(x: Value, y: Value, w: Value, h: Value, arg4: Value) -> Result<Value, String> {
    parts::panel(&x, &y, &w, &h, &arg4).map(list)
}

/// Port of kpi (scripts/images/parts.mjs:32).
pub fn kpi(
    x: Value,
    y: Value,
    w: Value,
    h: Value,
    value: Value,
    label: Value,
    note: Value,
) -> Result<Value, String> {
    parts::kpi(&x, &y, &w, &h, &value, &label, &note).map(list)
}

/// Port of header (scripts/images/parts.mjs:41).
pub fn header(arg0: Value) -> Result<Value, String> {
    let (p, bottom) = parts::header(&arg0)?;
    Ok(json!({ "parts": list(p), "bottom": num(bottom) }))
}

/// Port of assertFits (scripts/images/parts.mjs:52).
pub fn assert_fits(str: Value, size: Value, max_w: Value, opts: Value) -> Result<Value, String> {
    parts::assert_fits(&str, &size, &max_w, &opts)
}

/// Port of lockup (scripts/images/parts.mjs:59).
pub fn lockup(x: Value, y: Value, anchor: Value) -> Result<Value, String> {
    parts::lockup(&x, &y, &anchor).map(list)
}

/// Port of footer (scripts/images/parts.mjs:68).
pub fn footer(h: Value) -> Result<Value, String> {
    parts::footer(&h).map(list)
}

/// Port of ecosystemPanel (scripts/images/coverage-parts.mjs:10).
pub fn ecosystem_panel(
    x: Value,
    y: Value,
    w: Value,
    h: Value,
    stats: Value,
    pitch: Value,
) -> Result<Value, String> {
    coverage_parts::ecosystem_panel(&x, &y, &w, &h, &stats, &pitch).map(list)
}

/// Port of auditPanel (scripts/images/coverage-parts.mjs:37).
pub fn audit_panel(
    x: Value,
    y: Value,
    w: Value,
    h: Value,
    stats: Value,
    pitch: Value,
) -> Result<Value, String> {
    coverage_parts::audit_panel(&x, &y, &w, &h, &stats, &pitch).map(list)
}

/// Port of chips (scripts/images/coverage-parts.mjs:74).
pub fn chips(
    x: Value,
    y: Value,
    max_w: Value,
    labels: Value,
    arg4: Value,
) -> Result<Value, String> {
    let (out, height) = coverage_parts::chips(&x, &y, &max_w, &labels, &arg4)?;
    Ok(json!({ "out": list(out), "height": num(height) }))
}

/// Port of surfacePanel (scripts/images/coverage-parts.mjs:92).
pub fn surface_panel(x: Value, y: Value, w: Value, rows: Value) -> Result<Value, String> {
    let (p, height) = coverage_parts::surface_panel(&x, &y, &w, &rows)?;
    Ok(json!({ "parts": list(p), "height": num(height) }))
}
