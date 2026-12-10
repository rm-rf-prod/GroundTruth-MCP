//! Cards of the request-flow image: text lines that must fit, arrows, and the first row (architecture.mjs).

use crate::jsv::{R, num};
use crate::parts::{fits, panel};
use crate::shapes::t;
use serde_json::json;

pub const PAD: f64 = 24.0;
pub const BODY: f64 = 58.0 + 34.0;
pub const H1: f64 = 318.0;
pub const RESOLVE_STEPS: [&str; 3] = ["npm, PyPI", "crates.io, Go modules", "npm, GitHub search"];
pub const FETCH_STEPS: [&str; 5] = [
    "llms.txt",
    "Markdown negotiation",
    "HTML to Markdown",
    "GitHub docs",
    "Reader fallback",
];

#[derive(Clone, Copy)]
pub struct Card {
    pub x: f64,
    pub y: f64,
    pub w: f64,
}

/// Options of a block of lines inside a card.
pub struct Lines {
    pub size: f64,
    pub pitch: f64,
    pub mono: bool,
    pub start: f64,
}

pub const PLAIN: Lines = Lines {
    size: 17.0,
    pitch: 28.0,
    mono: false,
    start: BODY,
};

pub fn arrow(x1: f64, y1: f64, x2: f64, y2: f64, color: &str, marker: &str) -> String {
    let n = crate::jsv::n;
    format!(
        "<path d=\"M{},{} L{},{}\" stroke=\"{color}\" stroke-width=\"1.5\" fill=\"none\" marker-end=\"url(#{marker})\"/>",
        n(x1),
        n(y1),
        n(x2),
        n(y2)
    )
}

/// Plain text lines inside a card; fails when one would leave the card.
pub fn lines(card: Card, rows: &[String], o: &Lines, fill: &str) -> R<Vec<String>> {
    let mut out = Vec::new();
    for (i, r) in rows.iter().enumerate() {
        let shown = fits(r, o.size, card.w - 2.0 * PAD, o.mono)?;
        let style = json!({ "size": o.size, "mono": o.mono, "fill": fill });
        out.push(t(
            card.x + PAD,
            card.y + o.start + i as f64 * o.pitch,
            shown,
            style,
        )?);
    }
    Ok(out)
}

pub fn owned(rows: &[&str]) -> Vec<String> {
    rows.iter().map(|s| (*s).to_owned()).collect()
}

/// A panel with its numbered tag.
pub fn pan(c: Card, h: f64, title: &str, tag: &str) -> R<Vec<String>> {
    panel(
        &num(c.x),
        &num(c.y),
        &num(c.w),
        &num(h),
        &json!({ "title": title, "tag": tag }),
    )
}

pub use crate::arch_row1::{fetch_card, resolve_card, tool_card};
