//! src/tools/compat.ts: the gt_compat handler.

use gt_core::rx::{Rx, fixed};
use gt_core::s16::{U, out, u};
use gt_net::cache::doc_cache;
use gt_net::constants::default_token_limit;
use gt_net::guard::with_tool_timeout;
use gt_net::json_out::stringify;
use gt_net::telemetry::{TelemetryContext, with_telemetry};
use gt_svc::compat_sources::{
    CompatSection, fetch_bcd_section, fetch_caniuse, fetch_mdn_search_page, fetch_rendered_mdn,
    resolve_mdn_candidates,
};
use gt_svc::hosts::Hosts;
use gt_svc::util::{lower, truthy};
use gt_tools_audit::cat;
use gt_tools_audit::support::args::{number, text, text_result};
use gt_tools_audit::support::js_text::encode_uri_component;
use gt_tools_audit::support::text::join;
use gt_tools_docs::support::evidence_render::{EvidenceSource, build_evidence_block};
use gt_tools_docs::support::guard::with_notice;
use gt_tools_docs::support::result::finish;
use gt_utils::evidence_gate::check_evidence;
use serde_json::{Value, json};
use std::sync::{Arc, LazyLock};

/// Returned when the whole pipeline exceeds the tool timeout: an actionable next step beats a hung call.
const TIMEOUT_TEXT: &str = "Compatibility lookup timed out. Retry with a narrower feature name, or check the MDN page directly.";

static CSS_OR_BROWSER: LazyLock<Rx> = LazyLock::new(|| {
    fixed(
        r"css|html|browser|webkit|layout|paint|grid|flex|animation|transition",
        "i",
    )
});

/// What a cache hit answers: the envelope's text and structuredContent, or the entry itself when it is no envelope.
fn cached_result(cached: &str) -> Value {
    if let Ok(envelope) = serde_json::from_str::<Value>(cached)
        && let Some(text) = envelope["text"].as_str()
    {
        let mut result = json!({ "content": [{ "type": "text", "text": text }] });
        if truthy(&envelope["structuredContent"]) {
            result["structuredContent"] = envelope["structuredContent"].clone();
        }
        return result;
    }
    json!({ "content": [{ "type": "text", "text": cached }] })
}

fn no_evidence(feature: &str, environments: &[String]) -> Result<Value, String> {
    let encoded = encode_uri_component(feature);
    let lines = [
        format!("# {feature} \u{2014} no compatibility evidence found"),
        String::new(),
        format!("No MDN document or caniuse entry with verifiable data for \"{feature}\" could be fetched. Rather than guess, check directly:"),
        format!("- https://developer.mozilla.org/en-US/search?q={encoded}"),
        format!("- https://caniuse.com/?search={encoded}"),
        String::new(),
        "Tip: use the exact feature name (e.g. 'container queries', 'Array.prototype.at') \u{2014} marketing names often miss.".to_owned(),
    ];
    let notice = with_notice(&u(&lines.join("\n")))?;
    Ok(json!({
        "content": [{ "type": "text", "text": out(&notice) }],
        "structuredContent": { "feature": feature, "environments": environments, "sources": [], "evidence": { "ok": false, "verdict": "miss" } },
    }))
}

async fn compat(args: Value) -> Result<Value, String> {
    let hosts = Hosts::live();
    let feature = text(&args, "feature").unwrap_or_default();
    let environments: Option<Vec<String>> = args["environments"].as_array().map(|list| {
        list.iter()
            .filter_map(|e| e.as_str().map(str::to_owned))
            .collect()
    });
    let tokens = number(&args, "tokens", default_token_limit());
    let env_filter = environments.as_ref().map_or_else(String::new, |list| {
        list.iter().map(|e| lower(e)).collect::<Vec<_>>().join(", ")
    });
    let key = format!(
        "compat:{feature}:{env_filter}:{}",
        gt_core::js::number_to_string(tokens)
    );
    if let Some(cached) = doc_cache().get(&key) {
        return Ok(cached_result(&cached));
    }
    let shown_environments = environments.clone().unwrap_or_default();
    let topic = if env_filter.is_empty() {
        format!("{feature} browser support compatibility")
    } else {
        format!("{feature} {env_filter} compatibility")
    };
    let (mut sections, mut weak): (Vec<CompatSection>, bool) = (Vec::new(), false);
    let candidates = resolve_mdn_candidates(hosts, &feature).await;
    let bcd = fetch_bcd_section(hosts, &candidates, &feature, environments.as_deref()).await?;
    let is_bcd = bcd.is_some();
    sections.extend(bcd);
    if !is_bcd {
        sections.extend(
            fetch_rendered_mdn(&candidates, &feature, &topic, (tokens * 0.6).floor()).await?,
        );
    }
    if !is_bcd && (sections.is_empty() || CSS_OR_BROWSER.test(&u(&feature))) {
        sections.extend(fetch_caniuse(&feature, (tokens * 0.4).floor()).await?);
    }
    if sections.is_empty()
        && let Some(page) =
            fetch_mdn_search_page(hosts, &feature, &topic, (tokens * 0.4).floor()).await?
    {
        weak = true;
        sections.push(page);
    }
    if sections.is_empty() {
        return no_evidence(&feature, &shown_environments);
    }
    let texts: Vec<U> = sections.iter().map(|s| s.text.clone()).collect();
    let check = check_evidence(&join(&texts, "\n\n"), &feature)?;
    let mut head = vec![format!("# Browser Compatibility: {feature}")];
    if !env_filter.is_empty() {
        head.push(format!("Focused on: {env_filter}"));
    }
    if weak {
        head.push(
            "> Evidence: Weak \u{2014} only search results matched; verify in the linked pages."
                .to_owned(),
        );
    }
    let sources: Vec<EvidenceSource> = sections
        .iter()
        .map(|s| EvidenceSource {
            url: s.url.clone(),
            source_type: Some(s.source_type.clone()),
            fetched_at: None,
        })
        .collect();
    let block = build_evidence_block(&sources, &feature, Some(&check), false);
    let body = cat!(head.join("\n"), "\n\n", join(&texts, "\n\n---\n\n"), block);
    let response = with_notice(&body)?;
    let verdict = if is_bcd || (check.ok && !weak) {
        "strong"
    } else {
        "weak"
    };
    let structured = json!({
        "feature": feature,
        "environments": shown_environments,
        "sources": sections.iter().map(|s| s.url.as_str()).collect::<Vec<_>>(),
        "evidence": {
            "ok": is_bcd || (check.ok && !weak),
            "matchRatio": check.match_ratio,
            "occurrences": check.occurrences,
            "verdict": verdict,
        },
    });
    let text_out = out(&response);
    // The envelope keeps evidence.ok available on cache hits.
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
    with_tool_timeout(move || compat(args), fallback, None).await
}

/// gt_compat: the CallToolResult of one call; `args` are the validated arguments.
pub async fn handle(args: &Value) -> Value {
    let args = args.clone();
    finish(with_telemetry("gt_compat", None, |ctx| run(ctx, args)).await)
}
