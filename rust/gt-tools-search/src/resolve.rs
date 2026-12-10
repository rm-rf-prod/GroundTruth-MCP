//! src/tools/resolve.ts: the gt_resolve_library handler.

use futures::join;
use gt_core::s16::{self, out, u};
use gt_net::telemetry::{TelemetryContext, with_telemetry};
use gt_net::types::{LibraryMatch, MatchSource};
use gt_sources::{fuzzy_search, lookup_by_alias};
use gt_svc::hosts::Hosts;
use gt_svc::resolve::registries::{
    resolve_from_crates, resolve_from_go, resolve_from_npm, resolve_from_pypi,
};
use gt_svc::resolve::search::{search_github, search_npm};
use gt_tools_audit::support::args::{text, text_result};
use gt_tools_audit::support::entry::Entry;
use gt_tools_docs::resolve_format::{format_results, safe_match};
use gt_tools_docs::support::guard::{EXTRACTION_REFUSAL, is_extraction_attempt, with_notice};
use gt_tools_docs::support::result::finish;
use serde_json::{Value, json};
use std::cmp::Ordering;
use std::sync::{Arc, LazyLock};

static SPACES: LazyLock<gt_core::rx::Rx> = LazyLock::new(|| gt_core::rx::fixed(r"\s+", ""));

/// A registry entry as a match with the given score.
pub(crate) fn registry_match(entry: &'static Value, score: f64) -> LibraryMatch {
    let e = Entry::new(entry);
    let own = |v: Option<&str>| v.map(str::to_owned);
    LibraryMatch {
        id: e.id().to_owned(),
        name: e.name().to_owned(),
        description: e.description().to_owned(),
        docs_url: e.docs_url().to_owned(),
        llms_txt_url: own(e.llms_txt_url()),
        llms_full_txt_url: own(e.llms_full_txt_url()),
        github_url: own(e.github_url()),
        score,
        source: MatchSource::Registry,
    }
}

/// `if (found && !matches.some((m) => m.id === found.id)) matches.push(found)`.
pub(crate) fn push_new(matches: &mut Vec<LibraryMatch>, found: Option<LibraryMatch>) {
    if let Some(m) = found
        && !matches.iter().any(|x| x.id == m.id)
    {
        matches.push(m);
    }
}

/// Step 3: npm and PyPI, then crates.io and Go, then npm text search and GitHub repository search, each only when
/// the step before found nothing.
async fn from_registries(
    hosts: &Hosts,
    name: &str,
    matches: &mut Vec<LibraryMatch>,
) -> Result<(), String> {
    let (npm, pypi) = join!(
        resolve_from_npm(hosts, name),
        resolve_from_pypi(hosts, name)
    );
    push_new(matches, npm?);
    push_new(matches, pypi?);
    if matches.is_empty() {
        let (crates, go) = join!(
            resolve_from_crates(hosts, name),
            resolve_from_go(hosts, name)
        );
        push_new(matches, crates);
        push_new(matches, go?);
    }
    if matches.is_empty() {
        let (npm_search, github) = join!(search_npm(hosts, name), search_github(hosts, name));
        matches.extend(npm_search);
        push_new(matches, github);
    }
    Ok(())
}

/// A match whose description holds a word of the query ranks higher.
pub(crate) fn boost(matches: &mut [LibraryMatch], query: &str) {
    let lowered = s16::lower(&u(query));
    let tokens: Vec<String> = SPACES
        .split(&lowered)
        .into_iter()
        .filter(|t| t.len() > 2)
        .map(s16::string)
        .collect();
    for m in matches.iter_mut() {
        let description = s16::lower(&u(&m.description));
        if tokens.iter().any(|t| s16::includes(&description, t)) {
            m.score += 5.0;
        }
    }
    matches.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(Ordering::Equal));
}

async fn run(ctx: Arc<TelemetryContext>, args: Value) -> Result<Value, String> {
    let hosts = Hosts::live();
    let library_name = text(&args, "libraryName").unwrap_or_default();
    let query = text(&args, "query");
    let name = s16::string(s16::trim(&u(&library_name)));
    if is_extraction_attempt(&name)?
        || query
            .as_deref()
            .map(is_extraction_attempt)
            .transpose()?
            .unwrap_or(false)
    {
        ctx.set_resolved(true);
        return Ok(text_result(&u(EXTRACTION_REFUSAL)));
    }
    let mut matches: Vec<LibraryMatch> = Vec::new();
    if let Some(exact) = lookup_by_alias(&name) {
        matches.push(registry_match(exact, 100.0));
    }
    if matches.is_empty() {
        for entry in fuzzy_search(&name, Some(5.0), None) {
            push_new(&mut matches, Some(registry_match(entry, 80.0)));
        }
    }
    // Multiple decent fuzzy results suppress the external round-trips.
    if matches.is_empty()
        || (matches.len() < 3
            && matches
                .iter()
                .all(|m| m.source == MatchSource::Registry && m.score < 85.0))
    {
        from_registries(hosts, &name, &mut matches).await?;
    }
    if let Some(q) = query.as_deref().filter(|q| !s16::trim(&u(q)).is_empty()) {
        boost(&mut matches, q);
    }
    let top: Vec<Value> = matches
        .iter()
        .take(5)
        .map(safe_match)
        .collect::<Result<_, _>>()?;
    let shown: Vec<LibraryMatch> = top
        .iter()
        .map(|v| serde_json::from_value(v.clone()).map_err(|e| e.to_string()))
        .collect::<Result<_, _>>()?;
    let rendered = with_notice(&format_results(&shown)?)?;
    ctx.set_resolved(!matches.is_empty());
    Ok(json!({
        "content": [{ "type": "text", "text": out(&rendered) }],
        "structuredContent": { "matches": top },
    }))
}

/// gt_resolve_library: the CallToolResult of one call; `args` are the validated arguments.
pub async fn handle(args: &Value) -> Value {
    let args = args.clone();
    finish(with_telemetry("gt_resolve_library", None, |ctx| run(ctx, args)).await)
}
