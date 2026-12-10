//! `renderScanReport` (`src/tools/auto-scan-report.ts:23`), read as JS reads the input: the dependency count can be
//! any number and a matched entry can be missing.

use super::jsv::{
    destructure, join_of, length, map_pairs, member, not_callable, printed, read, template, undef,
};
use gt_core::js;
use gt_core::jsval::prop;
use gt_core::s16::{U, out};
use gt_tools_audit::cat;
use gt_tools_audit::support::text::join;
use serde_json::{Map, Value, json};

fn array<'a>(v: Option<&'a Value>, name: &str, method: &str) -> Result<&'a [Value], String> {
    match v {
        Some(Value::Array(list)) => Ok(list),
        other => Err(not_callable(other, name, method)),
    }
}

/// `a.length + b.length`.
fn total(a: Option<f64>, b: Option<f64>) -> U {
    template_number(a.zip(b).map_or(f64::NAN, |(a, b)| a + b))
}

fn template_number(n: f64) -> U {
    js::number_to_string(n).encode_utf16().collect()
}

fn versions_line(versions: Option<&Value>) -> Result<Option<U>, String> {
    let v = match versions {
        None | Some(Value::Null) => return Err(not_callable(versions, "versions", "size")),
        Some(v) => v,
    };
    let pairs = map_pairs(Some(v)).unwrap_or_default();
    if map_pairs(Some(v)).is_none() || pairs.is_empty() {
        return Ok(None);
    }
    let shown: Vec<U> = pairs
        .iter()
        .map(|(k, v)| cat!(template(Some(k)), "@", template(Some(v))))
        .collect();
    Ok(Some(cat!(
        "> Lockfile versions detected: ",
        join(&shown, ", ")
    )))
}

/// Port of `renderScanReport` (`src/tools/auto-scan-report.ts:23`).
pub fn render_scan_report(input: Value) -> Result<Value, String> {
    destructure(&input, "projectPath", "input")?;
    let f = |k: &str| prop(&input, k);
    let (project_path, topic, sources, total_deps) = (
        f("projectPath")?,
        f("topic")?,
        f("sources")?,
        f("totalDeps")?,
    );
    let (top_matched, not_fetched, unmatched) =
        (f("topMatched")?, f("notFetched")?, f("unmatched")?);
    let (versions, results) = (f("versions")?, f("results")?);
    let mut files = Vec::new();
    for s in array(sources, "sources", "map")? {
        let deps = length(prop(s, "dependencies")?)?;
        files.push(cat!(
            "- ",
            printed(s, "file")?,
            " (",
            template(deps.map(js::number).as_ref()),
            " deps)"
        ));
    }
    let (matched_count, fetched_count) = (length(top_matched)?, length(not_fetched)?);
    let source_count = length(sources)?;
    let not_fetched_line = if fetched_count.is_some_and(|n| n > 0.0) {
        cat!(
            "> Not fetched: ",
            join_of(not_fetched, "notFetched", ", ")?,
            " \u{2014} use gt_best_practices for a deep-dive on any of these."
        )
    } else {
        U::new()
    };
    let unmatched_count = length(unmatched)?;
    let unmatched_line = if unmatched_count.is_some_and(|n| n > 0.0) {
        let all = array(unmatched, "unmatched", "slice")?;
        let more = if all.len() > 10 {
            format!(" +{} more", all.len() - 10)
        } else {
            String::new()
        };
        cat!(
            "> Unresolved: ",
            super::jsv::join_items(&all[..all.len().min(10)], ", "),
            more,
            " \u{2014} use gt_resolve_library for these."
        )
    } else {
        U::new()
    };
    let lines: Vec<Option<U>> = vec![
        Some(cat!("# Project Dependency Scan")),
        Some(cat!("> Path: ", template(project_path))),
        Some(cat!("> Topic: ", template(topic))),
        Some(cat!(
            "> Found ",
            template(total_deps),
            " dependencies across ",
            template(source_count.map(js::number).as_ref()),
            " file(s)"
        )),
        Some(cat!(
            "> Matched ",
            total(matched_count, fetched_count),
            " to registry, fetched best practices for ",
            template(matched_count.map(js::number).as_ref())
        )),
        versions_line(versions)?,
        Some(U::new()),
        Some(cat!("**Files scanned:**")),
        Some(join(&files, "\n")),
        Some(U::new()),
        Some(not_fetched_line),
        Some(unmatched_line),
        Some(U::new()),
        Some(cat!("---")),
        Some(U::new()),
    ];
    let lines: Vec<U> = lines.into_iter().flatten().collect();
    let mut sections = Vec::new();
    for r in array(results, "results", "map")? {
        sections.push(cat!(
            "## ",
            printed(r, "name")?,
            "\n> Source: ",
            printed(r, "url")?,
            "\n\n",
            printed(r, "content")?,
            "\n\n---\n"
        ));
    }
    let text = cat!(join(&lines, "\n"), join(&sections, "\n"));
    let mut names = Vec::new();
    for s in array(sources, "sources", "map")? {
        names.push(read(s, "file")?);
    }
    let mut ids = Vec::new();
    for m in array(top_matched, "topMatched", "map")? {
        ids.push(
            member(prop(m, "entry")?, "id")?
                .cloned()
                .unwrap_or_else(undef),
        );
    }
    let shown = array(unmatched, "unmatched", "slice")?;
    let mut summary = Vec::new();
    for r in array(results, "results", "map")? {
        summary.push(json!({ "name": read(r, "name")?, "url": read(r, "url")?, "content": read(r, "content")? }));
    }
    let mut structured = Map::new();
    for (key, value) in [
        ("projectPath", project_path.cloned().unwrap_or_else(undef)),
        ("topic", topic.cloned().unwrap_or_else(undef)),
        ("filesScanned", Value::Array(names)),
        (
            "totalDependencies",
            total_deps.cloned().unwrap_or_else(undef),
        ),
        ("matched", Value::Array(ids)),
        (
            "unmatched",
            Value::Array(shown[..shown.len().min(20)].to_vec()),
        ),
        ("results", Value::Array(summary)),
    ] {
        structured.insert(key.to_owned(), value);
    }
    Ok(json!({ "text": out(&text), "structuredContent": structured }))
}
