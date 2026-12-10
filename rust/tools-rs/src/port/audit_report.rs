//! `renderAuditReport` (`src/tools/audit-report.ts:70`): the issues are whatever the caller passes, so the
//! report is built from JS values (`gt-tools-audit` renders typed issues, whose line is an integer).

use super::audit::location;
use super::jsv::{destructure, is_zero, join_of, length, map_pairs, read, template, undef};
use gt_core::js;
use gt_core::jsval::{prop, type_error};
use gt_core::s16::{U, out};
use gt_tools_audit::cat;
use gt_tools_audit::support::text::join;
use serde_json::{Map, Value, json};

fn badge(severity: Option<&Value>) -> U {
    let name = super::jsv::text(severity).map(|u| String::from_utf16_lossy(&u));
    cat!(match name.as_deref() {
        Some("critical") => "[CRITICAL]",
        Some("high") => "[HIGH]",
        Some("medium") => "[MEDIUM]",
        Some("low") => "[LOW]",
        _ => "[?]",
    })
}

fn section(title: &Value, group: &Value, bp_map: Option<&Value>) -> Result<U, String> {
    let list = group.as_array().map(Vec::as_slice).unwrap_or_default();
    let first = list.first();
    let first = first
        .ok_or_else(|| type_error("Cannot read properties of undefined (reading 'severity')"))?;
    let severity = prop(first, "severity")?;
    let head = cat!("## ", badge(severity), " ", template(Some(title)));
    let locations = list
        .iter()
        .take(10)
        .map(|i| Ok(cat!("  - `", location(i)?, "`")))
        .collect::<Result<Vec<U>, String>>()?;
    let overflow = if list.len() > 10 {
        cat!("  - ...and ", list.len() - 10, " more")
    } else {
        U::new()
    };
    let found = map_pairs(bp_map).and_then(|pairs| pairs.into_iter().find(|(k, _)| k == title));
    let bp = found
        .as_ref()
        .and_then(|(_, v)| super::jsv::text(Some(v)))
        .unwrap_or_default();
    let bp_line = if !bp.is_empty() {
        cat!("**Live best practice (official docs):**\n\n", bp)
    } else if found.is_some() {
        cat!(
            "**Live best practice:** no on-topic official guidance verified for this finding (generic/off-topic pages were rejected by the evidence gate). The Fix above is the canonical remediation."
        )
    } else {
        U::new()
    };
    let parts: Vec<U> = [
        head,
        cat!(
            "**Category:** ",
            template(prop(first, "category")?),
            " | **Severity:** ",
            template(severity),
            " | **Count:** ",
            list.len()
        ),
        cat!("**Problem:** ", template(prop(first, "detail")?)),
        cat!("**Fix:** ", template(prop(first, "fix")?)),
        cat!("**Files:**"),
        join(&locations, "\n"),
        overflow,
        bp_line,
        cat!("---"),
    ]
    .into_iter()
    .filter(|p| !p.is_empty())
    .collect();
    Ok(join(&parts, "\n"))
}

/// Port of `renderAuditReport` (`src/tools/audit-report.ts:70`).
pub fn render_audit_report(params: Value) -> Result<Value, String> {
    destructure(&params, "projectPath", "params")?;
    let field = |key: &str| prop(&params, key);
    let (project_path, files_scanned) = (field("projectPath")?, field("filesScanned")?);
    let (issues, grouped, bp_map) = (field("issues")?, field("grouped")?, field("bpMap")?);
    let categories = field("categories")?;
    let issue_count = length(issues)?;
    let size_text = match grouped {
        None | Some(Value::Null) => {
            return Err(super::jsv::not_callable(grouped, "grouped", "size"));
        }
        Some(_) => map_pairs(grouped).map_or_else(|| cat!("undefined"), |p| cat!(p.len())),
    };
    let header = cat!(
        "# Code Audit Report\n> Path: ",
        template(project_path),
        "\n> Files scanned: ",
        template(files_scanned),
        " | Issues: ",
        template(issue_count.map(js::number).as_ref()),
        " | Unique types: ",
        size_text,
        "\n> Categories: ",
        join_of(categories, "categories", ", ")?,
        "\n\n---\n"
    );
    let pairs = match map_pairs(grouped) {
        Some(pairs) => pairs,
        None => return Err(super::jsv::not_callable(grouped, "grouped", "entries")),
    };
    let mut summaries = Vec::new();
    for (title, group) in &pairs {
        let list = group.as_array().map(Vec::as_slice).unwrap_or_default();
        let mut locations = Vec::new();
        for issue in list.iter().take(5) {
            locations.push(out(&location(issue)?));
        }
        let first = list.first();
        let (severity, category) = match first {
            Some(f) => (read(f, "severity")?, read(f, "category")?),
            None => (undef(), undef()),
        };
        summaries.push(json!({ "title": title, "severity": severity, "category": category, "count": list.len(), "locations": locations }));
    }
    let mut structured = Map::new();
    structured.insert(
        "projectPath".into(),
        project_path.cloned().unwrap_or_else(undef),
    );
    structured.insert(
        "filesScanned".into(),
        files_scanned.cloned().unwrap_or_else(undef),
    );
    structured.insert(
        "totalIssues".into(),
        issue_count.map_or_else(undef, js::number),
    );
    structured.insert("uniqueIssueTypes".into(), json!(pairs.len()));
    structured.insert("issues".into(), Value::Array(summaries));
    if is_zero(issue_count.map(js::number).as_ref()) {
        let none = cat!(
            "No issues found for: ",
            join_of(categories, "categories", ", ")?,
            ".\n"
        );
        structured.insert("totalIssues".into(), json!(0));
        structured.insert("uniqueIssueTypes".into(), json!(0));
        structured.insert("issues".into(), json!([]));
        return Ok(json!({ "text": out(&cat!(header, none)), "structuredContent": structured }));
    }
    let mut text = header;
    for (title, group) in &pairs {
        text.extend(section(title, group, bp_map)?);
    }
    Ok(json!({ "text": out(&text), "structuredContent": structured }))
}
