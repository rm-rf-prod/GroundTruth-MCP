//! src/tools/batch-resolve.ts: the gt_batch_resolve handler.

use crate::support::guard::{EXTRACTION_REFUSAL, is_extraction_attempt, with_notice};
use crate::support::result::finish;
use gt_core::s16::{out, u};
use gt_net::guard::with_tool_timeout;
use gt_net::telemetry::{TelemetryContext, with_telemetry};
use gt_sources::{fuzzy_search, lookup_by_alias};
use gt_tools_audit::cat;
use gt_tools_audit::support::args::text_result;
use gt_tools_audit::support::entry::Entry;
use gt_tools_audit::support::text::join;
use serde_json::{Map, Value, json};
use std::sync::Arc;

/// Returned when the whole pipeline exceeds the tool timeout: an actionable next step beats a hung call.
const TIMEOUT_TEXT: &str = "Library resolution timed out. Retry with fewer names, or call gt_resolve_library one name at a time.";

/// One name's row of the answer: `found` and the registry entry it names, or why not.
struct Row {
    query: String,
    entry: Option<Entry>,
    blocked: bool,
}

impl Row {
    fn json(&self) -> Value {
        let mut row = Map::new();
        row.insert("query".to_owned(), json!(self.query));
        row.insert("found".to_owned(), json!(self.entry.is_some()));
        let pick = |get: fn(&Entry) -> &'static str| {
            self.entry.as_ref().map_or(Value::Null, |e| json!(get(e)))
        };
        row.insert("id".to_owned(), pick(Entry::id));
        row.insert("name".to_owned(), pick(Entry::name));
        row.insert("docsUrl".to_owned(), pick(Entry::docs_url));
        row.insert(
            "source".to_owned(),
            self.entry.map_or(Value::Null, |_| json!("registry")),
        );
        if self.blocked {
            row.insert("blocked".to_owned(), json!(true));
        }
        Value::Object(row)
    }
}

fn resolve_name(name: &str) -> Result<Row, String> {
    // Per-item guard: one flagged name must not discard the other legitimate results in the batch.
    let blocked = is_extraction_attempt(name)?;
    let entry = if blocked {
        None
    } else {
        lookup_by_alias(name)
            .or_else(|| fuzzy_search(name, Some(1.0), None).first().copied())
            .map(Entry::new)
    };
    Ok(Row {
        query: name.to_owned(),
        entry,
        blocked,
    })
}

async fn resolve_all(names: Vec<String>) -> Result<Value, String> {
    let rows = names
        .iter()
        .map(|n| resolve_name(n))
        .collect::<Result<Vec<_>, _>>()?;
    let found = rows.iter().filter(|r| r.entry.is_some()).count();
    let not_found: Vec<&str> = rows
        .iter()
        .filter(|r| r.entry.is_none())
        .map(|r| r.query.as_str())
        .collect();
    let lines: Vec<_> = rows
        .iter()
        .map(|r| match (&r.entry, r.blocked) {
            (Some(e), _) => cat!(
                "- **",
                e.name(),
                "** (",
                e.id(),
                ") \u{2014} ",
                e.docs_url()
            ),
            (None, true) => cat!("- **", r.query.as_str(), "** \u{2014} ", EXTRACTION_REFUSAL),
            (None, false) => cat!(
                "- **",
                r.query.as_str(),
                "** \u{2014} not found in registry"
            ),
        })
        .collect();
    let mut header = vec![cat!(
        "# Batch Resolution \u{2014} ",
        found,
        "/",
        rows.len(),
        " resolved"
    )];
    if !not_found.is_empty() {
        header.push(cat!("> Not found: ", not_found.join(", ")));
    }
    let text = with_notice(&cat!(
        join(&header, "\n"),
        "\n\n---\n\n",
        join(&lines, "\n")
    ))?;
    Ok(json!({
        "content": [{ "type": "text", "text": out(&text) }],
        "structuredContent": { "total": rows.len(), "found": found, "results": rows.iter().map(Row::json).collect::<Vec<_>>() },
    }))
}

async fn run(ctx: Arc<TelemetryContext>, args: Value) -> Result<Value, String> {
    ctx.set_resolved(true);
    let names: Vec<String> = args["libraryNames"]
        .as_array()
        .map(|list| {
            list.iter()
                .filter_map(|n| n.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    let fallback = Ok(text_result(&u(TIMEOUT_TEXT)));
    with_tool_timeout(move || resolve_all(names), fallback, None).await
}

/// gt_batch_resolve: the CallToolResult of one call; `args` are the validated arguments.
pub async fn handle(args: &Value) -> Value {
    let args = args.clone();
    finish(with_telemetry("gt_batch_resolve", None, |ctx| run(ctx, args)).await)
}
