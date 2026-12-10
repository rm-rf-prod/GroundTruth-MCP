//! The catch arm of `tryFetchText`.

use crate::call_signal::current_call_signal;
use crate::circuit_breaker::record_failure;
use crate::logger::{LogEntry, log};

/// What the catch arm decides.
pub(super) enum Stop {
    /// The tool call was cancelled: that says nothing about the domain's health, the fetch ends quietly.
    Return,
    /// A deadline passed: retrying burns another slot and timeout window for nothing.
    Break,
    Retry,
}

pub(super) fn failed(
    domain: &str,
    err: &crate::error::FetchError,
    url: &str,
    attempt: u32,
    last_error: &mut Option<String>,
) -> Stop {
    if current_call_signal().is_some_and(|s| s.is_aborted()) {
        return Stop::Return;
    }
    record_failure(domain);
    let message = err.message().to_string();
    log(LogEntry::debug("tryFetch.exception")
        .field("url", url)
        .field("error", message.as_str())
        .field("attempt", attempt));
    *last_error = Some(message);
    if err.is_abort_error() {
        Stop::Break
    } else {
        Stop::Retry
    }
}
