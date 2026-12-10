//! src/tools/changelog.ts: the gt_changelog handler.

use gt_core::s16::{self, U, out, u};
use gt_net::cache::doc_cache;
use gt_net::clock::now_ms;
use gt_net::constants::{default_token_limit, swr_stale_ttl_ms};
use gt_net::guard::with_tool_timeout;
use gt_net::json_out::stringify;
use gt_net::telemetry::{TelemetryContext, with_telemetry};
use gt_svc::changelog_sources::{ChangelogResolved, fetch_changelog, resolve_changelog_target};
use gt_svc::hosts::Hosts;
use gt_svc::util::{js_len, trimmed};
use gt_tools_audit::cat;
use gt_tools_audit::support::args::{number, text, text_result};
use gt_tools_docs::support::evidence_render::{EvidenceSource, build_evidence_block};
use gt_tools_docs::support::guard::{EXTRACTION_REFUSAL, is_extraction_attempt, with_notice};
use gt_tools_docs::support::pipeline::{extract, quality, sanitize};
use gt_tools_docs::support::result::finish;
use gt_utils::evidence_gate::check_evidence;
use gt_utils::port::slice_version_band;
use serde_json::{Value, json};
use std::sync::Arc;

/// A remembered miss: each repeat re-ran about 2 s of GitHub and Jina lookups.
const MISS_TTL_MS: f64 = 5.0 * 60_000.0;

/// Returned when the whole pipeline exceeds the tool timeout: an actionable next step beats a hung call.
const TIMEOUT_TEXT: &str =
    "Changelog fetch timed out. Retry, or open the library's GitHub releases page directly.";

/// `version.replace(/^v/, "")`.
fn bare(version: &str) -> &str {
    version.strip_prefix('v').unwrap_or(version)
}

/// The answer of a cache hit: the envelope's text and structuredContent marked `cached`. A remembered miss is never
/// served stale: past its TTL, look again. `None` for anything that is no envelope.
fn cached_result(cached: &str, expires_at: f64) -> Option<Value> {
    let envelope: Value = serde_json::from_str(cached).ok()?;
    let (text, structured) = (
        envelope["text"].as_str()?,
        envelope["structuredContent"].as_object()?,
    );
    if structured.get("found") == Some(&Value::Bool(false)) && now_ms() > expires_at {
        return None;
    }
    let mut structured = structured.clone();
    structured.insert("cached".to_owned(), Value::Bool(true));
    Some(json!({ "content": [{ "type": "text", "text": text }], "structuredContent": structured }))
}

fn refusal() -> Value {
    text_result(&u(EXTRACTION_REFUSAL))
}

