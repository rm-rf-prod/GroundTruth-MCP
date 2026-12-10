//! JS bindings for `src/tools/`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;

/// mimalloc: faster than the system allocator per call, and batches on all cores do not
/// serialize on it.
#[cfg(feature = "global-allocator")]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

pub mod utf16;

fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "unknown panic".into())
}

#[allow(dead_code)]
fn run<T>(f: impl FnOnce() -> Result<T, String>) -> napi::Result<T> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(result) => result.map_err(napi::Error::from_reason),
        Err(payload) => Err(napi::Error::from_reason(format!(
            "Rust panic: {}",
            panic_message(&*payload)
        ))),
    }
}

#[allow(dead_code)]
async fn run_async<T>(f: impl std::future::Future<Output = Result<T, String>>) -> napi::Result<T> {
    use futures::FutureExt as _;
    match std::panic::AssertUnwindSafe(f).catch_unwind().await {
        Ok(result) => result.map_err(napi::Error::from_reason),
        Err(payload) => Err(napi::Error::from_reason(format!(
            "Rust panic: {}",
            panic_message(&*payload)
        ))),
    }
}

/// `fetchBestPractice`.
#[napi(js_name = "fetchBestPractice")]
pub async fn fetch_best_practice(query: String, tokens: f64) -> napi::Result<String> {
    crate::run_async(async move {
        let out = port::fetch_best_practice(query, tokens).await?;
        Ok(out)
    })
    .await
}

/// `issueLocation`.
#[napi(js_name = "issueLocation")]
pub fn issue_location(issue: String) -> napi::Result<String> {
    crate::run(move || {
        let issue = crate::js::from_json(&issue)?;
        let out = port::issue_location(issue)?;
        Ok(out)
    })
}

/// `renderAuditReport`.
#[napi(js_name = "renderAuditReport")]
pub fn render_audit_report(params: String) -> napi::Result<String> {
    crate::run(move || {
        let params = crate::js::from_json(&params)?;
        let out = port::render_audit_report(params)?;
        crate::js::to_json(&out)
    })
}

