//! `src/services/telemetry.ts`: request lifecycle tracking for every tool invocation: a request id, the
//! duration, success / error / empty-result counters and one structured log line.

use crate::call_signal::current_call_signal;
use crate::clock::now_ms;
use crate::logger::{LogEntry, log};
use crate::metrics::record_tool_call;
use crate::telemetry_outcomes::{InvocationOutcome, push_outcome};
use serde_json::Value;
use std::fmt::Display;
use std::future::Future;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

pub use crate::guard::generate_request_id;
pub use crate::telemetry_outcomes::{
    InvocationOutcome as Outcome, InvocationSummary, ToolSummary, get_invocation_summary,
    get_recent_outcomes, reset_telemetry,
};

/// The message an aborted call is recorded with.
const ABORT_MESSAGE: &str = "aborted: tool deadline or client cancel";

/// `TelemetryContext`: the handler flips `cache_hit` and `resolved` while it runs.
#[derive(Debug)]
pub struct TelemetryContext {
    pub tool: String,
    pub request_id: String,
    pub start_time: f64,
    pub input_hash: Option<String>,
    cache_hit: AtomicBool,
    resolved: AtomicBool,
}

impl TelemetryContext {
    /// Set by the handler when a request resolves from cache.
    pub fn set_cache_hit(&self, value: bool) {
        self.cache_hit.store(value, Ordering::SeqCst);
    }

    /// Set by the handler when content was delivered to the user.
    pub fn set_resolved(&self, value: bool) {
        self.resolved.store(value, Ordering::SeqCst);
    }

    pub fn cache_hit(&self) -> bool {
        self.cache_hit.load(Ordering::SeqCst)
    }

    pub fn resolved(&self) -> bool {
        self.resolved.load(Ordering::SeqCst)
    }
}

/// `TelemetryResult`.
#[derive(Debug, Clone, PartialEq)]
pub struct TelemetryResult {
    pub duration_ms: f64,
    pub success: bool,
    pub cache_hit: bool,
    pub resolved: bool,
    pub error: Option<String>,
}

/// `startCall`: pair with exactly one `end_call_*`; `with_telemetry` does both.
pub fn start_call(tool: &str, input_hash: Option<&str>) -> TelemetryContext {
    let ctx = start_at(tool, input_hash, now_ms());
    log(start_entry(&ctx));
    ctx
}

pub(crate) fn start_at(tool: &str, input_hash: Option<&str>, now: f64) -> TelemetryContext {
    TelemetryContext {
        tool: tool.to_string(),
        request_id: generate_request_id(),
        start_time: now,
        input_hash: input_hash.map(str::to_string),
        cache_hit: AtomicBool::new(false),
        resolved: AtomicBool::new(false),
    }
}

/// The `tool.start` debug entry.
pub(crate) fn start_entry(ctx: &TelemetryContext) -> LogEntry {
    LogEntry::debug("tool.start")
        .field("tool", ctx.tool.as_str())
        .field("requestId", ctx.request_id.as_str())
}

/// The log entry `finish` writes.
pub(crate) fn finish_entry(
    ctx: &TelemetryContext,
    success: bool,
    duration_ms: f64,
    error: Option<&str>,
) -> LogEntry {
    let base = if success {
        LogEntry::info("tool.end")
    } else {
        LogEntry::error("tool.error")
    };
    let entry = base
        .field("tool", ctx.tool.as_str())
        .field("requestId", ctx.request_id.as_str())
        .field("durationMs", gt_core::js::number(duration_ms))
        .field("cacheHit", ctx.cache_hit())
        .field("resolved", ctx.resolved());
    match error {
        Some(message) => entry.field("error", Value::from(message)),
        None => entry,
    }
}

pub(crate) fn finish_at(
    ctx: &TelemetryContext,
    success: bool,
    error: Option<String>,
    now: f64,
) -> TelemetryResult {
    let duration_ms = now - ctx.start_time;
    let (cache_hit, resolved) = (ctx.cache_hit(), ctx.resolved());
    record_tool_call(&ctx.tool, duration_ms, cache_hit, !success, resolved);
    push_outcome(InvocationOutcome {
        tool: ctx.tool.clone(),
        request_id: ctx.request_id.clone(),
        ts: now,
        duration_ms,
        success,
        cache_hit,
        resolved,
        error: error.clone(),
    });
    log(finish_entry(ctx, success, duration_ms, error.as_deref()));
    TelemetryResult {
        duration_ms,
        success,
        cache_hit,
        resolved,
        error,
    }
}

pub fn end_call_success(ctx: &TelemetryContext) -> TelemetryResult {
    finish_at(ctx, true, None, now_ms())
}

pub fn end_call_error(ctx: &TelemetryContext, error: &dyn Display) -> TelemetryResult {
    finish_at(ctx, false, Some(error.to_string()), now_ms())
}

/// `withTelemetry`: the handler gets the context; its error is recorded and handed back. When the call
/// signal aborts first (deadline or client cancel) the abort is recorded at once and the handler's own
/// later result is ignored, but the handler is not stopped and its result is still returned.
pub async fn with_telemetry<T, E, F, Fut>(
    tool: &str,
    input_hash: Option<&str>,
    handler: F,
) -> Result<T, E>
where
    E: Display,
    F: FnOnce(Arc<TelemetryContext>) -> Fut,
    Fut: Future<Output = Result<T, E>>,
{
    let ctx = Arc::new(start_call(tool, input_hash));
    let ended = AtomicBool::new(false);
    let end = |success: bool, error: Option<String>| {
        if !ended.swap(true, Ordering::SeqCst) {
            finish_at(&ctx, success, error, now_ms());
        }
    };
    // An abort that happened before the call started never fires the listener.
    let signal = current_call_signal().filter(|s| !s.is_aborted());
    let handler_future = handler(Arc::clone(&ctx));
    tokio::pin!(handler_future);
    let result = match &signal {
        Some(signal) => {
            tokio::select! {
                result = &mut handler_future => result,
                _ = signal.aborted() => {
                    end(false, Some(ABORT_MESSAGE.to_string()));
                    handler_future.await
                }
            }
        }
        None => handler_future.await,
    };
    match &result {
        Ok(_) => end(true, None),
        Err(err) => end(false, Some(err.to_string())),
    }
    result
}
