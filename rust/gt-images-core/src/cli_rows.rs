//! The terminal lines of the cli image, excerpted from real output (cli.mjs).

use crate::theme::{MUTED, TEAL, TEAL_SOFT, TEXT, TEXT2};
use serde_json::{Value, json};

const FETCHED: &str = "2026-12-10";
const URL: &str = "https://react.dev/reference/react/useEffect.md";

/// One terminal line: spans of (text, fill, bold), the gap after it, an optional tag, band and cursor.
pub struct Row {
    pub spans: Vec<(String, &'static str, bool)>,
    pub gap: f64,
    pub tag: Option<&'static str>,
    pub band: bool,
    pub cursor: bool,
}

fn row(spans: &[(&str, &'static str, bool)], gap: f64, tag: Option<&'static str>) -> Row {
    let spans = spans
        .iter()
        .map(|(s, c, b)| ((*s).to_owned(), *c, *b))
        .collect();
    Row {
        spans,
        gap,
        tag,
        band: false,
        cursor: false,
    }
}

pub fn rows() -> Vec<Row> {
    let src = format!("Source: {URL}");
    let fetched = format!("- Fetched live {FETCHED}");
    let source = format!("- {src} (deep-fetch)");
    let lead = format!("> Source: deep-fetch {} ", '\u{2014}');
    let mut band = row(
        &[
            ("## ", MUTED, false),
            ("`useEffect(setup, dependencies?)`", TEXT, false),
        ],
        0.0,
        None,
    );
    band.band = true;
    let mut cursor = row(&[("$ ", TEAL, true)], 0.0, None);
    cursor.cursor = true;
    vec![
        row(
            &[
                ("$ ", TEAL, true),
                ("gt-mcp docs react useEffect", TEXT, false),
            ],
            0.0,
            None,
        ),
        row(
            &[("# React Documentation", TEXT, true)],
            10.0,
            Some("answer header"),
        ),
        row(
            &[(lead.as_str(), TEXT2, false), (URL, TEAL_SOFT, false)],
            0.0,
            None,
        ),
        row(&[("> Topic: useEffect", TEXT2, false)], 16.0, None),
        row(
            &[("## ", MUTED, false), (src.as_str(), TEXT, true)],
            0.0,
            Some("ranked sections"),
        ),
        row(&[("...", MUTED, false)], 4.0, None),
        band,
        row(
            &[(
                "Call `useEffect` at the top level of your component to declare an Effect:",
                TEXT2,
                false,
            )],
            0.0,
            None,
        ),
        row(&[("...", MUTED, false)], 16.0, None),
        row(
            &[("## ", MUTED, false), ("Evidence", TEXT, true)],
            0.0,
            Some("evidence footer"),
        ),
        row(&[(fetched.as_str(), TEXT2, false)], 0.0, None),
        row(&[(source.as_str(), TEXT2, false)], 0.0, None),
        row(
            &[(
                "- Topic coverage: 1/1 terms, 50 occurrences, present in headings + code blocks",
                TEXT2,
                false,
            )],
            14.0,
            None,
        ),
        cursor,
    ]
}

pub fn spans(r: &Row) -> Value {
    let list: Vec<Value> = r
        .spans
        .iter()
        .map(|(s, fill, bold)| {
            let o = if *bold {
                json!({ "fill": fill, "weight": 700 })
            } else {
                json!({ "fill": fill })
            };
            json!([s, o])
        })
        .collect();
    Value::Array(list)
}