/// `readProjectFiles`.
#[napi(js_name = "readProjectFiles")]
pub async fn read_project_files(project_path: String, max_files: f64) -> napi::Result<String> {
    crate::run_async(async move {
        let out = port::read_project_files(project_path, max_files).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `runPatterns`.
#[napi(js_name = "runPatterns")]
pub fn run_patterns(files: String, categories: Vec<String>) -> napi::Result<String> {
    crate::run(move || {
        let files = crate::js::from_json(&files)?;
        let out = port::run_patterns(files, categories)?;
        crate::js::to_json(&out)
    })
}

/// `groupIssues`.
#[napi(js_name = "groupIssues")]
pub fn group_issues(issues: String) -> napi::Result<String> {
    crate::run(move || {
        let issues = crate::js::from_json(&issues)?;
        let out = port::group_issues(issues)?;
        crate::js::to_json(&out)
    })
}

/// `matchDepToRegistry`.
#[napi(js_name = "matchDepToRegistry")]
pub fn match_dep_to_registry(dep_name: String) -> napi::Result<String> {
    crate::run(move || {
        let out = port::match_dep_to_registry(dep_name)?;
        crate::js::to_json(&out)
    })
}

/// `fetchLibraryBatches`.
#[napi(js_name = "fetchLibraryBatches")]
pub async fn fetch_library_batches(
    matched: String,
    versions: String,
    topic: String,
    tokens_per_lib: f64,
    results: String,
) -> napi::Result<String> {
    crate::run_async(async move {
        let matched = crate::js::from_json(&matched)?;
        let versions = crate::js::from_json(&versions)?;
        let mut results = crate::js::from_json(&results)?;
        let (ret, error): (serde_json::Value, Option<String>) = match port::fetch_library_batches(matched, versions, topic, tokens_per_lib, &mut results).await {
            Ok(_) => (crate::js::undefined(), None),
            Err(e) => (crate::js::undefined(), Some(e)),
        };
        let mut after = serde_json::Map::new();
        after.insert("4".to_string(), serde_json::to_value(&results).map_err(|e| e.to_string())?);
        crate::js::to_json(&serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": String::new() }))
    })
    .await
}

/// `renderScanReport`.
#[napi(js_name = "renderScanReport")]
pub fn render_scan_report(input: String) -> napi::Result<String> {
    crate::run(move || {
        let input = crate::js::from_json(&input)?;
        let out = port::render_scan_report(input)?;
        crate::js::to_json(&out)
    })
}

/// `renderBestPractices`.
#[napi(js_name = "renderBestPractices")]
pub fn render_best_practices(input: String) -> napi::Result<String> {
    crate::run(move || {
        let input = crate::js::from_json(&input)?;
        let out = port::render_best_practices(input)?;
        crate::js::to_json(&out)
    })
}

/// `fetchDocsContent`.
#[napi(js_name = "fetchDocsContent")]
pub async fn fetch_docs_content(
    target: String,
    entry: String,
    library_id: String,
    topic: String,
    version: Option<String>,
) -> napi::Result<String> {
    crate::run_async(async move {
        let target = crate::js::from_json(&target)?;
        let entry = crate::js::from_json(&entry)?;
        let out = port::fetch_docs_content(target, entry, library_id, topic, version).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `applyTopic`.
#[napi(js_name = "applyTopic")]
pub async fn apply_topic(
    fetch_result: String,
    topic: String,
    docs_url: String,
    url_patterns: String,
) -> napi::Result<String> {
    crate::run_async(async move {
        let fetch_result = crate::js::from_json(&fetch_result)?;
        let url_patterns = crate::js::from_json(&url_patterns)?;
        let out = port::apply_topic(fetch_result, topic, docs_url, url_patterns).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `renderDocs`.
#[napi(js_name = "renderDocs")]
pub fn render_docs(input: String) -> napi::Result<String> {
    crate::run(move || {
        let input = crate::js::from_json(&input)?;
        let out = port::render_docs(input)?;
        crate::js::to_json(&out)
    })
}

/// `resolveLibraryFromId`.
#[napi(js_name = "resolveLibraryFromId")]
pub fn resolve_library_from_id(library_id: String) -> napi::Result<String> {
    crate::run(move || {
        let out = port::resolve_library_from_id(library_id)?;
        crate::js::to_json(&out)
    })
}

/// `isValidPackageName`.
#[napi(js_name = "isValidPackageName")]
pub fn is_valid_package_name(pkg: String) -> napi::Result<bool> {
    crate::run(move || {
        let out = port::is_valid_package_name(pkg)?;
        Ok(out)
    })
}

/// `resolveDocsTarget`.
#[napi(js_name = "resolveDocsTarget")]
pub async fn resolve_docs_target(library_id: String, entry: String) -> napi::Result<String> {
    crate::run_async(async move {
        let entry = crate::js::from_json(&entry)?;
        let out = port::resolve_docs_target(library_id, entry).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `docsFallbackResponse`.
#[napi(js_name = "docsFallbackResponse")]
pub async fn docs_fallback_response(params: String) -> napi::Result<String> {
    crate::run_async(async move {
        let params = crate::js::from_json(&params)?;
        let out = port::docs_fallback_response(params).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `renderCodeSearch`.
#[napi(js_name = "renderCodeSearch")]
pub fn render_code_search(params: String) -> napi::Result<String> {
    crate::run(move || {
        let params = crate::js::from_json(&params)?;
        let out = port::render_code_search(params)?;
        crate::js::to_json(&out)
    })
}

/// `formatResults`.
#[napi(js_name = "formatResults")]
pub fn format_results(matches: String) -> napi::Result<String> {
    crate::run(move || {
        let matches = crate::js::from_json(&matches)?;
        let out = port::format_results(matches)?;
        Ok(out)
    })
}

/// `safeMatch`.
#[napi(js_name = "safeMatch")]
pub fn safe_match(m: String) -> napi::Result<String> {
    crate::run(move || {
        let m = crate::js::from_json(&m)?;
        let out = port::safe_match(m)?;
        crate::js::to_json(&out)
    })
}

/// `renderNoIndex`.
#[napi(js_name = "renderNoIndex")]
pub fn render_no_index(display_name: String) -> napi::Result<String> {
    crate::run(move || {
        let out = port::render_no_index(display_name)?;
        crate::js::to_json(&out)
    })
}

/// `renderNoTopicMatch`.
#[napi(js_name = "renderNoTopicMatch")]
pub fn render_no_topic_match(params: String) -> napi::Result<String> {
    crate::run(move || {
        let params = crate::js::from_json(&params)?;
        let out = port::render_no_topic_match(params)?;
        crate::js::to_json(&out)
    })
}

/// `renderSnippetResult`.
#[napi(js_name = "renderSnippetResult")]
pub fn render_snippet_result(params: String) -> napi::Result<String> {
    crate::run(move || {
        let params = crate::js::from_json(&params)?;
        let out = port::render_snippet_result(params)?;
        crate::js::to_json(&out)
    })
}

/// `resolveLibraryEntry`.
#[napi(js_name = "resolveLibraryEntry")]
pub fn resolve_library_entry(library_id: String) -> napi::Result<String> {
    crate::run(move || {
        let out = port::resolve_library_entry(library_id)?;
        crate::js::to_json(&out)
    })
}

/// `resolveSnippetTarget`.
#[napi(js_name = "resolveSnippetTarget")]
pub fn resolve_snippet_target(library_id: String) -> napi::Result<String> {
    crate::run(move || {
        let out = port::resolve_snippet_target(library_id)?;
        crate::js::to_json(&out)
    })
}

// ---- the binary wire ------------------------------------------------------------------------

type WireBuffers = (
    napi::bindgen_prelude::Uint8Array,
    napi::bindgen_prelude::Uint8Array,
    napi::bindgen_prelude::Uint32Array,
);

thread_local! {
    static WIRE: std::cell::RefCell<Option<WireBuffers>> = const { std::cell::RefCell::new(None) };
    static PENDING: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
    static SCRATCH: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Registers the argument, result and argument-length buffers `index.cjs` uses.
#[napi(js_name = "rustAnythingWireInit")]
pub fn rust_anything_wire_init(
    input: napi::bindgen_prelude::Uint8Array,
    output: napi::bindgen_prelude::Uint8Array,
    mut len: napi::bindgen_prelude::Uint32Array,
) {
    WIRE.with(|w| {
        let mut w = w.borrow_mut();
        if let Some((_, _, old)) = w.as_mut() {
            // SAFETY: the call is synchronous; JS does not touch `wLen` until it returns.
            let old = unsafe { old.as_mut() };
            if let Some(owner) = old.get_mut(1) {
                *owner = 0;
            }
        }
        // SAFETY: the call is synchronous; JS does not touch `wLen` until it returns.
        if let Some(owner) = unsafe { len.as_mut() }.get_mut(1) {
            *owner = 1;
        }
        *w = Some((input, output, len));
    });
}

/// Copies a result that did not fit into the (now larger) result buffer.
#[napi(js_name = "rustAnythingWireFlush")]
pub fn rust_anything_wire_flush() -> f64 {
    let bytes = PENDING.with(|p| std::mem::take(&mut *p.borrow_mut()));
    WIRE.with(|w| {
        let mut w = w.borrow_mut();
        let Some((_, output, _)) = w.as_mut() else {
            return -1.0;
        };
        // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
        let out = unsafe { output.as_mut() };
        let n = bytes.len().min(out.len());
        out[..n].copy_from_slice(&bytes[..n]);
        n as f64
    })
}

/// Reads the argument bytes (`wLen[0]` of them), runs `f`, and writes its result; a negative
/// return is the size of a result that did not fit, kept for `rustAnythingWireFlush`.
fn wire_io(
    f: impl FnOnce(&mut wire::Reader, &mut wire::Writer) -> Result<(), String>,
) -> napi::Result<f64> {
    WIRE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some((input, output, len)) = guard.as_mut() else {
            return Err(napi::Error::from_reason(
                "rust-anything: the wire buffers are not registered",
            ));
        };
        let len = (len.first().copied().unwrap_or(0) as usize).min(input.len());
        let mut w = wire::Writer(SCRATCH.with(|s| std::mem::take(&mut *s.borrow_mut())));
        w.0.clear();
        let result = run(|| f(&mut wire::Reader::new(&input[..len]), &mut w));
        let keep = |w: wire::Writer| SCRATCH.with(|s| *s.borrow_mut() = w.0);
        match result {
            // A result of another shape than the TS type: JS runs the call through JSON.
            Err(e) if e.reason.starts_with(wire::MISMATCH) => {
                keep(w);
                return Ok(f64::NAN);
            }
            Err(e) => {
                keep(w);
                let mut m = wire::Writer::default();
                m.string16(&e.reason);
                // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
                let out = unsafe { output.as_mut() };
                if m.0.len() > out.len() {
                    return Err(e);
                }
                out[..m.0.len()].copy_from_slice(&m.0);
                return Ok(f64::INFINITY);
            }
            Ok(()) => {}
        }
        // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
        let out = unsafe { output.as_mut() };
        let n = w.0.len();
        if n > out.len() {
            PENDING.with(|p| *p.borrow_mut() = w.0);
            return Ok(-(n as f64));
        }
        out[..n].copy_from_slice(&w.0);
        keep(w);
        Ok(n as f64)
    })
}

static S_ISSUE_LOCATION_0: wire::Schema = wire::Schema::Dyn;

/// `issueLocation` over the binary wire.
#[napi(js_name = "issueLocationWire")]
pub fn issue_location_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let issue: serde_json::Value = wire::read_value(r, &S_ISSUE_LOCATION_0)?;
        let out = &port::issue_location(issue)?;
        w.string16(out);
        Ok(())
    })
}

static S_RENDER_AUDIT_REPORT_0: wire::Schema = wire::Schema::Dyn;
static S_RENDER_AUDIT_REPORT_OUT: wire::Schema = wire::Schema::Obj(&[
    ("text", wire::Schema::Str16),
    (
        "structuredContent",
        wire::Schema::Obj(&[
            ("projectPath", wire::Schema::Str16),
            ("filesScanned", wire::Schema::Num),
            ("totalIssues", wire::Schema::Num),
            ("uniqueIssueTypes", wire::Schema::Num),
            (
                "issues",
                wire::Schema::List(&wire::Schema::Obj(&[
                    ("title", wire::Schema::Str16),
                    ("severity", wire::Schema::OptJs(&wire::Schema::Str16)),
                    ("category", wire::Schema::OptJs(&wire::Schema::Str16)),
                    ("count", wire::Schema::Num),
                    ("locations", wire::Schema::List(&wire::Schema::Dyn)),
                ])),
            ),
        ]),
    ),
]);

/// `renderAuditReport` over the binary wire.
#[napi(js_name = "renderAuditReportWire")]
pub fn render_audit_report_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let params: serde_json::Value = wire::read_value(r, &S_RENDER_AUDIT_REPORT_0)?;
        let out = &port::render_audit_report(params)?;
        wire::write_value(w, out, &S_RENDER_AUDIT_REPORT_OUT)?;
        Ok(())
    })
}

static S_RUN_PATTERNS_0: wire::Schema = wire::Schema::Dyn;
static S_RUN_PATTERNS_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("file", wire::Schema::Str16),
    ("line", wire::Schema::Num),
    ("cell", wire::Schema::OptJs(&wire::Schema::Num)),
    ("category", wire::Schema::Str16),
    ("severity", wire::Schema::Str16),
    ("title", wire::Schema::Str16),
    ("detail", wire::Schema::Str16),
    ("fix", wire::Schema::Str16),
    ("docsQuery", wire::Schema::OptJs(&wire::Schema::Str16)),
]));

/// `runPatterns` over the binary wire.
#[napi(js_name = "runPatternsWire")]
pub fn run_patterns_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let files: serde_json::Value = wire::read_value(r, &S_RUN_PATTERNS_0)?;
        let categories: Vec<String> = r.list(|r| r.string16())?;
        let out = &port::run_patterns(files, categories)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_RUN_PATTERNS_OUT.inner())?;
        }
        Ok(())
    })
}

static S_GROUP_ISSUES_0: wire::Schema = wire::Schema::Dyn;
static S_GROUP_ISSUES_OUT: wire::Schema = wire::Schema::Dyn;

/// `groupIssues` over the binary wire.
#[napi(js_name = "groupIssuesWire")]
pub fn group_issues_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let issues: serde_json::Value = wire::read_value(r, &S_GROUP_ISSUES_0)?;
        let out = &port::group_issues(issues)?;
        wire::write_value(w, out, &S_GROUP_ISSUES_OUT)?;
        Ok(())
    })
}

