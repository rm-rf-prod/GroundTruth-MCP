//! The Rust port of scripts/images/: thin wrappers over the gt-images logic crate.
//!
//! Each export forwards its JSON-shaped arguments to the logic crate, which owns the drawing
//! code and the JS value semantics. After changing a signature, run rust-anything refresh.

#![forbid(unsafe_code)]

mod pinned;

#[cfg(test)]
mod tests;

use gt_images_core::jsv::{num, st};
use gt_images_core::{architecture, cli, coverage, ecos, hero, performance, shapes, theme};

/// Port of esc (scripts/images/theme.mjs:26).
pub fn esc(s: serde_json::Value) -> Result<serde_json::Value, String> {
    Ok(st(theme::esc(&s)))
}

/// Port of text (scripts/images/theme.mjs:36).
pub fn text(
    x: serde_json::Value,
    y: serde_json::Value,
    content: serde_json::Value,
    o: serde_json::Value,
) -> Result<serde_json::Value, String> {
    shapes::text(&x, &y, &content, &o).map(st)
}

/// Port of rect (scripts/images/theme.mjs:48).
pub fn rect(
    x: serde_json::Value,
    y: serde_json::Value,
    width: serde_json::Value,
    height: serde_json::Value,
    o: serde_json::Value,
) -> Result<serde_json::Value, String> {
    shapes::rect(&x, &y, &width, &height, &o).map(st)
}

/// Port of line (scripts/images/theme.mjs:55).
pub fn line(
    x1: serde_json::Value,
    y1: serde_json::Value,
    x2: serde_json::Value,
    y2: serde_json::Value,
    stroke: serde_json::Value,
    sw: serde_json::Value,
    extra: serde_json::Value,
) -> Result<serde_json::Value, String> {
    Ok(st(shapes::line(&x1, &y1, &x2, &y2, &stroke, &sw, &extra)))
}

/// Port of hbar (scripts/images/theme.mjs:59).
pub fn hbar(
    x: serde_json::Value,
    y: serde_json::Value,
    width: serde_json::Value,
    height: serde_json::Value,
    fill: serde_json::Value,
    radius: serde_json::Value,
) -> Result<serde_json::Value, String> {
    Ok(st(theme::hbar(&x, &y, &width, &height, &fill, &radius)))
}

/// Port of textWidth (scripts/images/theme.mjs:66).
pub fn text_width(
    str: serde_json::Value,
    size: serde_json::Value,
    arg2: serde_json::Value,
) -> Result<serde_json::Value, String> {
    theme::text_width(&str, &size, &arg2).map(num)
}

/// Port of svgDoc (scripts/images/theme.mjs:81).
pub fn svg_doc(arg0: serde_json::Value) -> Result<serde_json::Value, String> {
    theme::svg_doc(&arg0).map(st)
}

/// Port of glowFilter (scripts/images/theme.mjs:100).
pub fn glow_filter(
    id: serde_json::Value,
    blur: serde_json::Value,
    opacity: serde_json::Value,
) -> Result<serde_json::Value, String> {
    Ok(st(theme::glow_filter(&id, &blur, &opacity)))
}

/// Port of architectureSvg (scripts/images/architecture.mjs:26).
pub fn architecture_svg(stats: serde_json::Value) -> Result<serde_json::Value, String> {
    architecture::architecture_svg(&stats).map(st)
}

/// Port of cliSvg (scripts/images/cli.mjs:10); the date is the clock the recording pinned.
pub fn cli_svg(stats: serde_json::Value) -> Result<serde_json::Value, String> {
    cli::cli_svg(&stats, &cli::iso_date(pinned::now_ms())).map(st)
}

/// Port of coverageSvg (scripts/images/coverage.mjs:8).
pub fn coverage_svg(stats: serde_json::Value) -> Result<serde_json::Value, String> {
    coverage::coverage_svg(&stats).map(st)
}

/// Port of topEcosystems (scripts/images/data.mjs:81).
pub fn top_ecosystems(
    stats: serde_json::Value,
    n: serde_json::Value,
) -> Result<serde_json::Value, String> {
    ecos::top_ecosystems(&stats, &n)
}

/// Port of heroSvg (scripts/images/hero.mjs:15).
pub fn hero_svg(stats: serde_json::Value) -> Result<serde_json::Value, String> {
    hero::hero_svg(&stats).map(st)
}

/// Port of verdict (scripts/images/performance.mjs:13).
pub fn verdict(m: serde_json::Value) -> Result<serde_json::Value, String> {
    performance::verdict_value(&m)
}

/// Port of performanceSvg (scripts/images/performance.mjs:37).
pub fn performance_svg(metrics: serde_json::Value) -> Result<serde_json::Value, String> {
    performance::performance_svg(&metrics).map(st)
}
