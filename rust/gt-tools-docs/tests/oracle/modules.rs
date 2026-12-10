//! The module-level cases (tests/fixtures/modules.jsonl): the pub functions of the crate called with the inputs the
//! original's were, answers as {"ok": value} or {"error": message}.

use gt_core::s16::{out, u};
use gt_net::types::{FetchResult, LibraryMatch, Snippet, SnippetIndex};
use gt_tools_docs::best_practices_report::{ReportInput, render_best_practices};
use gt_tools_docs::docs_report::{DocsReportInput, render_docs};
use gt_tools_docs::docs_resolve::{
    Resolved, is_valid_package_name, resolve_docs_target, resolve_library_from_id,
};
use gt_tools_docs::resolve_format::{format_results, safe_match};
use gt_tools_docs::snippets_report::{
    NoTopicMatch, SnippetResult, render_no_index, render_no_topic_match, render_snippet_result,
};
use gt_tools_docs::snippets_resolve::{
    SnippetResolved, resolve_library_entry, resolve_snippet_target,
};
use gt_tools_docs::support::evidence_render::{build_evidence_block, weak_evidence_note};
use serde_json::{Map, Value, json};

use crate::parse::{answer, brief, check, from, opt, put, sources, target, text};

/// `resolve_*` answers are structs in Rust, so their key order is not part of the contract.
pub fn ordered(function: &str) -> bool {
    !matches!(function, "resolve_snippet_target" | "resolve_docs_target")
}

fn run_inner(function: &str, v: &Value) -> Result<Value, String> {
    let units = |r: Result<Vec<u16>, String>| r.map(|t| out(&t));
    Ok(match function {
        "format_results" => out(&format_results(&from::<Vec<LibraryMatch>>(v)?)?),
        "safe_match" => safe_match(&from::<LibraryMatch>(v)?)?,
        "render_no_index" => render_no_index(v.as_str().unwrap_or_default()),
        "render_no_topic_match" => {
            let index: SnippetIndex = from(&v["index"])?;
            render_no_topic_match(&NoTopicMatch {
                index: &index,
                display_name: &text(v, "displayName"),
                library: &text(v, "library"),
                topic: &text(v, "topic"),
                version: opt(v, "version"),
                language: opt(v, "language"),
            })
        }
        "render_snippet_result" => {
            let snippets: Vec<Snippet> = from(&v["snippets"])?;
            render_snippet_result(&SnippetResult {
                snippets: &snippets,
                library: &text(v, "library"),
                display_name: &text(v, "displayName"),
                topic: &text(v, "topic"),
                version: opt(v, "version"),
                language: opt(v, "language"),
                source_url: &text(v, "sourceUrl"),
                built_at: &text(v, "builtAt"),
                from_cache: v["fromCache"].as_bool().unwrap_or_default(),
            })?
        }
        "resolve_library_entry" => brief(resolve_library_entry(v.as_str().unwrap_or_default())),
        "resolve_library_from_id" => brief(resolve_library_from_id(v.as_str().unwrap_or_default())),
        "resolve_snippet_target" => match resolve_snippet_target(v.as_str().unwrap_or_default()) {
            SnippetResolved::Message(m) => json!(m),
            SnippetResolved::Target(t) => {
                let mut m = Map::new();
                m.insert("library".to_owned(), json!(t.library));
                m.insert("displayName".to_owned(), json!(t.display_name));
                m.insert("docsUrl".to_owned(), json!(t.docs_url));
                put(&mut m, "llmsTxtUrl", t.llms_txt_url.as_deref());
                put(&mut m, "llmsFullTxtUrl", t.llms_full_txt_url.as_deref());
                put(&mut m, "githubUrl", t.github_url.as_deref());
                Value::Object(m)
            }
        },
        "is_valid_package_name" => json!(is_valid_package_name(v.as_str().unwrap_or_default())),
        "resolve_docs_target" => {
            let entry = opt(v, "entryId").and_then(resolve_library_from_id);
            match resolve_docs_target(&text(v, "libraryId"), entry) {
                Resolved::Message(m) => json!(m),
                Resolved::Target(t) => target(&t),
            }
        }
        "render_best_practices" => render_best_practices(&ReportInput {
            display_name: text(v, "displayName"),
            resolved_id: text(v, "resolvedId"),
            topic: text(v, "topic"),
            text: u(&text(v, "text")),
            source_url: text(v, "sourceUrl"),
            truncated: v["truncated"].as_bool().unwrap_or_default(),
            source_type: text(v, "sourceType"),
            evidence: check(&v["evidence"]),
            escalated: v["escalated"].as_bool().unwrap_or_default(),
            sources_tried: sources(&v["sourcesTried"]),
        })?,
        "render_docs" => {
            let fetch_result: FetchResult = from(&v["fetchResult"])?;
            let done = render_docs(&DocsReportInput {
                library_id: text(v, "libraryId"),
                display_name: text(v, "displayName"),
                topic: text(v, "topic"),
                version: opt(v, "version").map(str::to_owned),
                text: u(&text(v, "text")),
                safe: u(&text(v, "safe")),
                truncated: v["truncated"].as_bool().unwrap_or_default(),
                fetch_result,
                evidence: check(&v["evidence"]),
                escalated: v["escalated"].as_bool().unwrap_or_default(),
                sources_tried: sources(&v["sourcesTried"]),
            })?;
            json!({ "response": done.response, "resolved": done.resolved })
        }
        "build_evidence_block" => {
            let c = (!v["check"].is_null()).then(|| check(&v["check"]));
            out(&build_evidence_block(
                &sources(&v["sources"]),
                &text(v, "topic"),
                c.as_ref(),
                v["escalated"].as_bool().unwrap_or_default(),
            ))
        }
        "weak_evidence_note" => units(Ok(weak_evidence_note(&check(v))))?,
        other => return Err(format!("unknown module function {other}")),
    })
}

/// One module case: the crate's answer as {"ok"} or {"error"}.
pub fn run(function: &str, input: &Value) -> Value {
    answer(run_inner(function, input))
}
