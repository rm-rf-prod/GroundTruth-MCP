//! src/tools/best-practices.ts: the gt_best_practices handler.

use gt_core::s16::{self, U, u};
use gt_net::constants::default_token_limit;
use gt_net::telemetry::{TelemetryContext, with_telemetry};
use gt_svc::best_practices::escalate::{EscalationInput, escalate_weak_evidence};
use gt_svc::best_practices::fetch::fetch_best_practices_content;
use gt_svc::best_practices::target::resolve_best_practices_target;
use gt_svc::hosts::Hosts;
use gt_tools_audit::support::args::{number, text, text_result};
use gt_tools_docs::best_practices_report::{ReportInput, render_best_practices};
use gt_tools_docs::support::evidence_render::EvidenceSource;
use gt_tools_docs::support::guard::{EXTRACTION_REFUSAL, is_extraction_attempt};
use gt_tools_docs::support::result::finish;
use serde_json::Value;
use std::sync::Arc;

const UNRESOLVED_HELP: &str = "**What to try next:**\n- Run gt_resolve_library to find the correct library ID\n- Try gt_search with a freeform query (e.g. 'React performance best practices')\n- Use the npm/PyPI package name or a direct docs URL";

/// `version ? \`${topic ? \`${topic} \` : ""}v${version.replace(/^v/, "")}\`.trim() : topic`.
fn effective_topic(topic: &str, version: Option<&str>) -> String {
    let Some(version) = version.filter(|v| !v.is_empty()) else {
        return topic.to_owned();
    };
    let prefix = if topic.is_empty() {
        String::new()
    } else {
        format!("{topic} ")
    };
    let joined = format!("{prefix}v{}", version.strip_prefix('v').unwrap_or(version));
    s16::string(s16::trim(&u(&joined)))
}

fn source(url: &str, source_type: Option<&str>) -> EvidenceSource {
    EvidenceSource {
        url: url.to_owned(),
        source_type: source_type.map(str::to_owned),
        fetched_at: None,
    }
}

async fn run(ctx: Arc<TelemetryContext>, args: Value) -> Result<Value, String> {
    let library_id = text(&args, "libraryId").unwrap_or_default();
    let topic = text(&args, "topic").unwrap_or_default();
    let version = text(&args, "version");
    let tokens = number(&args, "tokens", default_token_limit());
    // Guard only the resolution identifier: the topic is a content filter, not a registry key.
    if is_extraction_attempt(&library_id)? {
        ctx.set_resolved(true);
        return Ok(text_result(&u(EXTRACTION_REFUSAL)));
    }
    let hosts = Hosts::live();
    let Some(target) = resolve_best_practices_target(hosts, &library_id).await? else {
        ctx.set_resolved(false);
        return Ok(text_result(&u(&format!(
            "Could not resolve \"{library_id}\".\n\n{UNRESOLVED_HELP}"
        ))));
    };
    let effective = effective_topic(&topic, version.as_deref());
    let fetched = fetch_best_practices_content(hosts, &target.request(&effective, tokens)).await?;
    let mut sources_tried = vec![source(&fetched.source_url, None)];
    sources_tried.extend(fetched.extra_sources.iter().map(|url| source(url, None)));
    let escalation = escalate_weak_evidence(EscalationInput {
        text: fetched.text,
        source_url: fetched.source_url,
        truncated: fetched.truncated,
        source_type: fetched.source_type,
        topic: &effective,
        docs_url: &target.docs_url,
        tokens,
        url_patterns: target.url_patterns.as_deref(),
    })
    .await?;
    if let Some((url, source_type)) = &escalation.extra_source {
        sources_tried.push(source(url, Some(source_type)));
    }
    let missed = !effective.is_empty() && escalation.evidence.match_ratio == 0.0;
    ctx.set_resolved(!missed && escalation.text.len() > 200);
    let text: U = escalation.text;
    render_best_practices(&ReportInput {
        display_name: target.display_name,
        resolved_id: target.resolved_id,
        topic: effective,
        text,
        source_url: escalation.source_url,
        truncated: escalation.truncated,
        source_type: escalation.source_type,
        evidence: escalation.evidence,
        escalated: escalation.escalated,
        sources_tried,
    })
}

/// gt_best_practices: the CallToolResult of one call; `args` are the validated arguments.
pub async fn handle(args: &Value) -> Value {
    let args = args.clone();
    finish(with_telemetry("gt_best_practices", None, |ctx| run(ctx, args)).await)
}
