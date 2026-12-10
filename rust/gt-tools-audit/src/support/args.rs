//! Reading the already validated tool arguments: the zod defaults the SDK fills are applied here when absent.

use serde_json::Value;

pub fn text(args: &Value, key: &str) -> Option<String> {
    args.get(key).and_then(Value::as_str).map(str::to_owned)
}

/// A number argument; `fallback` stands for the zod `.default(...)`.
pub fn number(args: &Value, key: &str, fallback: f64) -> f64 {
    args.get(key).and_then(Value::as_f64).unwrap_or(fallback)
}

/// `categories`: an array of strings, `["all"]` by default.
pub fn categories(args: &Value) -> Vec<String> {
    match args.get("categories").and_then(Value::as_array) {
        Some(list) => list
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect(),
        None => vec!["all".to_owned()],
    }
}

/// `projectPath ?? process.cwd()`.
pub fn project_path(args: &Value) -> String {
    text(args, "projectPath").unwrap_or_else(|| {
        std::env::current_dir()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default()
    })
}

/// The one text content block every handler answer carries.
pub fn text_result(text: &[u16]) -> Value {
    serde_json::json!({ "content": [{ "type": "text", "text": gt_core::s16::out(text) }] })
}
