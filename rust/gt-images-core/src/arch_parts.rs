//! Fixed pieces of the request-flow image: step names, column geometry, markers, tool columns.

use crate::archcard::{Card, LH};
use crate::jsv::{Kind, R, V, get, kind, method, to_s};

pub const STEPS: [&str; 5] = [
    "llms.txt",
    "Markdown negotiation",
    "HTML to Markdown",
    "GitHub docs",
    "Reader fallback",
];

/// A card column: x and width.
pub type Col = (f64, f64);

pub fn at<'a>(c: Col, y: f64, h: f64, num: &'a str, title: &'a str, accent: bool) -> Card<'a> {
    Card {
        x: c.0,
        y,
        w: c.1,
        h,
        num,
        title,
        accent,
    }
}

pub fn marker(id: &str, color: &str, start: bool) -> String {
    let (ref_x, orient) = if start {
        (1, "auto-start-reverse")
    } else {
        (9, "auto")
    };
    format!(
        "<marker id=\"{id}\" viewBox=\"0 0 10 10\" refX=\"{ref_x}\" refY=\"5\" markerWidth=\"9\" markerHeight=\"9\" orient=\"{orient}\"><path d=\"M0,1 L9,5 L0,9 Z\" fill=\"{color}\"/></marker>"
    )
}

/// The tool names without their gt_ prefix, in the two columns of the tools card.
pub fn tool_columns(stats: &V, half: usize) -> R<(Vec<String>, Vec<String>)> {
    let list = get(stats, "toolNames")?;
    method(&list, "stats.toolNames", "map")?;
    let Kind::Arr(items) = kind(&list) else {
        return Ok((Vec::new(), Vec::new()));
    }; // INFALLIBLE: method() passed
    let mut names = Vec::new();
    for item in items {
        method(item, "n", "replace")?;
        let s = to_s(item);
        names.push(s.strip_prefix("gt_").map_or(s.clone(), str::to_owned));
    }
    let cut = half.min(names.len());
    Ok((names[..cut].to_vec(), names[cut..].to_vec()))
}

/// Where the five columns sit and how tall the client card is.
#[derive(Clone, Copy)]
pub struct Geo {
    pub client: Col,
    pub tools: Col,
    pub resolve: Col,
    pub fetch: Col,
    pub cache: Col,
    pub client_h: f64,
}

impl Default for Geo {
    fn default() -> Geo {
        let mut cols: Vec<Col> = Vec::new();
        let mut cx = 72.0;
        for cw in [216.0, 348.0, 232.0, 340.0, 172.0] {
            cols.push((cx, cw));
            cx += cw + 36.0;
        }
        let [client, tools, resolve, fetch, cache] = [cols[0], cols[1], cols[2], cols[3], cols[4]];
        Geo {
            client,
            tools,
            resolve,
            fetch,
            cache,
            client_h: 104.0 + 2.0 * LH + 30.0,
        }
    }
}
