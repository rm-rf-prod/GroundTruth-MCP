//! Conversions between the JSON values JS passes and the typed arguments of `gt-docs`.

use gt_core::js;
use gt_core::jsval::{prop, template};
use gt_core::s16;
use gt_docs::deep_fetch_pages::Page;
use gt_docs::links::Link;
use serde_json::{Map, Value};

/// A string property: JS has the value or `undefined`, and a typed caller never passes anything else.
fn string_prop(value: &Value, key: &str) -> Result<String, String> {
    match prop(value, key)? {
        Some(Value::String(text)) => Ok(text.clone()),
        other => Err(format!(
            "TypeError: expected a string at `{key}`, got {}",
            other.map_or("undefined", kind)
        )),
    }
}

fn kind(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

/// The TypeError V8 raises for `name.method(..)` when `value` is what the JS variable `name` holds: null and
/// undefined have no properties, anything else lacks the method.
pub fn not_callable(value: Option<&Value>, name: &str, method: &str) -> String {
    match value {
        Some(Value::Null) => {
            format!("TypeError: Cannot read properties of null (reading '{method}')")
        }
        Some(v) if !js::is_undefined(v) => format!("TypeError: {name}.{method} is not a function"),
        _ => format!("TypeError: Cannot read properties of undefined (reading '{method}')"),
    }
}

/// `Array<{ content: string; url: string }>`, read as `pages.map((p) => ... p.content.split ... ${p.url})` reads it.
pub fn pages_of(pages: &Value) -> Result<Vec<Page>, String> {
    let Value::Array(items) = pages else {
        return Err(not_callable(Some(pages), "pages", "map"));
    };
    items
        .iter()
        .map(|page| {
            let content = match prop(page, "content")? {
                Some(Value::String(text)) => text.clone(),
                other => return Err(not_callable(other, "content", "split")),
            };
            Ok(Page {
                content,
                url: s16::string(&template(prop(page, "url")?)),
            })
        })
        .collect()
}

/// `rankLinksForTopic` for a `links` that is not an array: JS reads `links.length` only when the topic has a
/// scorer, and calls `links.map` unless that length is 0.
pub fn ranked_non_array(links: &Value, topic: &str) -> Result<Vec<Value>, String> {
    if gt_docs::links::topic_link_scorer(topic).is_none() {
        return Ok(Vec::new());
    }
    if links.is_null() || js::is_undefined(links) {
        let what = if links.is_null() { "null" } else { "undefined" };
        return Err(format!(
            "TypeError: Cannot read properties of {what} (reading 'length')"
        ));
    }
    let empty = match links {
        Value::String(text) => text.is_empty(),
        Value::Object(o) => o.get("length").and_then(js::as_number) == Some(0.0),
        _ => false,
    };
    if empty {
        Ok(Vec::new())
    } else {
        Err(not_callable(Some(links), "links", "map"))
    }
}

/// `Array<{ url: string; text: string }>`.
pub fn links_of(links: &[Value]) -> Result<Vec<Link>, String> {
    links
        .iter()
        .map(|link| {
            Ok(Link {
                url: string_prop(link, "url")?,
                text: string_prop(link, "text")?,
            })
        })
        .collect()
}

/// `{ url, text }`, with `score` after them when ranked.
pub fn link_value(url: String, text: String, score: Option<f64>) -> Value {
    let mut out = Map::new();
    out.insert("url".into(), Value::String(url));
    out.insert("text".into(), Value::String(text));
    if let Some(score) = score {
        out.insert("score".into(), crate::js::number(score));
    }
    Value::Object(out)
}
