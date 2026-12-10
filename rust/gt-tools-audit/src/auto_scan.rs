//! src/tools/auto-scan.ts: the gt_auto_scan handler.

use crate::auto_scan_fetch::{LibraryResult, fetch_library_batches, match_dep_to_registry};
use crate::auto_scan_report::{DependencySource, ScanReportInput, render_scan_report};
use crate::cat;
use crate::support::args::{number, project_path, text, text_result};
use crate::support::entry::Entry;
use crate::support::js_text::to_js_string;
use gt_core::js::string_units;
use gt_core::s16::{self, U, out};
use gt_net::guard::with_tool_timeout;
use gt_net::telemetry::{TelemetryContext, with_telemetry};
use gt_sources::skip_deps;
use gt_utils::port::path_guard::safeguard_path;
use serde_json::{Value, json};
use std::collections::HashSet;
use std::convert::Infallible;
use std::sync::{Arc, Mutex, PoisonError};

/// A survey, not a deep-dive: 10 x 500 tokens keeps the default reply near 19 K chars.
const MAX_FETCHED: usize = 10;

fn sources_of(found: Vec<Value>) -> Vec<DependencySource> {
    found
        .iter()
        .map(|source| DependencySource {
            file: source["file"].as_str().unwrap_or_default().to_owned(),
            dependencies: source["dependencies"]
                .as_array()
                .map(|list| list.iter().filter_map(string_units).collect())
                .unwrap_or_default(),
        })
        .collect()
}

/// detectAllVersions as (package, version text) pairs, in the map's order.
async fn detect_versions(project: &str, names: Vec<String>) -> Vec<(String, String)> {
    let found = gt_utils::port::detect_all_versions(project.to_owned(), names)
        .await
        .unwrap_or(Value::Null);
    found["$map"]
        .as_array()
        .map(|pairs| {
            pairs
                .iter()
                .filter_map(|p| Some((p[0].as_str()?.to_owned(), to_js_string(&p[1]))))
                .collect()
        })
        .unwrap_or_default()
}

async fn run(ctx: Arc<TelemetryContext>, args: Value) -> Value {
    let topic = text(&args, "topic").unwrap_or_else(|| "latest best practices".to_owned());
    let tokens_per_lib = number(&args, "tokensPerLib", 500.0);
    let Ok(resolved) = safeguard_path(&project_path(&args)) else {
        return text_result(&cat!("Invalid project path."));
    };
    let sources = sources_of(
        gt_deps::port::detect_dependencies(resolved.clone())
            .await
            .unwrap_or_default(),
    );
    if sources.is_empty() {
        return text_result(&cat!(
            "No dependency files found in: ",
            resolved,
            "\n\nLooked for: package.json, requirements.txt, pyproject.toml, Cargo.toml, go.mod, *.ipynb (project root)\n\nTry providing the correct projectPath or use gt_get_docs / gt_best_practices directly."
        ));
    }
    let mut all_deps: Vec<U> = Vec::new();
    let mut seen: HashSet<U> = HashSet::new();
    for dep in sources.iter().flat_map(|s| &s.dependencies) {
        if !skip_deps().has(&s16::string(&s16::lower(dep))) && seen.insert(dep.clone()) {
            all_deps.push(dep.clone());
        }
    }
    let mut matched: Vec<(U, Entry)> = Vec::new();
    let mut unmatched: Vec<U> = Vec::new();
    for dep in &all_deps {
        match match_dep_to_registry(&s16::string(dep)) {
            None => unmatched.push(dep.clone()),
            Some(entry) if !matched.iter().any(|(_, m)| m.id() == entry.id()) => {
                matched.push((dep.clone(), entry))
            }
            Some(_) => {}
        }
    }
    let top_matched: Vec<(U, Entry)> = matched.iter().take(MAX_FETCHED).cloned().collect();
    let not_fetched: Vec<String> = matched
        .iter()
        .skip(MAX_FETCHED)
        .map(|(_, e)| e.name().to_owned())
        .collect();
    let names: Vec<String> = all_deps.iter().map(|d| s16::string(d)).collect();
    let versions = detect_versions(&resolved, names).await;
    let results: Arc<Mutex<Vec<LibraryResult>>> = Arc::default();
    let to_fetch: Vec<(String, Entry)> = top_matched
        .iter()
        .map(|(dep, e)| (s16::string(dep), *e))
        .collect();
    let work = fetch_library_batches(
        to_fetch,
        versions.clone(),
        topic.clone(),
        tokens_per_lib,
        Arc::clone(&results),
    );
    with_tool_timeout(move || work, (), None).await;
    let results = results
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone();
    let report = render_scan_report(&ScanReportInput {
        project_path: &resolved,
        topic: &topic,
        sources: &sources,
        total_deps: all_deps.len(),
        top_matched: &top_matched,
        not_fetched: &not_fetched,
        unmatched: &unmatched,
        versions: &versions,
        results: &results,
    });
    ctx.set_resolved(results.iter().any(|r| !r.failed));
    let notice = gt_utils::port::with_notice(String::new())
        .ok()
        .and_then(|v| string_units(&v))
        .unwrap_or_default();
    json!({
        "content": [{ "type": "text", "text": out(&[notice, report.text].concat()) }],
        "structuredContent": report.structured_content,
    })
}

/// gt_auto_scan: the CallToolResult of one call; `args` are the validated arguments.
pub async fn handle(args: &Value) -> Value {
    let args = args.clone();
    match with_telemetry("gt_auto_scan", None, |ctx| async move {
        Ok::<Value, Infallible>(run(ctx, args).await)
    })
    .await
    {
        Ok(result) => result,
        Err(never) => match never {},
    }
}
