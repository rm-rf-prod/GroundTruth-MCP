//! src/tools/examples.ts: the gt_examples handler: real-world usage from GitHub code search when a token is set, else
//! examples from the library's own documentation.

use crate::examples_fallback::{Fallback, docs_fallback_response};
use crate::examples_search::search_code;
pub use crate::examples_search::{Github, SearchOutcome};
use gt_core::js::number_to_string;
use gt_core::s16::u;
use gt_net::guard::with_tool_timeout;
use gt_net::http::single_flight::{FlightMap, single_flight};
use gt_net::http::swr::read_cached;
use gt_net::telemetry::{TelemetryContext, with_telemetry};
use gt_tools_audit::support::args::{number, text, text_result};
use gt_tools_docs::support::guard::{EXTRACTION_REFUSAL, is_extraction_attempt};
use gt_tools_docs::support::result::finish;
use serde_json::Value;
use std::sync::{Arc, LazyLock};

/// Returned when the whole pipeline exceeds the tool timeout: an actionable next step beats a hung call.
const TIMEOUT_TEXT: &str =
    "Example search timed out. Retry, or call gt_get_docs with the same pattern as the topic.";

/// The arguments of one call, the zod defaults applied.
#[derive(Clone)]
pub struct Params {
    pub library: String,
    pub pattern: Option<String>,
    pub language: Option<String>,
    pub max_results: f64,
}

/// `buildQuery`: documentation and markdown files are excluded, `gt_examples` is for real code.
pub fn build_query(library: &str, pattern: Option<&str>, language: Option<&str>) -> String {
    let mut parts = vec![match pattern.filter(|p| !p.is_empty()) {
        Some(p) => format!("{library} {p}"),
        None => format!("import {library}"),
    }];
    if let Some(l) = language.filter(|l| !l.is_empty()) {
        parts.push(format!("language:{l}"));
    }
    parts.push("-path:test -path:__test__ -path:spec -path:node_modules -path:.next".to_owned());
    parts.push(
        "-extension:md -extension:mdx -extension:markdown -extension:rst -extension:txt".to_owned(),
    );
    parts.join(" ")
}

static IN_FLIGHT: LazyLock<FlightMap<SearchOutcome>> = LazyLock::new(FlightMap::new);

/// A call's answer: a cached text, the search's response, or the documentation fallback.
async fn answer(github: Option<Github>, p: Params) -> Value {
    let query = build_query(&p.library, p.pattern.as_deref(), p.language.as_deref());
    let cache_key = format!(
        "gh-code-examples:{query}:{}",
        number_to_string(p.max_results)
    );
    let search = {
        let (github, p, query, key) = (github, p.clone(), query, cache_key.clone());
        move || {
            let (github, p, query, key) = (github.clone(), p.clone(), query.clone(), key.clone());
            async move {
                single_flight(&IN_FLIGHT, &key.clone(), move || {
                    search_code(github, p, query, key)
                })
                .await
            }
        }
    };
    if let Some(cached) = read_cached(&cache_key, search.clone()).await {
        return text_result(&u(&cached));
    }
    match search().await {
        SearchOutcome::Response(response) => response,
        SearchOutcome::Reason { reason, empty_text } => {
            let fallback = Fallback {
                library: &p.library,
                pattern: p.pattern.as_deref(),
                language: p.language.as_deref(),
                max_results: p.max_results,
                reason: &reason,
                empty_text: empty_text.as_deref(),
            };
            docs_fallback_response(&fallback).await
        }
    }
}

/// One call with the search service given: the live one, or a stub in the tests.
pub async fn examples_with(github: Option<Github>, p: Params) -> Result<Value, String> {
    if is_extraction_attempt(&p.library)? {
        return Ok(text_result(&u(EXTRACTION_REFUSAL)));
    }
    Ok(answer(github, p).await)
}

async fn run(ctx: Arc<TelemetryContext>, args: Value) -> Result<Value, String> {
    ctx.set_resolved(true);
    let p = Params {
        library: text(&args, "library").unwrap_or_default(),
        pattern: text(&args, "pattern"),
        language: text(&args, "language"),
        max_results: number(&args, "maxResults", 5.0),
    };
    with_tool_timeout(
        move || examples_with(Github::live(), p),
        Ok(text_result(&u(TIMEOUT_TEXT))),
        None,
    )
    .await
}

/// gt_examples: the CallToolResult of one call; `args` are the validated arguments.
pub async fn handle(args: &Value) -> Value {
    let args = args.clone();
    finish(with_telemetry("gt_examples", None, |ctx| run(ctx, args)).await)
}
