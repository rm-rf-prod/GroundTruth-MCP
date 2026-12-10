//! Shared by the audit tests: the corpus files and what the port answers for them.

use gt_core::s16::u;
use gt_sources::audit::{Ctx, audit_patterns, line_offsets, split_lines};
use serde_json::Value;

pub fn parse(text: &str) -> Value {
    serde_json::from_str(text).expect("tests/fixtures: valid JSON")
}

/// The patterns that fire on each line of one file, as the Rust port answers.
pub fn ported_hits(path: Option<&str>, content: &str) -> Vec<Vec<usize>> {
    let content = u(content);
    let path = path.map(u);
    let lines = split_lines(&content);
    let offsets = line_offsets(&lines);
    let patterns = audit_patterns();
    (0..lines.len())
        .map(|i| {
            let ctx = Ctx {
                line: lines[i],
                content: &content,
                char_offset: offsets[i],
                lines: &lines,
                line_index: i,
                file_path: path.as_deref(),
            };
            (0..patterns.len())
                .filter(|&k| patterns[k].test(&ctx))
                .collect()
        })
        .collect()
}

pub fn expected_hits(file: &Value, lines: usize) -> Vec<Vec<usize>> {
    let mut out = vec![Vec::new(); lines];
    for entry in file.as_array().expect("expected: a list per file") {
        let line = entry[0].as_u64().expect("expected: line index") as usize;
        out[line] = entry[1]
            .as_array()
            .expect("expected: hits")
            .iter()
            .filter_map(Value::as_u64)
            .map(|k| k as usize)
            .collect();
    }
    out
}
