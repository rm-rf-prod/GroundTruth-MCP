//! The Rust port of `src/tools/`.
//!
//! The logic lives in `gt-tools-audit`, `gt-tools-docs` and `gt-tools-search`; each function here converts the
//! arguments the JS caller passes, reads them as JS reads them (a wrong type is a TypeError with V8's text), and
//! hands back the value the original returns. After changing a signature, run `rust-anything refresh`.

#![forbid(unsafe_code)]

use serde_json::Value;

mod audit;
mod audit_report;
mod bp;
mod docs;
mod docs_report;
mod evidence;
mod examples;
mod format;
mod jsv;
#[cfg(test)]
mod replay;
mod resolve;
mod scan;
mod scan_report;
mod snippets;

/// `fetchBestPractice`.
pub async fn fetch_best_practice(query: String, tokens: f64) -> Result<String, String> {
    audit::fetch_best_practice(query, tokens).await
}

/// `issueLocation`.
pub fn issue_location(issue: Value) -> Result<String, String> {
    audit::issue_location(issue)
}

/// `renderAuditReport`.
pub fn render_audit_report(params: Value) -> Result<Value, String> {
    audit_report::render_audit_report(params)
}

/// `readProjectFiles`.
pub async fn read_project_files(
    project_path: String,
    max_files: f64,
) -> Result<Vec<Value>, String> {
    audit::read_project_files(project_path, max_files).await
}

/// `runPatterns`.
pub fn run_patterns(files: Value, categories: Vec<String>) -> Result<Vec<Value>, String> {
    audit::run_patterns(files, categories)
}

/// `groupIssues`.
pub fn group_issues(issues: Value) -> Result<Value, String> {
    audit::group_issues(issues)
}

/// `matchDepToRegistry`.
pub fn match_dep_to_registry(dep_name: String) -> Result<Option<Value>, String> {
    scan::match_dep_to_registry(dep_name)
}

/// `fetchLibraryBatches`.
pub async fn fetch_library_batches(
    matched: Value,
    versions: Value,
    topic: String,
    tokens_per_lib: f64,
    results: &mut Value,
) -> Result<(), String> {
    scan::fetch_library_batches(matched, versions, topic, tokens_per_lib, results).await
}

/// `renderScanReport`.
pub fn render_scan_report(input: Value) -> Result<Value, String> {
    scan_report::render_scan_report(input)
}

/// `renderBestPractices`.
pub fn render_best_practices(input: Value) -> Result<Value, String> {
    bp::render_best_practices(input)
}

/// `fetchDocsContent`.
pub async fn fetch_docs_content(
    target: Value,
    entry: Option<Value>,
    library_id: String,
    topic: String,
    version: Option<String>,
) -> Result<Value, String> {
    docs::fetch_docs_content(target, entry, library_id, topic, version).await
}

/// `applyTopic`.
pub async fn apply_topic(
    fetch_result: Value,
    topic: String,
    docs_url: String,
    url_patterns: Option<Vec<String>>,
) -> Result<Value, String> {
    docs::apply_topic(fetch_result, topic, docs_url, url_patterns).await
}

/// `renderDocs`.
pub fn render_docs(input: Value) -> Result<Value, String> {
    docs_report::render_docs(input)
}

/// `resolveLibraryFromId`.
pub fn resolve_library_from_id(library_id: String) -> Result<Option<Value>, String> {
    resolve::resolve_library_from_id(library_id)
}

/// `isValidPackageName`.
pub fn is_valid_package_name(pkg: String) -> Result<bool, String> {
    resolve::is_valid_package_name(pkg)
}

/// `resolveDocsTarget`.
pub async fn resolve_docs_target(
    library_id: String,
    entry: Option<Value>,
) -> Result<Value, String> {
    resolve::resolve_docs_target(library_id, entry).await
}

/// `docsFallbackResponse`.
pub async fn docs_fallback_response(params: Value) -> Result<Value, String> {
    examples::docs_fallback_response(params).await
}

/// `renderCodeSearch`.
pub fn render_code_search(params: Value) -> Result<Value, String> {
    examples::render_code_search(params)
}

/// `formatResults`.
pub fn format_results(matches: Value) -> Result<String, String> {
    format::format_results(matches)
}

/// `safeMatch`.
pub fn safe_match(m: Value) -> Result<Value, String> {
    format::safe_match(m)
}

/// `renderNoIndex`.
pub fn render_no_index(display_name: String) -> Result<Value, String> {
    snippets::render_no_index(display_name)
}

/// `renderNoTopicMatch`.
pub fn render_no_topic_match(params: Value) -> Result<Value, String> {
    snippets::render_no_topic_match(params)
}

/// `renderSnippetResult`.
pub fn render_snippet_result(params: Value) -> Result<Value, String> {
    snippets::render_snippet_result(params)
}

/// `resolveLibraryEntry`.
pub fn resolve_library_entry(library_id: String) -> Result<Value, String> {
    resolve::resolve_library_entry(library_id)
}

/// `resolveSnippetTarget`.
pub fn resolve_snippet_target(library_id: String) -> Result<Value, String> {
    resolve::resolve_snippet_target(library_id)
}
