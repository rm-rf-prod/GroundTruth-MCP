//! src/tools/migration.ts: the gt_migration handler.

use crate::migration_target::{gather, resolve};
use gt_core::s16::{out, u};
use gt_net::constants::default_token_limit;
use gt_net::guard::with_tool_timeout;
use gt_net::telemetry::{TelemetryContext, with_telemetry};
use gt_svc::hosts::Hosts;
use gt_tools_audit::cat;
use gt_tools_audit::support::args::{number, text, text_result};
use gt_tools_docs::support::evidence_render::{EvidenceSource, build_evidence_block};
use gt_tools_docs::support::guard::{EXTRACTION_REFUSAL, is_extraction_attempt, with_notice};
use gt_tools_docs::support::pipeline::{extract, quality, sanitize};
use gt_tools_docs::support::result::finish;
use gt_utils::evidence_gate::check_evidence;
use gt_utils::port::slice_version_band;
use serde_json::{Map, Value, json};
use std::sync::Arc;

/// Returned when the whole pipeline exceeds the tool timeout: an actionable next step beats a hung call.
const TIMEOUT_TEXT: &str = "Migration lookup timed out. Retry with explicit fromVersion/toVersion, or call gt_changelog instead.";

/// `version.replace(/^v/, "")`.
fn bare(version: &str) -> &str {
    version.strip_prefix('v').unwrap_or(version)
}

/// JS truthiness of an optional string argument.
pub(crate) fn given(version: &Option<String>) -> Option<&str> {
    version.as_deref().filter(|v| !v.is_empty())
}

async fn migration(args: Value) -> Result<Value, String> {
    let hosts = Hosts::live();
    let library_id = text(&args, "libraryId").unwrap_or_default();
    let (from, to) = (text(&args, "fromVersion"), text(&args, "toVersion"));
    let tokens = number(&args, "tokens", default_token_limit());
    if is_extraction_attempt(&library_id)? {
        return Ok(text_result(&u(EXTRACTION_REFUSAL)));
    }
    let Some(target) = resolve(hosts, &library_id).await? else {
        let message = format!(
            "Could not resolve \"{library_id}\". Try gt_resolve_library first to find the correct ID."
        );
        return Ok(text_result(&u(&message)));
    };
    let display_name = target.display_name.as_str();
    let topic = ["migration", "upgrade", "breaking changes"]
        .map(str::to_owned)
        .into_iter()
        .chain(given(&from).map(|v| format!("v{}", bare(v))))
        .chain(given(&to).map(|v| format!("v{}", bare(v))))
        .collect::<Vec<_>>()
        .join(" ");
    let sections = gather(hosts, &target, &from, &to).await?;
    if sections.is_empty() {
        let message = format!(
            "No migration guides found for \"{display_name}\". Try gt_changelog for release notes, or gt_get_docs with topic \"migration\"."
        );
        return Ok(text_result(&u(&message)));
    }
    let combined = sections
        .iter()
        .map(|s| format!("## {}\n\n{}", s.source, s.content))
        .collect::<Vec<_>>()
        .join("\n\n---\n\n");
    // Slice to the requested version band BEFORE ranking: ancient sections never reach the BM25 pass.
    let banded = if given(&from).is_some() || given(&to).is_some() {
        slice_version_band(combined, from.clone(), to.clone())?
    } else {
        combined
    };
    let (text, truncated) = extract(&sanitize(&banded)?, &topic, tokens)?;
    let versions: Vec<String> = [&from, &to]
        .into_iter()
        .filter_map(|v| given(v).map(str::to_owned))
        .collect();
    let (score, hints) = quality(&text, &topic, "github-readme", Some(versions))?;
    let evidence = check_evidence(&text, &topic)?;
    let mut head = vec![format!("# {display_name} \u{2014} Migration Guide")];
    if given(&from).is_some() || given(&to).is_some() {
        let from_part = given(&from).map_or_else(String::new, |v| format!("From: v{}", bare(v)));
        let to_part = given(&to).map_or_else(String::new, |v| format!(" To: v{}", bare(v)));
        head.push(format!("> {from_part}{to_part}"));
    }
    let sources: Vec<&str> = sections.iter().map(|s| s.source.as_str()).collect();
    head.push(format!("> Sources: {}", sources.join(", ")));
    if truncated && !(given(&from).is_some() && given(&to).is_some()) {
        head.push("> Note: More matching sections were truncated; specify fromVersion/toVersion to narrow the range.".to_owned());
    }
    if score < 0.4 {
        let why = hints.join("; ");
        let why = if why.is_empty() {
            "verify against the official upgrade guide."
        } else {
            why.as_str()
        };
        head.push(format!("> Quality: Low \u{2014} {why}"));
    }
    let evidence_sources: Vec<EvidenceSource> = sections
        .iter()
        .map(|s| EvidenceSource {
            url: s.source.clone(),
            source_type: None,
            fetched_at: None,
        })
        .collect();
    let block = build_evidence_block(&evidence_sources, &topic, Some(&evidence), false);
    let body = with_notice(&cat!(
        head.join("\n"),
        "\n\n---\n\n",
        text.as_slice(),
        block
    ))?;
    let verdict = if evidence.ok {
        "strong"
    } else if evidence.match_ratio > 0.0 {
        "weak"
    } else {
        "miss"
    };
    let mut structured = Map::new();
    structured.insert("libraryId".to_owned(), json!(target.resolved_id));
    structured.insert("displayName".to_owned(), json!(display_name));
    for (key, version) in [("fromVersion", &from), ("toVersion", &to)] {
        if let Some(version) = version {
            structured.insert(key.to_owned(), json!(version));
        }
    }
    structured.insert("sources".to_owned(), json!(sources));
    structured.insert("truncated".to_owned(), json!(truncated));
    structured.insert("qualityScore".to_owned(), json!(score));
    structured.insert("qualityHints".to_owned(), json!(hints));
    structured.insert(
        "evidence".to_owned(),
        json!({ "ok": evidence.ok, "matchRatio": evidence.match_ratio, "occurrences": evidence.occurrences, "verdict": verdict }),
    );
    structured.insert("content".to_owned(), out(&text));
    Ok(json!({
        "content": [{ "type": "text", "text": out(&body) }],
        "structuredContent": structured,
    }))
}

async fn run(ctx: Arc<TelemetryContext>, args: Value) -> Result<Value, String> {
    ctx.set_resolved(true);
    let fallback = Ok(text_result(&u(TIMEOUT_TEXT)));
    with_tool_timeout(move || migration(args), fallback, None).await
}

/// gt_migration: the CallToolResult of one call; `args` are the validated arguments.
pub async fn handle(args: &Value) -> Value {
    let args = args.clone();
    finish(with_telemetry("gt_migration", None, |ctx| run(ctx, args)).await)
}
