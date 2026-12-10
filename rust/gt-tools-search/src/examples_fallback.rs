//! src/tools/examples-fallback.ts: documentation-derived examples when GitHub code search is not available.

use gt_core::s16::{U, out, u};
use gt_snippets::port::{rank_snippets, render_snippets};
use gt_sources::{lookup_by_alias, lookup_by_id};
use gt_svc::hosts::Hosts;
use gt_svc::snippets::build_index::{Args, build_index};
use gt_tools_audit::cat;
use gt_tools_audit::support::args::text_result;
use gt_tools_audit::support::entry::Entry;
use gt_tools_audit::support::text::join;
use gt_tools_docs::support::guard::with_notice;
use serde_json::{Map, Value, json};

/// The parameters of `docsFallbackResponse`; `empty_text` is the message when the docs fallback also came up empty.
pub struct Fallback<'a> {
    pub library: &'a str,
    pub pattern: Option<&'a str>,
    pub language: Option<&'a str>,
    pub max_results: f64,
    pub reason: &'a str,
    pub empty_text: Option<&'a str>,
}

/// Ranked code examples from the library's official documentation: the text, the source and the number shown.
async fn docs_examples(p: &Fallback<'_>) -> Result<Option<(U, String, usize)>, String> {
    let Some(entry) = lookup_by_id(p.library)
        .or_else(|| lookup_by_alias(p.library))
        .map(Entry::new)
    else {
        return Ok(None);
    };
    let args = Args {
        library: entry.id(),
        version: None,
        docs_url: entry.docs_url(),
        llms_txt_url: entry.llms_txt_url(),
        llms_full_txt_url: entry.llms_full_txt_url(),
        github_url: entry.github_url(),
        topic: p.pattern.unwrap_or_default(),
    };
    let Some(index) = build_index(Hosts::live(), &args)
        .await
        .ok()
        .flatten()
        .filter(|i| !i.snippets.is_empty())
    else {
        return Ok(None);
    };
    let ranked = rank_snippets(
        Value::Array(index.snippets.clone()),
        p.pattern.unwrap_or_default().to_owned(),
        p.language.map(str::to_owned),
        Some(p.max_results),
    )?;
    if ranked.is_empty() {
        return Ok(None);
    }
    let pattern = p.pattern.filter(|s| !s.is_empty());
    let lines = [
        cat!(
            "# Code Examples: ",
            p.library,
            pattern.map_or_else(String::new, |s| format!(" \u{2014} {s}"))
        ),
        cat!(
            "> ",
            p.reason,
            " Showing examples from the official documentation instead."
        ),
        cat!("> Source: ", index.source_url.as_str()),
        U::new(),
        u("---"),
        U::new(),
        u(&render_snippets(Value::Array(ranked.clone()))?),
    ];
    Ok(Some((
        with_notice(&join(&lines, "\n"))?,
        index.source_url,
        ranked.len(),
    )))
}

/// Documentation-derived examples, or an actionable message when there are none.
pub async fn docs_fallback_response(p: &Fallback<'_>) -> Value {
    if let Ok(Some((text, source_url, count))) = docs_examples(p).await {
        let mut structured = Map::new();
        structured.insert("library".to_owned(), json!(p.library));
        if let Some(pattern) = p.pattern {
            structured.insert("pattern".to_owned(), json!(pattern));
        }
        if let Some(language) = p.language {
            structured.insert("language".to_owned(), json!(language));
        }
        structured.insert("totalCount".to_owned(), json!(count));
        structured.insert("source".to_owned(), json!("official-docs-fallback"));
        structured.insert("sourceUrl".to_owned(), json!(source_url));
        return json!({ "content": [{ "type": "text", "text": out(&text) }], "structuredContent": structured });
    }
    let message = p.empty_text.map_or_else(
        || {
            format!(
                "{} No documentation-based examples found either \u{2014} try gt_snippets with a registry libraryId, or set GT_GITHUB_TOKEN.",
                p.reason
            )
        },
        str::to_owned,
    );
    text_result(&u(&message))
}