static S_MATCH_DEP_TO_REGISTRY_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("aliases", wire::Schema::List(&wire::Schema::Str16)),
    ("description", wire::Schema::Str16),
    ("docsUrl", wire::Schema::Str16),
    ("llmsTxtUrl", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("llmsFullTxtUrl", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("githubUrl", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("npmPackage", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("pypiPackage", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("language", wire::Schema::List(&wire::Schema::Str16)),
    ("tags", wire::Schema::List(&wire::Schema::Str16)),
    (
        "bestPracticesPaths",
        wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
    ),
    (
        "urlPatterns",
        wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
    ),
]));

/// `matchDepToRegistry` over the binary wire.
#[napi(js_name = "matchDepToRegistryWire")]
pub fn match_dep_to_registry_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let dep_name: String = r.string16()?;
        let out = &port::match_dep_to_registry(dep_name)?;
        match out {
            Some(x0) => {
                w.tag(1);
                wire::write_value(w, x0, S_MATCH_DEP_TO_REGISTRY_OUT.inner())?;
            }
            None => w.tag(2),
        }
        Ok(())
    })
}

static S_RENDER_SCAN_REPORT_0: wire::Schema = wire::Schema::Dyn;
static S_RENDER_SCAN_REPORT_OUT: wire::Schema = wire::Schema::Obj(&[
    ("text", wire::Schema::Str16),
    ("structuredContent", wire::Schema::Map16(&wire::Schema::Dyn)),
]);

