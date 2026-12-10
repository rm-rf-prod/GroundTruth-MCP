//! Cards, text blocks and arrows of the request-flow image (architecture.mjs helpers).

use crate::jsv::{R, n};
use crate::shapes::{rect_n, t};
use crate::theme::{CARD, GRAY, LINE2, MUTED, TEAL, TEXT2};
use serde_json::{Value, json};

pub const ROW1: f64 = 214.0;
pub const ROW2: f64 = 610.0;
pub const LH: f64 = 33.0;
/// y offset of a card title baseline, also where the flow arrows attach.
pub const HEAD: f64 = 52.0;

pub struct Card<'a> {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub num: &'a str,
    pub title: &'a str,
    pub accent: bool,
}

pub fn card(c: &Card) -> R<Vec<String>> {
    let stroke = if c.accent { TEAL } else { LINE2 };
    let mut out = vec![rect_n(
        c.x,
        c.y,
        c.w,
        c.h,
        json!({ "r": 14, "fill": CARD, "stroke": stroke }),
    )?];
    if !c.num.is_empty() {
        out.push(t(
            c.x + 24.0,
            c.y + 30.0,
            c.num,
            json!({ "size": 16, "mono": true, "fill": MUTED }),
        )?);
    }
    out.push(t(
        c.x + 24.0,
        c.y + HEAD + 8.0,
        c.title,
        json!({ "size": 25, "weight": 600 }),
    )?);
    Ok(out)
}

/// Lines of text one under the other; mono is only set when asked for.
pub fn body(x: f64, y: f64, lines: &[String], size: f64, mono: bool) -> R<Vec<String>> {
    let mut o: Value = json!({ "size": size, "fill": TEXT2 });
    if mono {
        o["mono"] = json!(true);
    }
    lines
        .iter()
        .enumerate()
        .map(|(i, l)| t(x, y + i as f64 * LH, l.as_str(), o.clone()))
        .collect()
}

pub fn lines(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_owned()).collect()
}

pub fn arrow(x1: f64, y1: f64, x2: f64, y2: f64, color: &str, marker: &str) -> String {
    format!(
        "<path d=\"M{},{} L{},{}\" stroke=\"{color}\" stroke-width=\"1.5\" fill=\"none\" marker-end=\"url(#{marker})\"/>",
        n(x1),
        n(y1),
        n(x2),
        n(y2)
    )
}

pub fn arrow_gray(x1: f64, y1: f64, x2: f64, y2: f64) -> String {
    arrow(x1, y1, x2, y2, GRAY, "ah")
}
