//! src/tools/audit.ts: the gt_audit handler.

use crate::audit_fixes::fetch_best_practice;
use crate::audit_report::{ReportInput, render_audit_report};
use crate::audit_scan::{group_issues, read_project_files, run_patterns};
use crate::cat;
use crate::support::args::{categories, number, project_path, text_result};
use gt_core::s16::{U, out};
use gt_net::guard::with_tool_timeout;
use gt_net::telemetry::{TelemetryContext, with_telemetry};
use gt_sources::audit::Issue;
use gt_utils::port::path_guard::safeguard_path;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::convert::Infallible;
use std::sync::{Arc, Mutex, PoisonError};

/// How many finding types get live guidance.
const TOP_ISSUES: usize = 6;

fn severity_rank(issue: &Issue) -> u8 {
    match issue.severity.as_str() {
        "critical" => 0,
        "high" => 1,
        "medium" => 2,
        _ => 3,
    }
}

/// Live guidance for the top finding types, at most `TOOL_TIMEOUT_MS`; what arrived by then is used.
async fn fetch_guidance(top: Vec<(String, String)>, tokens: f64) -> HashMap<String, U> {
    let found: Arc<Mutex<HashMap<String, U>>> = Arc::default();
    let shared = Arc::clone(&found);
    let per_issue = (tokens / top.len() as f64).floor();
    with_tool_timeout(
        move || async move {
            futures::future::join_all(top.into_iter().map(|(title, query)| {
                let found = Arc::clone(&shared);
                async move {
                    if let Ok(bp) = fetch_best_practice(&query, per_issue).await {
                        found
                            .lock()
                            .unwrap_or_else(PoisonError::into_inner)
                            .insert(title, bp);
                    }
                }
            }))
            .await;
        },
        (),
        None,
    )
    .await;
    let snapshot = found.lock().unwrap_or_else(PoisonError::into_inner).clone();
    drop(found);
    snapshot
}

async fn run(ctx: Arc<TelemetryContext>, args: Value) -> Value {
    let categories = categories(&args);
    let tokens = number(&args, "tokens", 4000.0);
    let max_files = number(&args, "maxFiles", 50.0);
    let Ok(resolved) = safeguard_path(&project_path(&args)) else {
        return text_result(&cat!("Invalid project path."));
    };
    let files = read_project_files(&resolved, max_files as usize);
    if files.is_empty() {
        return text_result(&cat!("No source files found in: ", resolved));
    }
    let mut issues = run_patterns(&files, &categories);
    issues.sort_by_key(severity_rank);
    let grouped = group_issues(&issues);
    let top: Vec<(String, String)> = grouped
        .iter()
        .take(TOP_ISSUES)
        .map(|(title, group)| {
            (
                title.clone(),
                group[0].docs_query.clone().unwrap_or_else(|| title.clone()),
            )
        })
        .collect();
    let bp_map = if top.is_empty() {
        HashMap::new()
    } else {
        fetch_guidance(top, tokens).await
    };
    let report = render_audit_report(&ReportInput {
        project_path: &resolved,
        files_scanned: files.len(),
        issues: &issues,
        grouped: &grouped,
        bp_map: &bp_map,
        categories: &categories,
    });
    ctx.set_resolved(!issues.is_empty() || !files.is_empty());
    json!({
        "content": [{ "type": "text", "text": out(&report.text) }],
        "structuredContent": report.structured_content,
    })
}

/// gt_audit: the CallToolResult of one call; `args` are the validated arguments.
pub async fn handle(args: &Value) -> Value {
    let args = args.clone();
    match with_telemetry("gt_audit", None, |ctx| async move {
        Ok::<Value, Infallible>(run(ctx, args).await)
    })
    .await
    {
        Ok(result) => result,
        Err(never) => match never {},
    }
}
