//! src/tools/search.ts: the gt_search handler.

use gt_core::js::{number, number_to_string};
use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, U, out, u};
use gt_net::cache::{disk_doc_cache, doc_cache};
use gt_net::constants::{cache_ttls, default_token_limit};
use gt_net::http::request::hash_content;
use gt_net::json_out::stringify;
use gt_net::telemetry::{TelemetryContext, with_telemetry};
use gt_svc::hosts::Hosts;
use gt_svc::search::collect::collect_search_sources;
use gt_svc::search::fetch_topic::{SearchSource, add_web_search_sources};
use gt_tools_audit::cat;
use gt_tools_audit::support::args::{number as number_arg, text, text_result};
use gt_tools_audit::support::text::join;
use gt_tools_docs::support::evidence_render::{EvidenceSource, build_evidence_block};
use gt_tools_docs::support::result::finish;
use gt_utils::evidence_gate::check_evidence;
use gt_utils::port::normalize_query_year;
use serde_json::{Value, json};
use std::sync::{Arc, LazyLock};

static SPACES: LazyLock<Rx> = LazyLock::new(|| fixed(r"\s+", "g"));

const NO_RESULTS_HELP: &str = "**What to try next:**\n- Be more specific (e.g. 'React hooks best practices' instead of 'React')\n- Include the library name + topic (e.g. 'Next.js middleware authentication')\n- Try gt_resolve_library to find a specific library, then gt_get_docs\n- Try gt_get_docs with a direct URL as the libraryId";

fn joined(results: &[SearchSource]) -> U {
    let parts: Vec<U> = results.iter().map(|r| u(&r.content)).collect();
    join(&parts, "\n\n")
}

/// `search-final:` + the hash of the query lowercased with its whitespace runs folded + the token budget.
pub(crate) fn cache_key(query: &str, tokens: f64) -> String {
    let folded = SPACES.replace_all_lit(&s16::lower(&u(query)), &u(" "));
    let normalized = s16::string(s16::trim(&folded));
    format!(
        "search-final:{}:{}",
        hash_content(&normalized),
        number_to_string(tokens)
    )
}

fn as_json(results: &[SearchSource]) -> Value {
    Value::Array(
        results
            .iter()
            .map(|r| json!({ "source": r.source, "url": r.url, "content": r.content }))
            .collect(),
    )
}

/// The sources a remembered answer holds; an entry that does not read as a list of sources is sourced again.
pub(crate) fn remembered(raw: &str) -> Option<Vec<SearchSource>> {
    let list = serde_json::from_str::<Value>(raw).ok()?;
    let text = |item: &Value, key: &str| item[key].as_str().map(str::to_owned);
    list.as_array()?
        .iter()
        .map(|i| {
            Some(SearchSource {
                source: text(i, "source")?,
                url: text(i, "url")?,
                content: text(i, "content")?,
            })
        })
        .collect()
}

/// Sources for a query, remembered under its normalized form so a repeat skips every MDN, web-search and page round
/// trip. A miss is not remembered: a transient outage must not pin "no results".
async fn sources_for(hosts: &Hosts, query: &str, tokens: f64) -> Result<Vec<SearchSource>, String> {
    let key = cache_key(query, tokens);
    let cached = match doc_cache().get(&key) {
        Some(hit) => Some(hit),
        None => disk_doc_cache().get(&key).await,
    };
    if let Some(found) = cached.as_deref().and_then(remembered) {
        return Ok(found);
    }
    let (mut results, web_searched) = collect_search_sources(hosts, query, tokens).await?;
    // Evidence-driven escalation: sources exist but combined coverage is weak.
    if !results.is_empty()
        && results.len() < 3
        && !web_searched
        && !check_evidence(&joined(&results), query)?.ok
    {
        add_web_search_sources(
            hosts,
            query,
            &mut results,
            (tokens / 3.0).floor(),
            2,
            usize::MAX,
        )
        .await;
    }
    if !results.is_empty() {
        let text = stringify(&as_json(&results));
        doc_cache().set_ttl(&key, text.clone(), cache_ttls::SEARCH_RESULT);
        disk_doc_cache().set_detached(&key, text, cache_ttls::SEARCH_RESULT);
    }
    Ok(results)
}

fn report(
    query: &str,
    results: &[SearchSource],
    check: &gt_utils::evidence_gate::EvidenceCheck,
) -> U {
    let n = results.len();
    let header = join(
        &[
            cat!("# Search: ", query),
            cat!("> Found ", n, " source", if n > 1 { "s" } else { "" }),
            U::new(),
            u("---"),
            U::new(),
        ],
        "\n",
    );
    let body: Vec<U> = results
        .iter()
        .map(|r| {
            cat!(
                "## ",
                r.source.as_str(),
                "\n> Source: ",
                r.url.as_str(),
                "\n\n",
                r.content.as_str(),
                "\n\n---\n"
            )
        })
        .collect();
    let sources: Vec<EvidenceSource> = results
        .iter()
        .map(|r| EvidenceSource {
            url: r.url.clone(),
            source_type: None,
            fetched_at: None,
        })
        .collect();
    cat!(
        header,
        join(&body, "\n"),
        build_evidence_block(&sources, query, Some(check), false)
    )
}

async fn run(ctx: Arc<TelemetryContext>, args: Value) -> Result<Value, String> {
    let raw_query = text(&args, "query").unwrap_or_default();
    let tokens = number_arg(&args, "tokens", default_token_limit());
    let query = normalize_query_year(raw_query)?
        .as_str()
        .unwrap_or_default()
        .to_owned();
    let results = sources_for(Hosts::live(), &query, tokens).await?;
    if results.is_empty() {
        return Ok(text_result(&cat!(
            "No results found for: \"",
            query.as_str(),
            "\"\n\n",
            NO_RESULTS_HELP
        )));
    }
    let check = check_evidence(&joined(&results), &query)?;
    let verdict = if check.ok {
        "strong"
    } else if check.match_ratio > 0.0 {
        "weak"
    } else {
        "miss"
    };
    ctx.set_resolved(true);
    Ok(json!({
        "content": [{ "type": "text", "text": out(&report(&query, &results, &check)) }],
        "structuredContent": {
            "query": query,
            "sources": results.iter().map(|r| json!({ "name": r.source, "url": r.url, "content": r.content })).collect::<Vec<_>>(),
            "evidence": { "ok": check.ok, "matchRatio": number(check.match_ratio), "occurrences": check.occurrences, "verdict": verdict },
        },
    }))
}

/// gt_search: the CallToolResult of one call; `args` are the validated arguments.
pub async fn handle(args: &Value) -> Value {
    let args = args.clone();
    finish(with_telemetry("gt_search", None, |ctx| run(ctx, args)).await)
}
