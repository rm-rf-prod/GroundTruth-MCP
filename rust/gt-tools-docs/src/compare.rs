//! src/tools/compare.ts: the gt_compare handler.

use crate::support::guard::{is_extraction_attempt, with_notice};
use crate::support::pipeline::{extract, sanitize};
use crate::support::result::finish;
use gt_core::s16::{self, U, out, u};
use gt_docs::fetcher::{
    fetch_as_markdown_race, fetch_docs, hash_content, is_index_content, rank_index_links,
};
use gt_net::cache::doc_cache;
use gt_net::guard::with_tool_timeout;
use gt_net::telemetry::{TelemetryContext, with_telemetry};
use gt_sources::{fuzzy_search, lookup_by_alias, lookup_by_id};
use gt_tools_audit::cat;
use gt_tools_audit::support::args::{number, text, text_result};
use gt_tools_audit::support::entry::Entry;
use gt_tools_audit::support::extract::js_len;
use gt_tools_audit::support::text::join;
use serde_json::{Value, json};
use std::sync::Arc;

/// Returned when the whole pipeline exceeds the tool timeout: an actionable next step beats a hung call.
const TIMEOUT_TEXT: &str = "Comparison timed out. Retry with two libraries instead of three, or call gt_best_practices per library.";
const UNRESOLVED: &str = "Could not resolve any of the requested libraries.\n\nTry using exact package names or registry IDs from `gt_resolve_library`.";
/// A deep link counts as a page when it is longer than this.
const DEEP_PAGE_MIN: usize = 300;

fn resolve_library(name: &str) -> Option<Entry> {
    lookup_by_id(name)
        .or_else(|| lookup_by_alias(name))
        .or_else(|| fuzzy_search(name, Some(1.0), None).first().copied())
        .map(Entry::new)
}

/// The docs of one library narrowed to the topic; the index page of an llms.txt is followed to a real page.
async fn docs_of(entry: Entry, topic: &str, tokens: f64) -> Result<U, String> {
    let fetched = fetch_docs(
        entry.docs_url(),
        entry.llms_txt_url(),
        entry.llms_full_txt_url(),
        Some(topic),
    )
    .await?;
    let (mut content, url) = (fetched.content, fetched.url);
    if is_index_content(&content) {
        let base = if url.is_empty() {
            entry.docs_url()
        } else {
            &url
        };
        for deep in rank_index_links(&content, topic, Some(base), None)? {
            if let Some(page) = fetch_as_markdown_race(&deep)
                .await
                .filter(|c| js_len(c) > DEEP_PAGE_MIN)
            {
                content = page;
                break;
            }
        }
    }
    let (found, _) = extract(&sanitize(&content)?, topic, tokens)?;
    Ok(found)
}

/// One library's section text: from the cache, fetched, or none when it cannot be.
async fn section_of(
    lib: &str,
    entry: Option<Entry>,
    libraries: &[String],
    angle: &str,
    tokens: f64,
) -> Option<U> {
    // Name the peers: a bare angle spent zustand's budget on its Redux and Valtio comparisons.
    let peers: Vec<&str> = libraries
        .iter()
        .map(String::as_str)
        .filter(|l| *l != lib)
        .collect();
    let topic = format!("{} {angle}", peers.join(" "));
    let key = format!(
        "compare:{}:{}",
        entry.map_or(lib, |e| e.id()),
        hash_content(&topic)
    );
    if let Some(cached) = doc_cache().get(&key) {
        return Some(u(&cached));
    }
    let found = docs_of(entry?, &topic, tokens).await.ok()?;
    doc_cache().set(&key, s16::string(&found));
    Some(found)
}

async fn compare(
    libraries: Vec<String>,
    criteria: Option<String>,
    tokens: f64,
) -> Result<Value, String> {
    let criterion = criteria.as_deref().filter(|c| !c.is_empty());
    let angle = criterion.map_or_else(
        || "overview features comparison".to_owned(),
        |c| format!("{c} comparison tradeoffs"),
    );
    // Per-item guard: one flagged name is unresolvable, not a reason to abort its siblings.
    let mut entries: Vec<(&str, Option<Entry>)> = Vec::new();
    for lib in &libraries {
        entries.push((
            lib,
            if is_extraction_attempt(lib)? {
                None
            } else {
                resolve_library(lib)
            },
        ));
    }
    if entries.iter().all(|(_, entry)| entry.is_none()) {
        return Ok(text_result(&with_notice(&u(UNRESOLVED))?));
    }
    let contents = futures::future::join_all(
        entries
            .iter()
            .map(|(lib, entry)| section_of(lib, *entry, &libraries, &angle, tokens)),
    )
    .await;
    let (mut sections, mut structured): (Vec<U>, Vec<Value>) = (Vec::new(), Vec::new());
    for ((lib, entry), content) in entries.iter().zip(contents) {
        let name = entry.map_or(*lib, |e| e.name());
        let description = entry.map_or("", |e| e.description());
        let shown = content.unwrap_or_else(|| cat!("_No documentation found for ", name, "._"));
        let quote = if description.is_empty() {
            U::new()
        } else {
            cat!("> ", description, "\n\n")
        };
        sections.push(cat!("## ", name, "\n\n", quote, shown.as_slice()));
        structured.push(json!({
            "id": entry.map_or(*lib, |e| e.id()), "name": name, "description": description,
            "docsUrl": entry.map_or("", |e| e.docs_url()), "content": out(&shown),
        }));
    }
    let mut header = vec![cat!("# Comparison: ", libraries.join(" vs "))];
    if let Some(c) = criterion {
        header.push(cat!("Criteria: **", c, "**"));
    }
    let body = cat!(join(&header, "\n"), "\n\n", join(&sections, "\n\n---\n\n"));
    let text = with_notice(&body)?;
    Ok(json!({
        "content": [{ "type": "text", "text": out(&text) }],
        "structuredContent": { "libraries": structured, "criteria": criteria.as_deref().unwrap_or("general overview") },
    }))
}

async fn run(ctx: Arc<TelemetryContext>, args: Value) -> Result<Value, String> {
    ctx.set_resolved(true);
    let libraries: Vec<String> = args["libraries"]
        .as_array()
        .map(|list| {
            list.iter()
                .filter_map(|l| l.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    let (criteria, tokens) = (text(&args, "criteria"), number(&args, "tokens", 2000.0));
    let fallback = Ok(text_result(&u(TIMEOUT_TEXT)));
    with_tool_timeout(move || compare(libraries, criteria, tokens), fallback, None).await
}

/// gt_compare: the CallToolResult of one call; `args` are the validated arguments.
pub async fn handle(args: &Value) -> Value {
    let args = args.clone();
    finish(with_telemetry("gt_compare", None, |ctx| run(ctx, args)).await)
}
