//! src/tools/examples-render.ts: renders the GitHub code search hits of gt_examples.
//!
//! The hits are JSON of the GitHub API; the original reads them as typed objects without checking, so a missing field
//! prints as `undefined` and a field of the wrong type throws (the caller answers that as a failed search).

use gt_core::s16::{U, out, u};
use gt_tools_audit::cat;
use gt_tools_audit::support::js_text::to_js_string;
use gt_tools_audit::support::text::join;
use gt_tools_docs::support::guard::with_notice;
use gt_tools_docs::support::pipeline::sanitize;
use gt_utils::port::sanitize_inline;
use serde_json::{Map, Value, json};

/// The parameters of `renderCodeSearch`; `total_count` is `data.total_count`, absent when the API left it out.
pub struct CodeSearch<'a> {
    pub library: &'a str,
    pub pattern: Option<&'a str>,
    pub language: Option<&'a str>,
    pub total_count: Option<&'a Value>,
    pub items: &'a [Value],
}

/// `${value}` of a field: `undefined` when it is missing.
pub fn js(value: Option<&Value>) -> String {
    value.map_or_else(|| "undefined".to_owned(), to_js_string)
}

fn insert(map: &mut Map<String, Value>, key: &str, value: Option<Value>) {
    if let Some(v) = value {
        map.insert(key.to_owned(), v);
    }
}

pub(crate) fn truthy(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Number(n)) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Some(_) => true,
    }
}

fn string_field<'a>(item: &'a Value, key: &str) -> Result<&'a str, String> {
    item.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("{key} is not a string"))
}

/// One hit: its heading, file line, description and the first two matching fragments.
fn render_item(item: &Value, language: Option<&str>, lines: &mut Vec<U>) -> Result<(), String> {
    let repo = item
        .get("repository")
        .filter(|r| r.is_object())
        .ok_or("repository is missing")?;
    let stars = repo.get("stargazers_count").filter(|s| !s.is_null());
    // `stars > 0` in JS: a number marker (an out-of-range count reads as Infinity) or a numeric string counts too.
    let starred = gt_core::jsval::to_number(stars) > 0.0;
    let note = if starred {
        format!("({} stars)", js(stars))
    } else {
        String::new()
    };
    lines.push(cat!("## ", js(repo.get("full_name")), " ", note));
    lines.push(cat!(
        "> File: [`",
        js(item.get("path")),
        "`](",
        js(item.get("html_url")),
        ")"
    ));
    if truthy(repo.get("description")) {
        // Publisher-controlled: one line, injection text removed.
        let text = repo["description"]
            .as_str()
            .ok_or("description is not a string")?;
        let flat = gt_core::js::string_units(&sanitize_inline(text.to_owned(), None)?)
            .ok_or("sanitizeInline did not return a string")?;
        lines.push(cat!("> ", flat));
    }
    lines.push(U::new());
    let matches = match item.get("text_matches") {
        None | Some(Value::Null) => &[][..],
        Some(Value::Array(list)) => &list[..list.len().min(2)],
        Some(_) => return Err("text_matches is not a list".to_owned()),
    };
    for found in matches {
        let lang = match language {
            Some(l) => l.to_owned(),
            None => if string_field(item, "name")?.ends_with(".py") {
                "python"
            } else {
                "typescript"
            }
            .to_owned(),
        };
        lines.push(cat!("```", lang));
        lines.push(sanitize(string_field(found, "fragment")?)?);
        lines.push(u("```"));
        lines.push(U::new());
    }
    lines.push(u("---"));
    lines.push(U::new());
    Ok(())
}

/// `renderCodeSearch`: the text (also what is cached) and the answer.
pub fn render_code_search(p: &CodeSearch) -> Result<(U, Value), String> {
    let pattern = p.pattern.filter(|s| !s.is_empty());
    let mut lines: Vec<U> = vec![
        cat!(
            "# Code Examples: ",
            p.library,
            pattern.map_or_else(String::new, |s| format!(" \u{2014} {s}"))
        ),
        cat!(
            "> Found ",
            js(p.total_count),
            " results, showing top ",
            p.items.len()
        ),
        U::new(),
        u("---"),
        U::new(),
    ];
    for item in p.items {
        render_item(item, p.language, &mut lines)?;
    }
    let text = with_notice(&join(&lines, "\n"))?;
    let mut structured = Map::new();
    structured.insert("library".to_owned(), json!(p.library));
    insert(&mut structured, "pattern", p.pattern.map(|s| json!(s)));
    insert(&mut structured, "language", p.language.map(|s| json!(s)));
    insert(&mut structured, "totalCount", p.total_count.cloned());
    let results: Vec<Value> = p.items.iter().map(hit).collect();
    structured.insert("results".to_owned(), Value::Array(results));
    let response = json!({ "content": [{ "type": "text", "text": out(&text) }], "structuredContent": structured });
    Ok((text, response))
}

/// `{ repo, file, url, stars }` of one hit, a missing field left out.
fn hit(item: &Value) -> Value {
    let repo = &item["repository"];
    let mut m = Map::new();
    insert(&mut m, "repo", repo.get("full_name").cloned());
    insert(&mut m, "file", item.get("path").cloned());
    insert(&mut m, "url", item.get("html_url").cloned());
    insert(&mut m, "stars", repo.get("stargazers_count").cloned());
    Value::Object(m)
}
