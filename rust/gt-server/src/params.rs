//! Request parameter shapes the SDK checks before a handler runs, worded as the zod issue list it dumps.

use serde_json::{Value, json};

use crate::jsonrpc::{INTERNAL_ERROR, INVALID_PARAMS, RpcError};
use crate::zod::received;

fn issue(path: &[&str], expected: &str, got: Option<&Value>) -> Value {
    json!({
        "expected": expected,
        "code": "invalid_type",
        "path": path,
        "message": format!("Invalid input: expected {expected}, received {}", received(got)),
    })
}

fn string_field(obj: &serde_json::Map<String, Value>, key: &str, required: bool, issues: &mut Vec<Value>) {
    match obj.get(key) {
        Some(Value::String(_)) => {}
        None if !required => {}
        other => issues.push(issue(&["params", key], "string", other)),
    }
}

fn initialize_issues(obj: &serde_json::Map<String, Value>, issues: &mut Vec<Value>) {
    string_field(obj, "protocolVersion", true, issues);
    match obj.get("capabilities") {
        Some(Value::Object(_)) => {}
        other => issues.push(issue(&["params", "capabilities"], "object", other)),
    }
    match obj.get("clientInfo") {
        Some(Value::Object(info)) => {
            for key in ["name", "version"] {
                if !matches!(info.get(key), Some(Value::String(_))) {
                    issues.push(issue(&["params", "clientInfo", key], "string", info.get(key)));
                }
            }
        }
        other => issues.push(issue(&["params", "clientInfo"], "object", other)),
    }
}

fn arguments_issues(obj: &serde_json::Map<String, Value>, strings_only: bool, issues: &mut Vec<Value>) {
    match obj.get("arguments") {
        None => {}
        Some(Value::Object(rec)) if strings_only => {
            for (k, v) in rec {
                if !v.is_string() {
                    issues.push(issue(&["params", "arguments", k], "string", Some(v)));
                }
            }
        }
        Some(Value::Object(_)) => {}
        other => issues.push(issue(&["params", "arguments"], "record", other)),
    }
}

/// The error the SDK answers with when `params` does not fit the method's request schema, if it does not.
pub fn check(method: &str, params: Option<&Value>) -> Option<RpcError> {
    let mut issues = Vec::new();
    let list = matches!(method, "tools/list" | "prompts/list" | "resources/list" | "resources/templates/list");
    let object = match params {
        Some(Value::Object(o)) => Some(o),
        None if list => return None,
        other => {
            if matches!(method, "initialize" | "tools/call" | "prompts/get" | "resources/read") {
                issues.push(issue(&["params"], "object", other));
            }
            None
        }
    };
    if let Some(obj) = object {
        match method {
            "initialize" => initialize_issues(obj, &mut issues),
            "tools/call" => {
                string_field(obj, "name", true, &mut issues);
                arguments_issues(obj, false, &mut issues);
            }
            "prompts/get" => {
                string_field(obj, "name", true, &mut issues);
                arguments_issues(obj, true, &mut issues);
            }
            "resources/read" => string_field(obj, "uri", true, &mut issues),
            _ if list => string_field(obj, "cursor", false, &mut issues),
            _ => {}
        }
    }
    if issues.is_empty() {
        return None;
    }
    // INFALLIBLE: a Value always serializes.
    let dump = serde_json::to_string_pretty(&Value::Array(issues)).unwrap_or_default();
    Some(if method == "tools/call" {
        RpcError::new(INVALID_PARAMS, format!("Invalid tools/call request: {dump}"))
    } else {
        RpcError::new(INTERNAL_ERROR, dump)
    })
}
