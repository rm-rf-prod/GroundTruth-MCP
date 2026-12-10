//! Port of `src/server/prompts.ts`: eight workflow templates. The list itself is the golden capture.

use serde_json::{Map, Value, json};

use crate::golden;
use crate::jsonrpc::{INVALID_PARAMS, RpcError};
use crate::zod;

/// Names that exist on every JS object: the original's registry lookup finds them and answers "disabled".
pub const PROTOTYPE_NAMES: [&str; 12] = [
    "constructor",
    "__defineGetter__",
    "__defineSetter__",
    "hasOwnProperty",
    "__lookupGetter__",
    "__lookupSetter__",
    "isPrototypeOf",
    "propertyIsEnumerable",
    "toString",
    "valueOf",
    "__proto__",
    "toLocaleString",
];

fn schema_of(prompt: &Value) -> Value {
    let mut props = Map::new();
    let mut required = Vec::new();
    for a in prompt["arguments"].as_array().into_iter().flatten() {
        let name = a["name"].as_str().unwrap_or_default();
        props.insert(name.to_string(), json!({"type": "string"}));
        if a["required"] == true {
            required.push(Value::String(name.to_string()));
        }
    }
    json!({"type": "object", "properties": props, "required": required})
}

fn text_of(name: &str, a: &Value) -> String {
    let s = |k: &str| a[k].as_str().unwrap_or_default().to_string();
    let part = |k: &str, label: &str| a[k].as_str().filter(|v| !v.is_empty()).map(|v| format!(" {label} v{v}")).unwrap_or_default();
    match name {
        "audit-my-project" => "Please use gt_audit to scan this project for all code issues (layout, performance, accessibility, security, React, Next.js, TypeScript, Node.js, Python). For each issue type found, fetch live best-practice fixes and show me what to change at each file:line location.".into(),
        "upgrade-check" => format!("Use gt_changelog to fetch the recent release notes for {}. Summarize what changed, highlight any breaking changes, and list migration steps if available.", s("library")),
        "best-practices-scan" => "Use gt_auto_scan to detect all dependencies in this project and fetch the latest best practices for each one. Highlight any patterns we should update.".into(),
        "compare-libraries" => format!("Use gt_compare to compare these libraries side-by-side: {}. Show their key differences, tradeoffs, and which use cases each one fits best.", s("libraries")),
        "security-check" => format!("Use gt_search to find the latest OWASP guidance and security best practices for: {}. Include prevention techniques, code examples if available, and any relevant CVEs or spec references.", s("topic")),
        "migration-guide" => format!("Use gt_migration to find the migration guide for {}{}{}. List all breaking changes, required code modifications, and step-by-step upgrade instructions.", s("library"), part("fromVersion", "from"), part("toVersion", "to")),
        "find-examples" => format!("Use gt_examples to find real-world code examples of \"{}\" using {}. Show the most relevant examples with context and explain the patterns used.", s("pattern"), s("library")),
        _ => "Use gt_auto_scan to detect all dependencies in this project, then for each one check if we're using any deprecated patterns. Flag outdated code and fetch the current recommended approach from official docs.".into(),
    }
}

/// `prompts/get` after the request shape was checked.
pub fn get(name: &str, arguments: Option<&Value>) -> Result<Value, RpcError> {
    let found = golden::prompts().iter().find(|p| p["name"] == name);
    let Some(prompt) = found.filter(|_| !PROTOTYPE_NAMES.contains(&name)) else {
        let why = if PROTOTYPE_NAMES.contains(&name) { "disabled" } else { "not found" };
        return Err(RpcError::new(INVALID_PARAMS, format!("Prompt {name} {why}")));
    };
    let parsed = match prompt["arguments"].as_array() {
        None => Value::Object(Map::new()),
        Some(_) => {
            let args = arguments.cloned().unwrap_or_else(|| Value::Object(Map::new()));
            zod::parse_args(&schema_of(prompt), &args)
                .map_err(|e| RpcError::new(INVALID_PARAMS, format!("Invalid arguments for prompt {name}: {e}")))?
        }
    };
    Ok(json!({"messages": [{"role": "user", "content": {"type": "text", "text": text_of(name, &parsed)}}]}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_the_original_on_every_recorded_call() {
        let cases: Vec<Value> = serde_json::from_str(include_str!("../tests/data/prompts.json")).expect("data");
        let mut bad = Vec::new();
        for c in &cases {
            let args: Option<Value> = match c["arguments"].as_str() {
                Some("absent") | None => None,
                Some(raw) => serde_json::from_str(raw).ok(),
            };
            // Shapes the request schema already refused never reach the prompt.
            let mut params = json!({"name": c["name"]});
            if let Some(a) = &args {
                params["arguments"] = a.clone();
            }
            let shape = crate::params::check("prompts/get", Some(&params));
            let got = match (args.as_ref(), shape) {
                (_, Some(e)) => Err(e),
                (a, None) => get(c["name"].as_str().unwrap_or_default(), a),
            };
            let want = &c["response"];
            let same = match &got {
                Ok(v) => want["result"] == *v,
                Err(e) => want["error"] == json!({"code": e.code, "message": e.message}),
            };
            if !same {
                bad.push(format!("{} {} => {:.150?}", c["name"], c["arguments"], got));
            }
        }
        assert!(bad.is_empty(), "{} of {} differ: {:?}", bad.len(), cases.len(), &bad[..bad.len().min(2)]);
    }
}