/// `renderScanReport` over the binary wire.
#[napi(js_name = "renderScanReportWire")]
pub fn render_scan_report_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let input: serde_json::Value = wire::read_value(r, &S_RENDER_SCAN_REPORT_0)?;
        let out = &port::render_scan_report(input)?;
        wire::write_value(w, out, &S_RENDER_SCAN_REPORT_OUT)?;
        Ok(())
    })
}

static S_RENDER_BEST_PRACTICES_0: wire::Schema = wire::Schema::Dyn;
static S_RENDER_BEST_PRACTICES_OUT: wire::Schema = wire::Schema::Dyn;

/// `renderBestPractices` over the binary wire.
#[napi(js_name = "renderBestPracticesWire")]
pub fn render_best_practices_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let input: serde_json::Value = wire::read_value(r, &S_RENDER_BEST_PRACTICES_0)?;
        let out = &port::render_best_practices(input)?;
        wire::write_value(w, out, &S_RENDER_BEST_PRACTICES_OUT)?;
        Ok(())
    })
}

static S_RENDER_DOCS_0: wire::Schema = wire::Schema::Dyn;
static S_RENDER_DOCS_OUT: wire::Schema = wire::Schema::Obj(&[
    (
        "response",
        wire::Schema::Obj(&[
            (
                "content",
                wire::Schema::List(&wire::Schema::Obj(&[
                    ("type", wire::Schema::Str16),
                    ("text", wire::Schema::Str16),
                ])),
            ),
            ("structuredContent", wire::Schema::Map16(&wire::Schema::Dyn)),
        ]),
    ),
    ("resolved", wire::Schema::Bool),
]);

