//! `src/tools/examples-fallback.ts` and `examples-render.ts`: the callers pass untyped parameters, and the answers
//! keep keys whose value is `undefined`.

use super::jsv::{destructure, items, length, member, number, read, template, undef};
use gt_core::jsval::prop;
use gt_core::s16::{self, out};
use gt_tools_search::examples_fallback::{self, Fallback};
use gt_tools_search::examples_render::{self, CodeSearch};
use serde_json::{Map, Value, json};

/// A string parameter, `None` for `undefined` and `null`.
fn optional(v: Option<&Value>) -> Option<String> {
    v.filter(|v| !v.is_null())
        .map(|v| s16::string(&template(Some(v))))
}

fn passthrough(v: Option<&Value>) -> Value {
    v.cloned().unwrap_or_else(undef)
}

/// Port of `docsFallbackResponse` (`src/tools/examples-fallback.ts:53`).
pub async fn docs_fallback_response(params: Value) -> Result<Value, String> {
    destructure(&params, "library", "params")?;
    let f = |k: &str| prop(&params, k);
    let (library, pattern, language) = (f("library")?, f("pattern")?, f("language")?);
    let library_text = optional(library).unwrap_or_default();
    let reason = s16::string(&template(f("reason")?));
    let (pattern_text, language_text, empty) = (
        optional(pattern),
        optional(language),
        optional(f("emptyText")?),
    );
    let given = Fallback {
        library: &library_text,
        pattern: pattern_text.as_deref(),
        language: language_text.as_deref(),
        max_results: number(f("maxResults")?),
        reason: &reason,
        empty_text: empty.as_deref(),
    };
    let mut answer = examples_fallback::docs_fallback_response(&given).await;
    if let Some(found) = answer.get("structuredContent").cloned() {
        let mut structured = Map::new();
        structured.insert("library".into(), passthrough(library));
        structured.insert("pattern".into(), passthrough(pattern));
        structured.insert("language".into(), passthrough(language));
        for key in ["totalCount", "source", "sourceUrl"] {
            structured.insert(key.into(), found[key].clone());
        }
        answer["structuredContent"] = Value::Object(structured);
    }
    Ok(answer)
}

/// Port of `renderCodeSearch` (`src/tools/examples-render.ts:21`).
pub fn render_code_search(params: Value) -> Result<Value, String> {
    destructure(&params, "library", "params")?;
    let f = |k: &str| prop(&params, k);
    let (library, pattern, language, total) = (
        f("library")?,
        f("pattern")?,
        f("language")?,
        f("totalCount")?,
    );
    length(f("items")?)?;
    let list = items(f("items")?, "items")?;
    for item in &list {
        let repo = prop(item, "repository")?;
        member(repo, "stargazers_count")?;
        if let Some(Value::Array(found)) = prop(item, "text_matches")? {
            for found in found.iter().take(2) {
                prop(found, "fragment")?;
            }
        }
    }
    let (library_text, pattern_text, language_text) = (
        s16::string(&template(library)),
        optional(pattern),
        optional(language),
    );
    let shown_total = total.map(|v| Value::String(s16::string(&template(Some(v)))));
    let given = CodeSearch {
        library: &library_text,
        pattern: pattern_text.as_deref(),
        language: language_text.as_deref(),
        total_count: shown_total.as_ref(),
        items: &list,
    };
    let (rendered, _) = examples_render::render_code_search(&given)?;
    let mut results = Vec::new();
    for item in &list {
        let repo = prop(item, "repository")?;
        results.push(json!({
            "repo": passthrough(member(repo, "full_name")?),
            "file": read(item, "path")?,
            "url": read(item, "html_url")?,
            "stars": passthrough(member(repo, "stargazers_count")?),
        }));
    }
    let structured = json!({
        "library": passthrough(library),
        "pattern": passthrough(pattern),
        "language": passthrough(language),
        "totalCount": passthrough(total),
        "results": results,
    });
    Ok(json!({
        "text": out(&rendered),
        "response": { "content": [{ "type": "text", "text": out(&rendered) }], "structuredContent": structured },
    }))
}
