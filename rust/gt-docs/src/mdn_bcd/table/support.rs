//! The pieces of the BCD table that read the support data: JS object order, the compat node, one browser's cell.

use gt_core::jsval::{prop, template, truthy};
use gt_core::s16;
use serde_json::Value;

/// What a thrown TypeError says, without its class prefix (`err.message`).
pub(super) fn message_of(error: String) -> String {
    error
        .strip_prefix("TypeError: ")
        .map_or_else(|| error.clone(), str::to_string)
}

/// `Object.values(node)`: array-index keys first in ascending order, then the others as inserted.
pub(super) fn js_values(node: &Value) -> Vec<&Value> {
    match node {
        Value::Array(items) => items.iter().collect(),
        Value::Object(map) => {
            let index = |key: &str| {
                key.parse::<u32>()
                    .ok()
                    .filter(|n| *n != u32::MAX && n.to_string() == key)
            };
            let mut indexed: Vec<(u32, &Value)> = map
                .iter()
                .filter_map(|(k, v)| index(k).map(|n| (n, v)))
                .collect();
            indexed.sort_by_key(|(n, _)| *n);
            let named = map
                .iter()
                .filter(|(k, _)| index(k).is_none())
                .map(|(_, v)| v);
            indexed.into_iter().map(|(_, v)| v).chain(named).collect()
        }
        _ => Vec::new(),
    }
}

/// `findCompatNode`: the first `__compat` object, depth first.
pub(super) fn find_compat_node(node: &Value) -> Option<&Value> {
    if let Some(compat) = node.as_object().and_then(|map| map.get("__compat"))
        && (compat.is_object() || compat.is_array())
    {
        return Some(compat);
    }
    js_values(node).into_iter().find_map(find_compat_node)
}

/// `formatSupport`: one browser's support, a statement or an array of them (newest first); the first one that
/// is not flag-gated wins.
pub(super) fn format_support(raw: &Value) -> Result<String, String> {
    let statements: Vec<&Value> = match raw {
        Value::Array(items) => items.iter().collect(),
        Value::Object(_) => vec![raw],
        _ => Vec::new(),
    };
    let mut usable = None;
    for statement in &statements {
        if !truthy(prop(statement, "flags").map_err(message_of)?) {
            usable = Some(*statement);
            break;
        }
    }
    let Some(usable) = usable
        .or_else(|| statements.first().copied())
        .filter(|v| truthy(Some(v)))
    else {
        return Ok("unknown".to_string());
    };
    let field = |key: &str| prop(usable, key).map_err(message_of);
    let mut text = match field("version_added")? {
        Some(Value::String(added)) => added.clone(),
        Some(Value::Bool(true)) => "yes".to_string(),
        Some(Value::Bool(false)) => "no".to_string(),
        _ => "unknown".to_string(),
    };
    if let Some(Value::String(removed)) = field("version_removed")? {
        text.push_str(&format!(" (removed {removed})"));
    }
    if truthy(field("partial_implementation")?) {
        text.push_str(" (partial)");
    }
    if let Some(prefix) = field("prefix")?.filter(|v| truthy(Some(v))) {
        text.push_str(&format!(
            " (prefix {})",
            s16::string(&template(Some(prefix)))
        ));
    }
    if truthy(field("flags")?) {
        text.push_str(" (behind flag)");
    }
    Ok(text)
}
