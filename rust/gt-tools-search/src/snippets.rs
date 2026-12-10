//! src/tools/snippets.ts: the gt_snippets handler.

use crate::snippets_rebuild::{Call, Rebuilt, rebuild};
use crate::support::convert::snippets_of;
use gt_core::js::string_units;
use gt_core::s16::{self, u};
use gt_net::guard::with_tool_timeout;
use gt_net::telemetry::{TelemetryContext, with_telemetry};
use gt_svc::snippet_store::SnippetStore;
use gt_tools_audit::support::args::{number, text, text_result};
use gt_tools_docs::snippets_report::{SnippetResult, render_snippet_result};
use gt_tools_docs::snippets_resolve::{
    SnippetResolved, resolve_library_entry, resolve_snippet_target,
};
use gt_tools_docs::support::guard::{EXTRACTION_REFUSAL, is_extraction_attempt};
use gt_tools_docs::support::result::finish;
use gt_utils::port::detect_version_from_lockfile;
use serde_json::Value;
use std::sync::Arc;

/// Returned when the whole pipeline exceeds the tool timeout: an actionable next step beats a hung call.
const TIMEOUT_TEXT: &str =
    "Snippet indexing timed out. Retry, or call gt_get_docs with the same topic.";

/// The version the project's lockfile pins for the library; none when nothing is pinned or the lockfile cannot be read.
async fn locked_version(
    entry: gt_tools_audit::support::entry::Entry,
    project_path: &str,
) -> Option<String> {
    let package = entry
        .npm_package()
        .or_else(|| entry.pypi_package())
        .or_else(|| entry.id().rsplit('/').next())
        .filter(|p| !p.is_empty())?;
    let found = detect_version_from_lockfile(project_path.to_owned(), package.to_owned())
        .await
        .ok()?;
    string_units(&found)
        .map(|v| s16::string(&v))
        .filter(|v| !v.is_empty())
}

async fn work(call: Call) -> Result<Value, String> {
    if is_extraction_attempt(&call.library_id)? {
        return Ok(text_result(&u(EXTRACTION_REFUSAL)));
    }
    let mut version = call.version.clone();
    if version.as_deref().is_none_or(str::is_empty)
        && let (Some(path), Some(entry)) = (
            call.project_path.as_deref().filter(|p| !p.is_empty()),
            resolve_library_entry(&call.library_id),
        )
        && let Some(detected) = locked_version(entry, path).await
    {
        version = Some(detected);
    }
    let target = match resolve_snippet_target(&call.library_id) {
        SnippetResolved::Message(message) => return Ok(text_result(&u(&message))),
        SnippetResolved::Target(target) => target,
    };
    let (store, key) = (SnippetStore::shared(), version.as_deref());
    let cached = if call.refresh {
        None
    } else {
        store
            .query(
                &target.library,
                key,
                &call.topic,
                call.language.as_deref(),
                call.max,
            )
            .await?
            .filter(|found| !found.snippets.is_empty())
    };
    let (snippets, source_url, built_at, from_cache) = match cached {
        Some(found) => (found.snippets, found.source_url, found.built_at, true),
        None => match rebuild(&call, &target, key, &store).await? {
            Rebuilt::Answer(response) => return Ok(response),
            Rebuilt::Ranked {
                snippets,
                source_url,
                built_at,
            } => (snippets, source_url, built_at, false),
        },
    };
    render_snippet_result(&SnippetResult {
        snippets: &snippets_of(&snippets)?,
        library: &target.library,
        display_name: &target.display_name,
        topic: &call.topic,
        version: key,
        language: call.language.as_deref(),
        source_url: &source_url,
        built_at: &built_at,
        from_cache,
    })
}

async fn run(ctx: Arc<TelemetryContext>, args: Value) -> Result<Value, String> {
    ctx.set_resolved(true);
    let call = Call {
        library_id: text(&args, "libraryId").unwrap_or_default(),
        topic: text(&args, "topic").unwrap_or_default(),
        version: text(&args, "version"),
        language: text(&args, "language"),
        max: number(&args, "maxSnippets", 10.0),
        refresh: args
            .get("refresh")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        project_path: text(&args, "projectPath"),
    };
    with_tool_timeout(move || work(call), Ok(text_result(&u(TIMEOUT_TEXT))), None).await
}

/// gt_snippets: the CallToolResult of one call; `args` are the validated arguments.
pub async fn handle(args: &Value) -> Value {
    let args = args.clone();
    finish(with_telemetry("gt_snippets", None, |ctx| run(ctx, args)).await)
}
