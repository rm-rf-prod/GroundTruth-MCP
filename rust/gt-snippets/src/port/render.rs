//! `renderSnippets`, with the JS behavior on any input value.

use super::jsval::{get, template, truthy, type_error};
use serde_json::Value;

/// `Array.prototype.join` of one pushed value: null and undefined become "".
fn joined(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        v => template(v),
    }
}

pub fn render(snippets: &Value) -> Result<String, String> {
    let items: Vec<Value> = match snippets {
        Value::Null => {
            return Err(type_error(
                "Cannot read properties of null (reading 'length')",
            ));
        }
        Value::Array(a) => a.clone(),
        Value::String(s) => s.chars().map(|c| Value::from(c.to_string())).collect(),
        _ => return Err(type_error("snippets is not iterable")),
    };
    if items.is_empty() {
        return Ok(
            "No matching snippets found. Try a broader topic or remove the language filter.".into(),
        );
    }
    let n = match snippets {
        Value::String(s) => s.encode_utf16().count(),
        _ => items.len(),
    };
    let mut lines = vec![
        format!("Found {n} snippet{}.", if n > 1 { "s" } else { "" }),
        String::new(),
    ];
    for s in &items {
        if s.is_null() {
            return Err(type_error(
                "Cannot read properties of null (reading 'title')",
            ));
        }
        let lang = template(get(s, "language"));
        lines.push(format!("### {}", template(get(s, "title"))));
        if truthy(get(s, "description")) {
            lines.push(joined(get(s, "description")));
        }
        lines.push(format!("Language: `{lang}`"));
        lines.push(String::new());
        lines.push(format!("```{lang}"));
        lines.push(joined(get(s, "code")));
        lines.push("```".into());
        lines.push(format!("Source: {}", template(get(s, "source"))));
        lines.push(String::new());
    }
    Ok(lines.join("\n"))
}
