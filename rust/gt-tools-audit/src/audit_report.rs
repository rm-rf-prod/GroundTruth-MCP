//! src/tools/audit-report.ts: the Markdown report and the structured content of gt_audit.

use crate::cat;
use crate::support::text::join;
use gt_core::s16::U;
use gt_sources::audit::Issue;
use serde_json::{Value, json};
use std::collections::HashMap;

const SECTION_FILES: usize = 10;
const STRUCTURED_FILES: usize = 5;

/// AuditReport.
pub struct AuditReport {
    pub text: U,
    pub structured_content: Value,
}

/// What renderAuditReport takes; `bp_map` holds the live guidance fetched per finding title.
pub struct ReportInput<'a> {
    pub project_path: &'a str,
    pub files_scanned: usize,
    pub issues: &'a [Issue],
    pub grouped: &'a [(String, Vec<&'a Issue>)],
    pub bp_map: &'a HashMap<String, U>,
    pub categories: &'a [String],
}

fn badge(severity: &str) -> &'static str {
    match severity {
        "critical" => "[CRITICAL]",
        "high" => "[HIGH]",
        "medium" => "[MEDIUM]",
        "low" => "[LOW]",
        _ => "[?]",
    }
}

/// `file:line`, or `file:cell_N:line_M` for a notebook code cell.
pub fn issue_location(issue: &Issue) -> String {
    match issue.cell {
        None => format!("{}:{}", issue.file, issue.line),
        Some(cell) => format!("{}:cell_{}:line_{}", issue.file, cell, issue.line),
    }
}

fn render_section(title: &str, issues: &[&Issue], bp_map: &HashMap<String, U>) -> U {
    let first = issues[0];
    let locations: Vec<String> = issues
        .iter()
        .take(SECTION_FILES)
        .map(|i| format!("  - `{}`", issue_location(i)))
        .collect();
    let overflow = if issues.len() > SECTION_FILES {
        format!("  - ...and {} more", issues.len() - SECTION_FILES)
    } else {
        String::new()
    };
    let bp = bp_map.get(title);
    let bp_line = match bp {
        Some(text) if !text.is_empty() => {
            cat!("**Live best practice (official docs):**\n\n", text.clone())
        }
        Some(_) => cat!(
            "**Live best practice:** no on-topic official guidance verified for this finding (generic/off-topic pages were rejected by the evidence gate). The Fix above is the canonical remediation."
        ),
        None => U::new(),
    };
    // The original drops every empty element of the list, blank separator lines included.
    let parts: Vec<U> = [
        cat!("## ", badge(first.severity.as_str()), " ", title),
        cat!(
            "**Category:** ",
            first.category.as_str(),
            " | **Severity:** ",
            first.severity.as_str(),
            " | **Count:** ",
            issues.len()
        ),
        cat!("**Problem:** ", first.detail.as_str()),
        cat!("**Fix:** ", first.fix.as_str()),
        cat!("**Files:**"),
        cat!(locations.join("\n")),
        cat!(overflow),
        bp_line,
        cat!("---"),
    ]
    .into_iter()
    .filter(|part| !part.is_empty())
    .collect();
    join(&parts, "\n")
}

/// renderAuditReport.
pub fn render_audit_report(input: &ReportInput<'_>) -> AuditReport {
    let ReportInput {
        project_path,
        files_scanned,
        issues,
        grouped,
        bp_map,
        categories,
    } = input;
    let header = cat!(
        "# Code Audit Report\n> Path: ",
        *project_path,
        "\n> Files scanned: ",
        *files_scanned,
        " | Issues: ",
        issues.len(),
        " | Unique types: ",
        grouped.len(),
        "\n> Categories: ",
        categories.join(", "),
        "\n\n---\n"
    );
    let summary = |total: usize, unique: usize, list: Vec<Value>| {
        json!({
            "projectPath": project_path,
            "filesScanned": files_scanned,
            "totalIssues": total,
            "uniqueIssueTypes": unique,
            "issues": list,
        })
    };
    if issues.is_empty() {
        let text = cat!(
            header,
            "No issues found for: ",
            categories.join(", "),
            ".\n"
        );
        return AuditReport {
            text,
            structured_content: summary(0, 0, vec![]),
        };
    }
    let list = grouped
        .iter()
        .map(|(title, occs)| {
            json!({
                "title": title,
                "severity": occs[0].severity.as_str(),
                "category": occs[0].category,
                "count": occs.len(),
                "locations": occs.iter().take(STRUCTURED_FILES).map(|i| issue_location(i)).collect::<Vec<_>>(),
            })
        })
        .collect();
    let sections: Vec<U> = grouped
        .iter()
        .map(|(title, group)| render_section(title, group, bp_map))
        .collect();
    let mut text = header;
    sections.iter().for_each(|s| text.extend_from_slice(s));
    AuditReport {
        text,
        structured_content: summary(issues.len(), grouped.len(), list),
    }
}