/// `renderDocs` over the binary wire.
#[napi(js_name = "renderDocsWire")]
pub fn render_docs_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let input: serde_json::Value = wire::read_value(r, &S_RENDER_DOCS_0)?;
        let out = &port::render_docs(input)?;
        wire::write_value(w, out, &S_RENDER_DOCS_OUT)?;
        Ok(())
    })
}

static S_RESOLVE_LIBRARY_FROM_ID_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("aliases", wire::Schema::List(&wire::Schema::Str16)),
    ("description", wire::Schema::Str16),
    ("docsUrl", wire::Schema::Str16),
    ("llmsTxtUrl", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("llmsFullTxtUrl", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("githubUrl", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("npmPackage", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("pypiPackage", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("language", wire::Schema::List(&wire::Schema::Str16)),
    ("tags", wire::Schema::List(&wire::Schema::Str16)),
    (
        "bestPracticesPaths",
        wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
    ),
    (
        "urlPatterns",
        wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
    ),
]));

/// `resolveLibraryFromId` over the binary wire.
#[napi(js_name = "resolveLibraryFromIdWire")]
pub fn resolve_library_from_id_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let library_id: String = r.string16()?;
        let out = &port::resolve_library_from_id(library_id)?;
        match out {
            Some(x0) => {
                w.tag(1);
                wire::write_value(w, x0, S_RESOLVE_LIBRARY_FROM_ID_OUT.inner())?;
            }
            None => w.tag(2),
        }
        Ok(())
    })
}

/// `isValidPackageName` over the binary wire.
#[napi(js_name = "isValidPackageNameWire")]
pub fn is_valid_package_name_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let pkg: String = r.string16()?;
        let out = &port::is_valid_package_name(pkg)?;
        w.bool(*out);
        Ok(())
    })
}

static S_RENDER_CODE_SEARCH_0: wire::Schema = wire::Schema::Dyn;
static S_RENDER_CODE_SEARCH_OUT: wire::Schema = wire::Schema::Obj(&[
    ("text", wire::Schema::Str16),
    ("response", wire::Schema::Dyn),
]);

