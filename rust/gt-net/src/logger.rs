//! `src/utils/logger.ts`: one line per entry on stderr, filtered by GT_LOG_LEVEL, in text or JSON
//! (GT_LOG_FORMAT). The text format is what the recorded app cases show.

use crate::config::{LogFormat, LogLevel, config};
use crate::json_out::stringify;
use gt_core::js::number_to_string;
use serde_json::{Map, Value};
use std::io::Write;

/// A log entry: level, message and fields in the order the original builds its object.
#[derive(Debug, Clone, PartialEq)]
pub struct LogEntry {
    pub level: LogLevel,
    pub msg: String,
    pub fields: Vec<(String, Value)>,
}

impl LogEntry {
    pub fn new(level: LogLevel, msg: &str) -> Self {
        LogEntry {
            level,
            msg: msg.to_string(),
            fields: Vec::new(),
        }
    }

    pub fn debug(msg: &str) -> Self {
        LogEntry::new(LogLevel::Debug, msg)
    }

    pub fn info(msg: &str) -> Self {
        LogEntry::new(LogLevel::Info, msg)
    }

    pub fn warn(msg: &str) -> Self {
        LogEntry::new(LogLevel::Warn, msg)
    }

    pub fn error(msg: &str) -> Self {
        LogEntry::new(LogLevel::Error, msg)
    }

    /// Appends a field; `tool`, `requestId`, `durationMs` and `cacheHit` get their own place in the text format.
    pub fn field(mut self, key: &str, value: impl Into<Value>) -> Self {
        self.fields.push((key.to_string(), value.into()));
        self
    }
}

/// The level filter and format a line is rendered with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LogSettings {
    pub level: LogLevel,
    pub format: LogFormat,
}

fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}

fn js_string(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Number(n) => number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::Array(items) => items.iter().map(js_string).collect::<Vec<_>>().join(","),
        Value::Object(_) => "[object Object]".to_string(),
        other => stringify(other),
    }
}

/// Collapses CR/LF runs so an untrusted string cannot forge extra log lines.
fn one_line(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_break = false;
    for c in s.chars() {
        if c == '\r' || c == '\n' {
            if !in_break {
                out.push(' ');
            }
            in_break = true;
        } else {
            out.push(c);
            in_break = false;
        }
    }
    out
}

const KNOWN: [&str; 6] = [
    "level",
    "msg",
    "tool",
    "requestId",
    "durationMs",
    "cacheHit",
];

fn text_line(entry: &LogEntry) -> String {
    let get = |key: &str| {
        entry
            .fields
            .iter()
            .rev()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
    };
    let mut parts = vec![format!("[{}] {}", entry.level.name(), one_line(&entry.msg))];
    if let Some(tool) = get("tool").filter(|v| truthy(v)) {
        parts.push(format!("tool={}", one_line(&js_string(tool))));
    }
    if let Some(id) = get("requestId").filter(|v| truthy(v)) {
        parts.push(format!("req={}", one_line(&js_string(id))));
    }
    if let Some(ms) = get("durationMs") {
        parts.push(format!("{}ms", js_string(ms)));
    }
    if let Some(hit) = get("cacheHit") {
        parts.push(
            if truthy(hit) {
                "cache=hit"
            } else {
                "cache=miss"
            }
            .to_string(),
        );
    }
    for (key, value) in entry
        .fields
        .iter()
        .filter(|(k, _)| !KNOWN.contains(&k.as_str()))
    {
        let text = match value {
            Value::String(s) => s.clone(),
            other => stringify(other),
        };
        parts.push(format!("{key}={}", one_line(&text)));
    }
    parts.join(" ")
}

fn json_line(entry: &LogEntry, ts: &str) -> String {
    let mut map = Map::new();
    map.insert("ts".into(), Value::String(ts.to_string()));
    map.insert(
        "level".into(),
        Value::String(entry.level.name().to_string()),
    );
    map.insert("msg".into(), Value::String(entry.msg.clone()));
    for (key, value) in &entry.fields {
        map.insert(key.clone(), value.clone());
    }
    stringify(&Value::Object(map))
}

/// The line `log` writes for `entry` (None when the level filters it out). `ts` is the ISO time of
/// the JSON format.
pub fn render(entry: &LogEntry, settings: LogSettings, ts: &str) -> Option<String> {
    if entry.level < settings.level {
        return None;
    }
    Some(match settings.format {
        LogFormat::Json => json_line(entry, ts),
        LogFormat::Text => text_line(entry),
    })
}

/// `new Date().toISOString()`.
pub fn iso_now() -> String {
    jiff::Timestamp::now()
        .strftime("%Y-%m-%dT%H:%M:%S%.3fZ")
        .to_string()
}

/// `log(entry)`: one line on stderr.
pub fn log(entry: LogEntry) {
    let cfg = config();
    let settings = LogSettings {
        level: cfg.log_level,
        format: cfg.log_format,
    };
    #[cfg(feature = "test-support")]
    crate::logger_capture::record(&entry);
    if let Some(line) = render(&entry, settings, &iso_now()) {
        let _ = writeln!(std::io::stderr().lock(), "{line}");
    }
}
