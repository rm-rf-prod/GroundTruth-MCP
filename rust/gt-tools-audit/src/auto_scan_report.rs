//! src/tools/auto-scan-report.ts: the Markdown report and the structured content of gt_auto_scan.

use crate::auto_scan_fetch::LibraryResult;
use crate::cat;
use crate::support::entry::Entry;
use crate::support::text::join;
use gt_core::s16::{U, out};
use serde_json::{Value, json};

const UNRESOLVED_SHOWN: usize = 10;
const UNMATCHED_STRUCTURED: usize = 20;

/// DependencySource: a manifest and the dependencies it names.
#[derive(Clone, Debug, PartialEq)]
pub struct DependencySource {
    pub file: String,
    pub dependencies: Vec<U>,
}

/// ScanReportInput.
pub struct ScanReportInput<'a> {
    pub project_path: &'a str,
    pub topic: &'a str,
    pub sources: &'a [DependencySource],
    pub total_deps: usize,
    pub top_matched: &'a [(U, Entry)],
    /// Matched libraries past the fetch cap, listed by name only.
    pub not_fetched: &'a [String],
    pub unmatched: &'a [U],
    pub versions: &'a [(String, String)],
    pub results: &'a [LibraryResult],
}

/// ScanReport.
pub struct ScanReport {
    pub text: U,
    pub structured_content: Value,
}

fn header(input: &ScanReportInput<'_>) -> U {
    let ScanReportInput {
        project_path,
        topic,
        sources,
        total_deps,
        top_matched,
        not_fetched,
        unmatched,
        versions,
        ..
    } = input;
    let files_list: Vec<U> = sources
        .iter()
        .map(|s| cat!("- ", s.file.as_str(), " (", s.dependencies.len(), " deps)"))
        .collect();
    let versions_line = if versions.is_empty() {
        None
    } else {
        let pinned: Vec<String> = versions
            .iter()
            .map(|(name, version)| format!("{name}@{version}"))
            .collect();
        Some(cat!("> Lockfile versions detected: ", pinned.join(", ")))
    };
    let not_fetched_line = if not_fetched.is_empty() {
        U::new()
    } else {
        cat!(
            "> Not fetched: ",
            not_fetched.join(", "),
            " — use gt_best_practices for a deep-dive on any of these."
        )
    };
    let unmatched_line = if unmatched.is_empty() {
        U::new()
    } else {
        let shown = join(&unmatched[..unmatched.len().min(UNRESOLVED_SHOWN)], ", ");
        let more = if unmatched.len() > UNRESOLVED_SHOWN {
            format!(" +{} more", unmatched.len() - UNRESOLVED_SHOWN)
        } else {
            String::new()
        };
        cat!(
            "> Unresolved: ",
            shown,
            more,
            " — use gt_resolve_library for these."
        )
    };
    let lines: Vec<U> = [
        Some(cat!("# Project Dependency Scan")),
        Some(cat!("> Path: ", *project_path)),
        Some(cat!("> Topic: ", *topic)),
        Some(cat!(
            "> Found ",
            *total_deps,
            " dependencies across ",
            sources.len(),
            " file(s)"
        )),
        Some(cat!(
            "> Matched ",
            top_matched.len() + not_fetched.len(),
            " to registry, fetched best practices for ",
            top_matched.len()
        )),
        versions_line,
        Some(U::new()),
        Some(cat!("**Files scanned:**")),
        Some(join(&files_list, "\n")),
        Some(U::new()),
        Some(not_fetched_line),
        Some(unmatched_line),
        Some(U::new()),
        Some(cat!("---")),
        Some(U::new()),
    ]
    .into_iter()
    .flatten()
    .collect();
    join(&lines, "\n")
}

/// renderScanReport.
pub fn render_scan_report(input: &ScanReportInput<'_>) -> ScanReport {
    let ScanReportInput {
        project_path,
        topic,
        sources,
        total_deps,
        top_matched,
        unmatched,
        results,
        ..
    } = input;
    let sections: Vec<U> = results
        .iter()
        .map(|r| {
            cat!(
                "## ",
                r.name.as_str(),
                "\n> Source: ",
                r.url.as_str(),
                "\n\n",
                r.content.clone(),
                "\n\n---\n"
            )
        })
        .collect();
    let mut text = header(input);
    text.extend(join(&sections, "\n"));
    let structured_content = json!({
        "projectPath": project_path,
        "topic": topic,
        "filesScanned": sources.iter().map(|s| s.file.as_str()).collect::<Vec<_>>(),
        "totalDependencies": total_deps,
        "matched": top_matched.iter().map(|(_, entry)| entry.id()).collect::<Vec<_>>(),
        "unmatched": unmatched.iter().take(UNMATCHED_STRUCTURED).map(|d| out(d)).collect::<Vec<_>>(),
        "results": results.iter().map(|r| json!({ "name": r.name, "url": r.url, "content": out(&r.content) })).collect::<Vec<_>>(),
    });
    ScanReport {
        text,
        structured_content,
    }
}