/// `renderCodeSearch` over the binary wire.
#[napi(js_name = "renderCodeSearchWire")]
pub fn render_code_search_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let params: serde_json::Value = wire::read_value(r, &S_RENDER_CODE_SEARCH_0)?;
        let out = &port::render_code_search(params)?;
        wire::write_value(w, out, &S_RENDER_CODE_SEARCH_OUT)?;
        Ok(())
    })
}

static S_FORMAT_RESULTS_0: wire::Schema = wire::Schema::Dyn;

/// `formatResults` over the binary wire.
#[napi(js_name = "formatResultsWire")]
pub fn format_results_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let matches: serde_json::Value = wire::read_value(r, &S_FORMAT_RESULTS_0)?;
        let out = &port::format_results(matches)?;
        w.string16(out);
        Ok(())
    })
}

static S_SAFE_MATCH_0: wire::Schema = wire::Schema::Dyn;
static S_SAFE_MATCH_OUT: wire::Schema = wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("description", wire::Schema::Str16),
    ("docsUrl", wire::Schema::Str16),
    ("llmsTxtUrl", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("llmsFullTxtUrl", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("githubUrl", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("score", wire::Schema::Num),
    ("source", wire::Schema::Str16),
]);

/// `safeMatch` over the binary wire.
#[napi(js_name = "safeMatchWire")]
pub fn safe_match_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let m: serde_json::Value = wire::read_value(r, &S_SAFE_MATCH_0)?;
        let out = &port::safe_match(m)?;
        wire::write_value(w, out, &S_SAFE_MATCH_OUT)?;
        Ok(())
    })
}

static S_RENDER_NO_INDEX_OUT: wire::Schema = wire::Schema::Dyn;

/// `renderNoIndex` over the binary wire.
#[napi(js_name = "renderNoIndexWire")]
pub fn render_no_index_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let display_name: String = r.string16()?;
        let out = &port::render_no_index(display_name)?;
        wire::write_value(w, out, &S_RENDER_NO_INDEX_OUT)?;
        Ok(())
    })
}

static S_RENDER_NO_TOPIC_MATCH_0: wire::Schema = wire::Schema::Dyn;
static S_RENDER_NO_TOPIC_MATCH_OUT: wire::Schema = wire::Schema::Dyn;

/// `renderNoTopicMatch` over the binary wire.
#[napi(js_name = "renderNoTopicMatchWire")]
pub fn render_no_topic_match_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let params: serde_json::Value = wire::read_value(r, &S_RENDER_NO_TOPIC_MATCH_0)?;
        let out = &port::render_no_topic_match(params)?;
        wire::write_value(w, out, &S_RENDER_NO_TOPIC_MATCH_OUT)?;
        Ok(())
    })
}

static S_RENDER_SNIPPET_RESULT_0: wire::Schema = wire::Schema::Dyn;
static S_RENDER_SNIPPET_RESULT_OUT: wire::Schema = wire::Schema::Dyn;

/// `renderSnippetResult` over the binary wire.
#[napi(js_name = "renderSnippetResultWire")]
pub fn render_snippet_result_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let params: serde_json::Value = wire::read_value(r, &S_RENDER_SNIPPET_RESULT_0)?;
        let out = &port::render_snippet_result(params)?;
        wire::write_value(w, out, &S_RENDER_SNIPPET_RESULT_OUT)?;
        Ok(())
    })
}

static S_RESOLVE_LIBRARY_ENTRY_OUT: wire::Schema = wire::Schema::Dyn;

/// `resolveLibraryEntry` over the binary wire.
#[napi(js_name = "resolveLibraryEntryWire")]
pub fn resolve_library_entry_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let library_id: String = r.string16()?;
        let out = &port::resolve_library_entry(library_id)?;
        wire::write_value(w, out, &S_RESOLVE_LIBRARY_ENTRY_OUT)?;
        Ok(())
    })
}

static S_RESOLVE_SNIPPET_TARGET_OUT: wire::Schema = wire::Schema::Dyn;

/// `resolveSnippetTarget` over the binary wire.
#[napi(js_name = "resolveSnippetTargetWire")]
pub fn resolve_snippet_target_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let library_id: String = r.string16()?;
        let out = &port::resolve_snippet_target(library_id)?;
        wire::write_value(w, out, &S_RESOLVE_SNIPPET_TARGET_OUT)?;
        Ok(())
    })
}
