//! Collects the entries `log` receives, for tests of the callers (`test-support` only).

use crate::logger::LogEntry;
use std::sync::{Mutex, PoisonError};

static CAPTURED: Mutex<Vec<LogEntry>> = Mutex::new(Vec::new());

pub(crate) fn record(entry: &LogEntry) {
    CAPTURED
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(entry.clone());
}

/// Every entry logged so far in this process whose `url` or `error` text mentions `needle`, in order.
pub fn captured(needle: &str) -> Vec<LogEntry> {
    let all = CAPTURED.lock().unwrap_or_else(PoisonError::into_inner);
    all.iter()
        .filter(|e| {
            e.fields
                .iter()
                .any(|(_, v)| v.as_str().is_some_and(|s| s.contains(needle)))
        })
        .cloned()
        .collect()
}

/// `captured`, rendered as the text format prints them.
pub fn captured_lines(needle: &str) -> Vec<String> {
    let settings = crate::logger::LogSettings {
        level: crate::config::LogLevel::Debug,
        format: crate::config::LogFormat::Text,
    };
    captured(needle)
        .iter()
        .filter_map(|e| crate::logger::render(e, settings, ""))
        .collect()
}
