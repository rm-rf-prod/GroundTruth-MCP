//! The 2026-07-28 per-request `_meta` envelope: claim detection and the validation messages.

use serde_json::{Map, Value};

use crate::zod::received;

pub const VERSION_KEY: &str = "io.modelcontextprotocol/protocolVersion";
pub const CAPABILITIES_KEY: &str = "io.modelcontextprotocol/clientCapabilities";
pub const INFO_KEY: &str = "io.modelcontextprotocol/clientInfo";
pub const LOG_LEVEL_KEY: &str = "io.modelcontextprotocol/logLevel";
pub const MODERN_REVISION: &str = "2026-07-28";

const LOG_LEVELS: [&str; 8] = ["debug", "info", "notice", "warning", "error", "critical", "alert", "emergency"];

pub fn meta_of(params: Option<&Value>) -> Option<&Map<String, Value>> {
    params?.get("_meta")?.as_object()
}

/// The reserved version key is present: the message claims the modern envelope.
pub fn has_claim(params: Option<&Value>) -> bool {
    meta_of(params).is_some_and(|m| m.contains_key(VERSION_KEY))
}

pub fn claim_version(params: Option<&Value>) -> Option<&str> {
    meta_of(params)?.get(VERSION_KEY)?.as_str()
}

pub struct Issue {
    pub key: &'static str,
    pub message: String,
    pub missing: bool,
}

fn expect(meta: &Map<String, Value>, key: &'static str, kind: &str, required: bool, out: &mut Vec<Issue>) {
    let v = meta.get(key);
    let good = match kind {
        "string" => v.is_some_and(Value::is_string),
        _ => v.is_some_and(Value::is_object),
    };
    if good || (!required && v.is_none()) {
        return;
    }
    let message = format!("Invalid input: expected {kind}, received {}", received(v));
    out.push(Issue { key, message, missing: v.is_none() });
}

fn issues(meta: &Map<String, Value>) -> Vec<Issue> {
    let mut out = Vec::new();
    expect(meta, VERSION_KEY, "string", true, &mut out);
    expect(meta, CAPABILITIES_KEY, "object", true, &mut out);
    expect(meta, INFO_KEY, "object", false, &mut out);
    if let Some(level) = meta.get(LOG_LEVEL_KEY)
        && !level.as_str().is_some_and(|l| LOG_LEVELS.contains(&l))
    {
        let quoted: Vec<String> = LOG_LEVELS.iter().map(|l| format!("\"{l}\"")).collect();
        let message = format!("Invalid option: expected one of {}", quoted.join("|"));
        out.push(Issue { key: LOG_LEVEL_KEY, message, missing: false });
    }
    out
}

/// `validateEnvelopeMeta`: missing keys first, then violations; each as (key, problem).
pub fn validate(meta: &Map<String, Value>) -> Vec<(&'static str, String)> {
    let all = issues(meta);
    let missing = all.iter().filter(|i| i.missing).map(|i| (i.key, "missing".to_string()));
    let bad = all.iter().filter(|i| !i.missing).map(|i| (i.key, i.message.clone()));
    missing.chain(bad).collect()
}

/// The check a modern instance runs on every request it serves: the error message, if the envelope fails.
pub fn check_inbound(params: Option<&Value>) -> Option<String> {
    if !has_claim(params) {
        return Some(format!(
            "Request is missing the required _meta envelope for protocol revision {MODERN_REVISION} ({VERSION_KEY}, {CAPABILITIES_KEY})"
        ));
    }
    let list = issues(meta_of(params)?);
    if list.is_empty() {
        return None;
    }
    let joined: Vec<String> = list.into_iter().map(|i| i.message).collect();
    Some(format!("Invalid _meta envelope for protocol revision {MODERN_REVISION}: {}", joined.join("; ")))
}