async fn changelog(args: Value) -> Result<Value, String> {
    let hosts = Hosts::live();
    let library_id = text(&args, "libraryId").unwrap_or_default();
    let version = text(&args, "version");
    let tokens = number(&args, "tokens", default_token_limit());
    if is_extraction_attempt(&library_id)? {
        return Ok(refusal());
    }
    if let Some(v) = version.as_deref().filter(|v| !v.is_empty())
        && is_extraction_attempt(v)?
    {
        return Ok(refusal());
    }
    let shown = version.as_deref().unwrap_or_default();
    let key = format!(
        "changelog:{library_id}:{shown}:{}",
        gt_core::js::number_to_string(tokens)
    );
    if let Some(hit) = doc_cache().get_revalidating(&key, swr_stale_ttl_ms())
        && let Some(found) = cached_result(&hit.data, hit.expires_at)
    {
        return Ok(found);
    }
    let target = match resolve_changelog_target(hosts, &library_id).await? {
        ChangelogResolved::Target(target) => target,
        ChangelogResolved::Message(message) => return Ok(text_result(&u(&message))),
    };
    let display_name = target.display_name.as_str();
    let found = fetch_changelog(hosts, &target).await;
    let source_url = found.source_url.as_str();
    let version_json = version.as_ref().map_or(Value::Null, |v| json!(v));
    let Some(raw) = found.raw.as_deref().filter(|r| js_len(&trimmed(r)) >= 50) else {
        let place = target.github_url.as_deref().unwrap_or(&target.docs_url);
        let body = with_notice(&u(&format!(
            "No changelog found for **{display_name}**.\n\nCheck the GitHub releases page directly: {place}"
        )))?;
        let structured = json!({ "libraryId": library_id, "displayName": display_name, "version": version_json, "sourceUrl": source_url, "found": false });
        let text_out = out(&body);
        doc_cache().set_ttl(
            &key,
            stringify(&json!({ "text": text_out, "structuredContent": structured })),
            MISS_TTL_MS,
        );
        return Ok(
            json!({ "content": [{ "type": "text", "text": text_out }], "structuredContent": structured }),
        );
    };
    let mut content: U = sanitize(raw)?;
    let wanted = version.as_deref().filter(|v| !v.is_empty());
    // Slice to the requested version band: a first-match scan could anchor on an unrelated mention of the number.
    if let Some(v) = wanted {
        content = u(&slice_version_band(
            s16::string(&content),
            Some(v.to_owned()),
            Some(v.to_owned()),
        )?);
    }
    let topic = wanted.map_or_else(
        || "releases changes".to_owned(),
        |v| format!("release {v} changes"),
    );
    let (text, truncated) = extract(&content, &topic, tokens)?;
    let versions = wanted.map(|v| vec![v.to_owned()]);
    let (score, hints) = quality(&text, &topic, "github-readme", versions)?;
    let evidence_topic = wanted.map_or_else(String::new, |v| format!("v{} release", bare(v)));
    let evidence = check_evidence(&text, &evidence_topic)?;
    let mut head = vec![format!("# {display_name} Changelog")];
    if let Some(v) = wanted {
        head.push(format!("Filtered to: **{v}**"));
    }
    head.push(format!("Source: {source_url}"));
    if truncated {
        head.push(
            "\n> Content truncated \u{2014} use a specific version to narrow results.".to_owned(),
        );
    }
    if wanted.is_some() && score < 0.4 {
        let why = hints.join("; ");
        let why = if why.is_empty() {
            "the fetched changelog may not cover this version."
        } else {
            why.as_str()
        };
        head.push(format!("\n> Quality: Low \u{2014} {why}"));
    }
    let sources = [EvidenceSource {
        url: source_url.to_owned(),
        source_type: Some("changelog".to_owned()),
        fetched_at: None,
    }];
    let block = build_evidence_block(&sources, &evidence_topic, wanted.map(|_| &evidence), false);
    let response = with_notice(&cat!(head.join("\n"), "\n\n", text.as_slice(), block))?;
    let structured = json!({
        "libraryId": library_id, "displayName": display_name, "version": version_json, "sourceUrl": source_url,
        "truncated": truncated, "qualityScore": score, "qualityHints": hints, "content": out(&text),
    });
    let text_out = out(&response);
    doc_cache().set(
        &key,
        stringify(&json!({ "text": text_out, "structuredContent": structured })),
    );
    Ok(
        json!({ "content": [{ "type": "text", "text": text_out }], "structuredContent": structured }),
    )
}

async fn run(ctx: Arc<TelemetryContext>, args: Value) -> Result<Value, String> {
    ctx.set_resolved(true);
    let fallback = Ok(text_result(&u(TIMEOUT_TEXT)));
    with_tool_timeout(move || changelog(args), fallback, None).await
}

/// gt_changelog: the CallToolResult of one call; `args` are the validated arguments.
pub async fn handle(args: &Value) -> Value {
    let args = args.clone();
    finish(with_telemetry("gt_changelog", None, |ctx| run(ctx, args)).await)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MISS: &str = r#"{"text":"none","structuredContent":{"found":false}}"#;

    #[test]
    fn a_remembered_miss_is_served_only_until_it_expires() {
        let fresh = cached_result(MISS, now_ms() + 60_000.0).expect("a fresh miss is served");
        assert_eq!(fresh["structuredContent"]["cached"], true);
        assert!(cached_result(MISS, 0.0).is_none());
        assert!(cached_result("not json", 0.0).is_none());
    }
}
