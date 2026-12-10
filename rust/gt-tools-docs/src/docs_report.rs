//! src/tools/docs-report.ts: renders what gt_get_docs found: the page with its evidence footer, or an honest miss.

use crate::docs_links::topic_links;
use crate::support::evidence_render::{
    EvidenceSource, build_evidence_block, summarize as summary, weak_evidence_note,
};
use crate::support::guard::with_notice;
use crate::support::pipeline::quality;
use gt_core::s16::{self, U, out, u};
use gt_docs::doc_fetch_cache::source_type_name;
use gt_docs::fetcher::is_index_content;
use gt_evidence::port::render::{build_honest_miss, extract_heading_outline};
use gt_net::types::FetchResult;
use gt_tools_audit::cat;
use gt_tools_audit::support::text::join;
use gt_utils::evidence_gate::EvidenceCheck;
use serde_json::{Map, Value, json};

/// DocsReportInput.
pub struct DocsReportInput {
    pub library_id: String,
    pub display_name: String,
    pub topic: String,
    pub version: Option<String>,
    pub text: U,
    pub safe: U,
    pub truncated: bool,
    pub fetch_result: FetchResult,
    pub evidence: EvidenceCheck,
    pub escalated: bool,
    pub sources_tried: Vec<EvidenceSource>,
}

/// DocsResponse: the CallToolResult and whether the call produced usable content (the resolveRate telemetry).
pub struct DocsResponse {
    pub response: Value,
    pub resolved: bool,
}

fn summarize(input: &DocsReportInput) -> Value {
    summary(&input.evidence, &input.topic, input.escalated)
}

/// Hard miss: the topic never appears in anything fetched, or appears once in passing after escalation already ran.
fn render_miss(input: &DocsReportInput, barely_mentioned: bool) -> Result<DocsResponse, String> {
    let outline: Vec<Value> = extract_heading_outline(&input.safe, 8.0)
        .iter()
        .map(|h| out(h))
        .collect();
    let tried: Vec<&str> = input.sources_tried.iter().map(|s| s.url.as_str()).collect();
    let miss = build_honest_miss(&json!({
        "subject": input.display_name,
        "topic": input.topic,
        "tried": tried,
        "outline": outline,
    }))?;
    let text = with_notice(&miss)?;
    let mut structured = Map::new();
    let fetched = &input.fetch_result;
    for (key, value) in [
        ("libraryId", json!(input.library_id)),
        ("displayName", json!(input.display_name)),
        ("topic", json!(input.topic)),
        ("version", json!(input.version)),
        ("sourceUrl", json!(fetched.url)),
        ("sourceType", json!(source_type_name(fetched.source_type))),
        ("truncated", json!(false)),
        ("qualityScore", json!(0)),
        (
            "qualityHints",
            json!(["No topic-specific evidence found in any fetched source"]),
        ),
        ("evidence", summarize(input)),
        ("sourcesTried", json!(tried)),
        ("content", out(&miss)),
    ] {
        structured.insert(key.to_owned(), value);
    }
    if barely_mentioned {
        structured.insert("weakContent".to_owned(), out(&input.text));
    }
    Ok(DocsResponse {
        response: json!({ "content": [{ "type": "text", "text": out(&text) }], "structuredContent": structured }),
        resolved: false,
    })
}

/// `renderDocs`; the error is a failure the original throws (a matcher failure, the watermark key).
pub fn render_docs(input: &DocsReportInput) -> Result<DocsResponse, String> {
    let (topic, evidence, fetched) = (input.topic.as_str(), &input.evidence, &input.fetch_result);
    let barely_mentioned = !evidence.ok
        && evidence.occurrences <= 1
        && !evidence.topic_in_heading
        && !evidence.topic_in_code;
    if !topic.is_empty() && (evidence.match_ratio == 0.0 || barely_mentioned) {
        return render_miss(input, barely_mentioned);
    }
    // A pinned request whose content never names the target version collapses below the trust threshold.
    let versions = input
        .version
        .clone()
        .filter(|v| !v.is_empty())
        .map(|v| vec![v]);
    let (score, hints) = quality(
        &input.text,
        topic,
        source_type_name(fetched.source_type),
        versions,
    )?;
    let plain = s16::string(&input.text);
    let is_index = !topic.is_empty() && is_index_content(&plain);
    let links = if is_index {
        topic_links(&input.text, topic, &fetched.url)?
    } else {
        U::new()
    };
    let body: &[u16] = if links.is_empty() {
        &input.text
    } else {
        &links
    };
    let mut header: Vec<U> = vec![
        cat!("# ", input.display_name.as_str(), " Documentation"),
        cat!(
            "> Source: ",
            source_type_name(fetched.source_type),
            " \u{2014} ",
            fetched.url.as_str()
        ),
    ];
    let mut note = |when: bool, line: U| {
        if when {
            header.push(line)
        }
    };
    note(!topic.is_empty(), cat!("> Topic: ", topic));
    note(
        !links.is_empty(),
        u(
            "> Note: Only a documentation INDEX was found. These are its links that match your topic \u{2014} fetch them for the answer.",
        ),
    );
    note(
        is_index && links.is_empty(),
        u(
            "> Note: This is a documentation INDEX (link list), not the answer itself \u{2014} fetch the linked pages that match your topic.",
        ),
    );
    note(
        input.truncated && links.is_empty(),
        u("> Note: More matching sections were truncated; narrow the topic."),
    );
    note(
        !topic.is_empty() && !evidence.ok,
        weak_evidence_note(evidence),
    );
    let why = if hints.is_empty() {
        "try a more specific topic or different library ID.".to_owned()
    } else {
        hints.join("; ")
    };
    note(score < 0.4, cat!("> Quality: Low \u{2014} ", why));
    let block = build_evidence_block(&input.sources_tried, topic, Some(evidence), input.escalated);
    let text = with_notice(&cat!(join(&header, "\n"), "\n\n---\n\n", body, block))?;
    let mut structured = Map::new();
    for (key, value) in [
        ("libraryId", json!(input.library_id)),
        ("displayName", json!(input.display_name)),
        ("topic", json!(topic)),
        ("version", json!(input.version)),
        ("sourceUrl", json!(fetched.url)),
        ("sourceType", json!(source_type_name(fetched.source_type))),
    ] {
        structured.insert(key.to_owned(), value);
    }
    if let Some(hash) = &fetched.content_hash {
        structured.insert("contentHash".to_owned(), json!(hash));
    }
    if let Some(at) = &fetched.fetched_at {
        structured.insert("fetchedAt".to_owned(), json!(at));
    }
    for (key, value) in [
        ("truncated", json!(input.truncated)),
        ("qualityScore", json!(score)),
        ("qualityHints", json!(hints)),
        ("evidence", summarize(input)),
        ("content", out(body)),
    ] {
        structured.insert(key.to_owned(), value);
    }
    Ok(DocsResponse {
        response: json!({ "content": [{ "type": "text", "text": out(&text) }], "structuredContent": structured }),
        resolved: input.text.len() > 200,
    })
}
