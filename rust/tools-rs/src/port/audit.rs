//! `src/tools/audit-fixes.ts`, `audit-scan.ts` and the location of `audit-report.ts`.

use super::jsv::{items, read, template};
use gt_core::js;
use gt_core::jsval::{prop, type_error};
use gt_core::s16::{self, U, out};
use gt_sources::audit::Issue;
use gt_tools_audit::audit_scan::{self, SourceFile};
use gt_tools_audit::cat;
use gt_tools_audit::support::comment_map::skip_file;
use serde_json::{Map, Value, json};

/// Port of `fetchBestPractice` (`src/tools/audit-fixes.ts:100`).
pub async fn fetch_best_practice(query: String, tokens: f64) -> Result<String, String> {
    let found = gt_tools_audit::audit_fixes::fetch_best_practice(&query, tokens).await?;
    Ok(s16::string(&found))
}

/// `file:line`, or `file:cell_N:line_M` for any object the caller passes.
pub(super) fn location(issue: &Value) -> Result<U, String> {
    let cell = prop(issue, "cell")?;
    let (file, line) = (
        template(prop(issue, "file")?),
        template(prop(issue, "line")?),
    );
    Ok(match cell {
        None => cat!(file, ":", line),
        Some(cell) => cat!(file, ":cell_", template(Some(cell)), ":line_", line),
    })
}

/// Port of `issueLocation` (`src/tools/audit-report.ts:28`).
pub fn issue_location(issue: Value) -> Result<String, String> {
    Ok(s16::string(&location(&issue)?))
}

/// `files.length >= maxFiles` is true from this many files on.
fn file_limit(max: f64) -> usize {
    if max.is_nan() {
        usize::MAX
    } else if max <= 0.0 {
        0
    } else if max >= usize::MAX as f64 {
        usize::MAX
    } else {
        max.ceil() as usize
    }
}

fn source_value(file: SourceFile) -> Value {
    let mut map = Map::new();
    map.insert("path".into(), Value::String(file.path));
    map.insert("content".into(), out(&file.content));
    if let Some(lines) = file.line_map {
        let pairs = lines.into_iter().map(|(cell, line)| json!([cell, line]));
        map.insert("lineMap".into(), Value::Array(pairs.collect()));
    }
    Value::Object(map)
}

/// Port of `readProjectFiles` (`src/tools/audit-scan.ts:14`).
pub async fn read_project_files(
    project_path: String,
    max_files: f64,
) -> Result<Vec<Value>, String> {
    let files = audit_scan::read_project_files(&project_path, file_limit(max_files));
    Ok(files.into_iter().map(source_value).collect())
}

/// A notebook's `lineMap`: pairs of numbers. shortcut: anything else is read as absent, because a pattern needs a
/// matching line to use it and no recorded case has one; upgrade when a real input passes another shape.
fn line_map(value: Option<&Value>) -> Option<Vec<(usize, usize)>> {
    let pair = |p: &Value| {
        let p = p.as_array()?;
        let at = |i: usize| p.get(i).and_then(js::as_number).map(|n| n as usize);
        Some((at(0)?, at(1)?))
    };
    value?.as_array()?.iter().map(pair).collect()
}

fn source_file(file: &Value) -> Result<SourceFile, String> {
    let path = s16::string(&template(prop(file, "path")?));
    if skip_file(&s16::u(&path)) {
        return Ok(SourceFile {
            path,
            content: U::new(),
            line_map: None,
        });
    }
    let content = match prop(file, "content")? {
        Some(v) if js::string_units(v).is_some() => js::string_units(v).unwrap_or_default(),
        // buildCommentMap reads `length` first; a value that has one fails later, at `split`.
        Some(Value::Null) => {
            return Err(type_error(
                "Cannot read properties of null (reading 'length')",
            ));
        }
        None => {
            return Err(type_error(
                "Cannot read properties of undefined (reading 'length')",
            ));
        }
        Some(_) => return Err(type_error("file.content.split is not a function")),
    };
    Ok(SourceFile {
        path,
        content,
        line_map: line_map(prop(file, "lineMap")?),
    })
}

fn issue_value(issue: &Issue) -> Value {
    let mut map = Map::new();
    map.insert("file".into(), Value::String(issue.file.clone()));
    map.insert("line".into(), json!(issue.line));
    map.insert("category".into(), Value::String(issue.category.clone()));
    map.insert("severity".into(), json!(issue.severity.as_str()));
    map.insert("title".into(), Value::String(issue.title.clone()));
    map.insert("detail".into(), Value::String(issue.detail.clone()));
    map.insert("fix".into(), Value::String(issue.fix.clone()));
    if let Some(query) = &issue.docs_query {
        map.insert("docsQuery".into(), Value::String(query.clone()));
    }
    if let Some(cell) = issue.cell {
        map.insert("cell".into(), json!(cell));
    }
    Value::Object(map)
}

/// Port of `runPatterns` (`src/tools/audit-scan.ts:94`).
pub fn run_patterns(files: Value, categories: Vec<String>) -> Result<Vec<Value>, String> {
    let files = items(Some(&files), "files")?
        .iter()
        .map(source_file)
        .collect::<Result<Vec<_>, _>>()?;
    let issues = audit_scan::run_patterns(&files, &categories);
    Ok(issues.iter().map(issue_value).collect())
}

/// Port of `groupIssues` (`src/tools/audit-scan.ts:147`).
pub fn group_issues(issues: Value) -> Result<Value, String> {
    let mut groups: Vec<(Value, Vec<Value>)> = Vec::new();
    for issue in items(Some(&issues), "issues")? {
        let title = read(&issue, "title")?;
        match groups.iter_mut().find(|(key, _)| *key == title) {
            Some((_, list)) => list.push(issue),
            None => groups.push((title, vec![issue])),
        }
    }
    let pairs = groups.into_iter().map(|(k, v)| json!([k, v]));
    Ok(json!({ "$map": pairs.collect::<Vec<_>>() }))
}
