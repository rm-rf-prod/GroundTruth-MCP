//! Port of `src/server/register-tools.ts` guardToolHandler: the tool deadline, client cancellation and the
//! structuredContent policy around every tool call.

use std::time::Duration;

use gt_net::call_signal::{CallSignal, run_with_call_signal};
use gt_net::error::AbortReason;
use serde_json::{Value, json};

use crate::host::{Host, ToolContext};

/// Claude Code shows the model only structuredContent when a result carries it, so prose tools answer in text.
const STRUCTURED_TOOLS: [&str; 3] = ["gt_resolve_library", "gt_batch_resolve", "gt_dispatch"];

/// These bound their own network phase; a second deadline here could discard their partial results.
const SELF_TIMED_TOOLS: [&str; 9] = [
    "gt_audit",
    "gt_auto_scan",
    "gt_batch_resolve",
    "gt_changelog",
    "gt_compare",
    "gt_compat",
    "gt_examples",
    "gt_migration",
    "gt_snippets",
];

pub fn default_deadline_ms(name: &str) -> Option<f64> {
    (!SELF_TIMED_TOOLS.contains(&name)).then(gt_net::constants::tool_timeout_ms)
}

fn stopped(name: &str, cancelled: bool, deadline_ms: Option<f64>) -> Value {
    let why = if cancelled {
        "was cancelled by the client".to_string()
    } else {
        format!("exceeded GT_TOOL_TIMEOUT_MS ({} ms)", gt_core::js::number_to_string(deadline_ms.unwrap_or(0.0)))
    };
    json!({
        "content": [{"type": "text", "text": format!("{name} {why}. No answer was produced. Retry with a narrower topic, or pass a direct docs URL to gt_get_docs.")}],
        "isError": true,
    })
}

/// Bound one tool call by `deadline_ms` and by `client` (the request's own cancellation signal).
pub async fn guard_tool_call(host: &dyn Host, name: &str, args: Value, client: &CallSignal, deadline_ms: Option<f64>) -> Value {
    let deadline = CallSignal::new();
    let timer = deadline_ms.map(|ms| {
        let d = deadline.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_secs_f64((ms / 1000.0).max(0.0))).await;
            d.abort_with(AbortReason::default());
        })
    });
    let signal = CallSignal::any(&[client.clone(), deadline]);
    let ctx = ToolContext { signal: signal.clone() };
    let finished = tokio::select! {
        r = run_with_call_signal(signal.clone(), host.call_tool(name, args, ctx)) => Some(r),
        _ = signal.aborted() => None,
    };
    if let Some(t) = timer {
        t.abort();
    }
    let Some(mut result) = finished else {
        return stopped(name, client.is_aborted(), deadline_ms);
    };
    if !STRUCTURED_TOOLS.contains(&name)
        && let Some(map) = result.as_object_mut()
    {
        map.remove("structuredContent");
    }
    result
}
