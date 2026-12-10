//! src/tools/best-practices-report.ts: renders what gt_best_practices found, or an honest miss.

use crate::support::evidence_render::{
    EvidenceSource, build_evidence_block, summarize, weak_evidence_note,
};
use crate::support::guard::with_notice;
use crate::support::pipeline::quality;
use gt_core::s16::{U, out};
use gt_evidence::port::render::{build_honest_miss, extract_heading_outline};
use gt_tools_audit::cat;
use gt_tools_audit::support::text::join;
use gt_utils::evidence_gate::EvidenceCheck;
use serde_json::{Map, Value, json};

/// ReportInput.
pub struct ReportInput {
    pub display_name: String,
    pub resolved_id: String,
    pub topic: String,
    pub text: U,
    pub source_url: String,
    pub truncated: bool,
    pub source_type: String,
    pub evidence: EvidenceCheck,
    pub escalated: bool,
    pub sources_tried: Vec<EvidenceSource>,
}

fn answer(text: &[u16], structured: Map<String, Value>) -> Value {
    json!({ "content": [{ "type": "text", "text": out(text) }], "structuredContent": structured })
}

/// Explicit "no topic-specific evidence" response: never a substituted generic page.
fn render_miss(input: &ReportInput) -> Result<Value, String> {
    let (name, topic) = (input.display_name.as_str(), input.topic.as_str());
    let outline: Vec<Value> = extract_heading_outline(&input.text, 8.0)
        .iter()
        .map(|h| out(h))
        .collect();
    let tried: Vec<&str> = input.sources_tried.iter().map(|s| s.url.as_str()).collect();
    let miss = build_honest_miss(&json!({
        "subject": format!("{name} best practices"),
        "topic": topic,
        "tried": tried,
        "outline": outline,
        "nextSteps": [
            "Re-run with a broader or differently-worded topic",
            format!("Try gt_search with \"{name} {topic}\" as a freeform query"),
            "Try gt_get_docs with the same topic for reference documentation",
        ],
    }))?;
    let mut structured = Map::new();
    for (key, value) in [
        ("libraryId", json!(input.resolved_id)),
        ("displayName", json!(name)),
        ("topic", json!(topic)),
        ("sourceUrl", json!(input.source_url)),
        ("truncated", json!(false)),
        ("qualityScore", json!(0)),
        (
            "qualityHints",
            json!(["No topic-specific evidence found in any fetched source"]),
        ),
        (
            "evidence",
            summarize(&input.evidence, topic, input.escalated),
        ),
        ("sourcesTried", json!(tried)),
        ("content", out(&miss)),
    ] {
        structured.insert(key.to_owned(), value);
    }
    Ok(answer(&with_notice(&miss)?, structured))
}

/// `renderBestPractices`; the error is a failure the original throws (a matcher failure, the watermark key).
pub fn render_best_practices(input: &ReportInput) -> Result<Value, String> {
    let (topic, evidence) = (input.topic.as_str(), &input.evidence);
    if !topic.is_empty() && evidence.match_ratio == 0.0 {
        return render_miss(input);
    }
    // The real fetch-path sourceType: a hardcoded one inflated the source tier and hid the low-quality warning.
    let (score, hints) = quality(&input.text, topic, &input.source_type, None)?;
    let mut header: Vec<U> = vec![cat!(
        "# ",
        input.display_name.as_str(),
        " \u{2014} Best Practices"
    )];
    let mut note = |when: bool, line: U| {
        if when {
            header.push(line)
        }
    };
    note(!topic.is_empty(), cat!("> Topic: ", topic));
    note(true, cat!("> Source: ", input.source_url.as_str()));
    note(
        input.truncated,
        cat!("> Note: More matching sections were truncated; narrow the topic."),
    );
    note(
        !topic.is_empty() && !evidence.ok,
        weak_evidence_note(evidence),
    );
    let why = if hints.is_empty() {
        "try a more specific topic.".to_owned()
    } else {
        hints.join("; ")
    };
    note(score < 0.4, cat!("> Quality: Low \u{2014} ", why));
    let block = build_evidence_block(&input.sources_tried, topic, Some(evidence), input.escalated);
    let text = with_notice(&cat!(
        join(&header, "\n"),
        "\n\n---\n\n",
        input.text.as_slice(),
        block
    ))?;
    let mut structured = Map::new();
    for (key, value) in [
        ("libraryId", json!(input.resolved_id)),
        ("displayName", json!(input.display_name)),
        ("topic", json!(topic)),
        ("sourceUrl", json!(input.source_url)),
        ("truncated", json!(input.truncated)),
        ("qualityScore", json!(score)),
        ("qualityHints", json!(hints)),
        ("evidence", summarize(evidence, topic, input.escalated)),
        ("content", out(&input.text)),
    ] {
        structured.insert(key.to_owned(), value);
    }
    Ok(answer(&text, structured))
}
