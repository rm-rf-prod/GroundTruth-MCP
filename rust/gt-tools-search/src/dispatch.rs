//! src/tools/dispatch.ts: the gt_dispatch handler, the safety net that routes a raw request to the gt_* tool for it.

use crate::support::pretty::pretty;
use gt_core::s16::{U, out, u};
use gt_net::jsfmt::to_fixed;
use gt_net::telemetry::{TelemetryContext, with_telemetry};
use gt_sources::{routing_fallback, routing_rationale};
use gt_svc::intent_router::detect_intent;
use gt_tools_audit::cat;
use gt_tools_audit::support::args::text;
use gt_tools_audit::support::text::join;
use gt_tools_docs::support::guard::with_notice;
use gt_tools_docs::support::result::finish;
use gt_utils::port::path_guard::safeguard_path;
use serde_json::{Value, json};
use std::sync::Arc;

/// `query.replace(/[\\"]/g, "\\$&")`: a backslash before every backslash and quote.
pub(crate) fn escaped(query: &str) -> String {
    let mut out = String::with_capacity(query.len());
    for c in query.chars() {
        if c == '\\' || c == '"' {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

fn working_dir() -> String {
    std::env::current_dir()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn lines_of(tool: &str, args: &Value, reason: &str, confidence: f64, query: &str) -> Vec<U> {
    let recommended = pretty(&json!({ "tool": tool, "args": args }));
    let rationale = routing_rationale(tool).unwrap_or_else(routing_fallback);
    vec![
        cat!("# Dispatch \u{2014} routed to `", tool, "`"),
        U::new(),
        cat!(
            "> Confidence: **",
            to_fixed(confidence * 100.0, 0),
            "%**  \u{2022}  Reason: ",
            reason
        ),
        U::new(),
        u("## Recommended call"),
        u("```json"),
        cat!(recommended),
        u("```"),
        U::new(),
        u("## Why this routing?"),
        cat!(rationale),
        U::new(),
        u("## Next step"),
        cat!(
            "Invoke the recommended tool with the args above. The arguments are checked against the target tool's required fields. If the routing looks wrong, fall back to `gt_search({ query: \"",
            escaped(query),
            "\" })` \u{2014} it never fails to return *something* useful."
        ),
    ]
}

async fn run(ctx: Arc<TelemetryContext>, args: Value) -> Result<Value, String> {
    let query = text(&args, "query").unwrap_or_default();
    let project_path = text(&args, "projectPath");
    let mut intent = detect_intent(&query, project_path.as_deref());
    if matches!(intent.tool.as_str(), "gt_auto_scan" | "gt_audit") {
        let given = intent
            .args
            .get("projectPath")
            .and_then(Value::as_str)
            .map(str::to_owned);
        let target = given
            .or_else(|| project_path.clone())
            .unwrap_or_else(working_dir);
        // A refused path stays as the router wrote it: the target tool validates it again.
        if let Ok(resolved) = safeguard_path(&target) {
            intent
                .args
                .insert("projectPath".to_owned(), json!(resolved));
        }
    }
    let lines = lines_of(
        &intent.tool,
        &Value::Object(intent.args.clone()),
        &intent.reason,
        intent.confidence,
        &query,
    );
    let rendered = with_notice(&join(&lines, "\n"))?;
    ctx.set_resolved(true);
    Ok(json!({
        "content": [{ "type": "text", "text": out(&rendered) }],
        "structuredContent": intent.to_value(),
    }))
}

/// gt_dispatch: the CallToolResult of one call; `args` are the validated arguments.
pub async fn handle(args: &Value) -> Value {
    let args = args.clone();
    finish(with_telemetry("gt_dispatch", None, |ctx| run(ctx, args)).await)
}
