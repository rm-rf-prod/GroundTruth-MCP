//! `src/services/intent/detect.ts` and `tokenize`/`resolveName` of `library-detect.ts`: thin calls to gt-intent, which
//! ports them, so there is one copy of each.

use gt_intent::port;
use serde_json::Value;

// INFALLIBLE (every wrapper below): the gt-intent functions return Result only for the napi shell; they never fail.

/// `stripNoise`: the query without invocation noise, lowercased.
pub fn strip_noise(query: &str) -> String {
    port::strip_noise(query.to_string()).unwrap_or_default()
}

/// `isProjectLevelInvocation`.
pub fn is_project_level_invocation(query: &str) -> bool {
    port::is_project_level_invocation(query.to_string()).unwrap_or_default()
}

/// `extractTopic`.
pub fn extract_topic(text: &str) -> Option<String> {
    port::extract_topic(text.to_string()).unwrap_or_default()
}

/// `residualTopic`.
pub fn residual_topic(raw: &str, phrases: &[String]) -> Option<String> {
    port::residual_topic(raw.to_string(), phrases.to_vec()).unwrap_or_default()
}

/// `extractMigrationVersions`: `{ from?, to? }`.
pub fn extract_migration_versions(text: &str) -> (Option<String>, Option<String>) {
    let found = port::extract_migration_versions(text.to_string()).unwrap_or_default();
    let get = |key: &str| found.get(key).and_then(Value::as_str).map(str::to_string);
    (get("from"), get("to"))
}

/// `tokenize`.
pub fn tokenize(text: &str) -> Vec<String> {
    port::tokenize(text.to_string()).unwrap_or_default()
}

/// `resolveName`: whether the name resolves to a registry entry.
pub fn resolves(name: &str) -> bool {
    port::resolve_name(name.to_string()).unwrap_or_default().is_some()
}
