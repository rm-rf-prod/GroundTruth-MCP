//! src/tools/docs.ts: the gt_get_docs handler.

use crate::docs_evidence::{Pass, escalate};
use crate::docs_fetch::{Fetched, apply_topic, fetch_docs_content};
use crate::docs_report::{DocsReportInput, render_docs};
use crate::docs_resolve::{Resolved, resolve_docs_target, resolve_library_from_id};
use crate::support::evidence_render::EvidenceSource;
use crate::support::guard::{EXTRACTION_REFUSAL, is_extraction_attempt};
use crate::support::pipeline::{extract, sanitize};
use crate::support::result::finish;
use gt_core::js::string_units;
use gt_core::s16::u;
use gt_docs::doc_fetch_cache::source_type_name;
use gt_net::clock::now_ms;
use gt_net::constants::default_token_limit;
use gt_net::telemetry::{TelemetryContext, with_telemetry};
use gt_tools_audit::support::args::{number, text, text_result};
use gt_tools_audit::support::entry::Entry;
use gt_utils::evidence_gate::check_evidence;
use gt_utils::port::detect_version_from_lockfile;
use gt_utils::port::path_guard::safeguard_path;
use serde_json::Value;
use std::sync::Arc;

/// The version the project's lockfile pins for the library; none when the path is refused or nothing is pinned.
async fn locked_version(entry: Entry, project_path: &str) -> Option<String> {
    let package = entry
        .npm_package()
        .or_else(|| entry.pypi_package())
        .or_else(|| entry.id().rsplit('/').next())
        .filter(|p| !p.is_empty())?;
    // safeguardPath throws on system and hidden paths: those skip detection.
    let root = safeguard_path(project_path).ok()?;
    let found = detect_version_from_lockfile(root, package.to_owned())
        .await
        .ok()?;
    string_units(&found)
        .map(|v| gt_core::s16::string(&v))
        .filter(|v| !v.is_empty())
}

async fn run(ctx: Arc<TelemetryContext>, args: Value) -> Result<Value, String> {
    let started_at = now_ms();
    let library_id = text(&args, "libraryId").unwrap_or_default();
    let topic = text(&args, "topic").unwrap_or_default();
    let mut version = text(&args, "version");
    let tokens = number(&args, "tokens", default_token_limit());
    let project_path = text(&args, "projectPath").filter(|p| !p.is_empty());
    // Guard only the resolution identifier: the topic filters content within one resolved library.
    if is_extraction_attempt(&library_id)? {
        ctx.set_resolved(true);
        return Ok(text_result(&u(EXTRACTION_REFUSAL)));
    }
    let entry = resolve_library_from_id(&library_id);
    if version.as_deref().is_none_or(str::is_empty)
        && let (Some(path), Some(entry)) = (&project_path, entry)
        && let Some(detected) = locked_version(entry, path).await
    {
        version = Some(detected);
    }
    let target = match resolve_docs_target(&library_id, entry) {
        Resolved::Target(target) => target,
        Resolved::Message(message) => return Ok(text_result(&u(&message))),
    };
    let patterns = entry.and_then(|e| e.url_patterns());
    let mut fetched =
        match fetch_docs_content(&target, entry, &library_id, &topic, version.as_deref()).await? {
            Fetched::Docs(found) => found,
            Fetched::Message(message) => return Ok(text_result(&message)),
        };
    if !topic.is_empty() {
        fetched = apply_topic(fetched, &topic, &target.docs_url, patterns.as_deref()).await?;
    }
    let safe = sanitize(&fetched.content)?;
    let (text, truncated) = extract(&safe, &topic, tokens)?;
    let evidence = check_evidence(&text, &topic)?;
    let sources_tried = vec![EvidenceSource {
        url: fetched.url.clone(),
        source_type: Some(source_type_name(fetched.source_type).to_owned()),
        fetched_at: fetched.fetched_at.clone().filter(|at| !at.is_empty()),
    }];
    let pass = Pass {
        fetch_result: fetched,
        safe,
        text,
        truncated,
        evidence,
        escalated: false,
        sources_tried,
    };
    let pass = escalate(
        pass,
        &topic,
        &target.docs_url,
        patterns.as_deref(),
        tokens,
        started_at,
    )
    .await?;
    let rendered = render_docs(&DocsReportInput {
        library_id,
        display_name: target.display_name,
        topic,
        version,
        text: pass.text,
        safe: pass.safe,
        truncated: pass.truncated,
        fetch_result: pass.fetch_result,
        evidence: pass.evidence,
        escalated: pass.escalated,
        sources_tried: pass.sources_tried,
    })?;
    ctx.set_resolved(rendered.resolved);
    Ok(rendered.response)
}

/// gt_get_docs: the CallToolResult of one call; `args` are the validated arguments.
pub async fn handle(args: &Value) -> Value {
    let args = args.clone();
    finish(with_telemetry("gt_get_docs", None, |ctx| run(ctx, args)).await)
}
